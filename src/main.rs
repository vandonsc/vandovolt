#![windows_subsystem = "windows"]
mod config;
mod devices;
mod i18n;
mod icon;
mod model;
mod panel;
mod protocols;

use config::{Config, Style};
use devices::Detected;
use i18n::Language;
use model::{DeviceInfo, Reading};
use std::{
    mem::{size_of, zeroed},
    ptr::{null, null_mut},
    sync::{
        atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering},
        Mutex, MutexGuard,
    },
    thread,
    time::Instant,
};
use windows_sys::Win32::{
    Foundation::*,
    System::{
        LibraryLoader::{GetModuleHandleW, SetDefaultDllDirectories, LOAD_LIBRARY_SEARCH_SYSTEM32},
        Threading::CreateMutexW,
    },
    UI::{HiDpi::*, Shell::*, WindowsAndMessaging::*},
};

const UPDATE: u32 = WM_APP + 1;
const TRAY: u32 = WM_APP + 2;
const RESCAN: u32 = WM_APP + 3;
const APP_NAME: &str = "VandoVolt";
const SINGLE_INSTANCE_MUTEX: &str = "Local\\VandoVolt";
const MESSAGE_WINDOW_CLASS: &str = "VandoVoltMessageWindow";
const LEGACY_MESSAGE_WINDOW_CLASS: &str = "PeripheralBatteryMessageWindow";
const LEGACY_WINDOW_TITLE: &str = "Peripheral Battery";

const TIMER_POLL: usize = 1;
const TIMER_HOVER: usize = 2;
const TIMER_DEVICE_CHANGE: usize = 3;
const HOVER_DELAY_MS: u32 = 500;
/// Device arrival/removal and resume events are coalesced before a single rescan.
const DEVICE_CHANGE_DEBOUNCE_MS: u32 = 1500;
const DBT_DEVNODES_CHANGED: usize = 0x0007;
const PBT_APMRESUMESUSPEND: usize = 0x0007;
const PBT_APMRESUMEAUTOMATIC: usize = 0x0012;

/// Fallback tray icon shown only when no device icon is visible, so the menu stays reachable.
const APP_ICON_UID: u32 = 100;
const APP_ICON_RESOURCE_ID: usize = 1;
/// Dynamic tray ids must fit in 16 bits (NOTIFYICON_VERSION_4 reports HIWORD(lParam)).
const DYNAMIC_UID_BASE: u32 = 0x1000;
const DYNAMIC_UID_SPAN: u32 = 0xE000;
const MAX_MENU_DEVICES: usize = 64;

const IDM_STYLE_ICON_PERCENT: usize = 101;
const IDM_STYLE_PERCENT: usize = 102;
const IDM_STYLE_GAUGE: usize = 103;
const IDM_INTERVAL_BASE: usize = 200;
const IDM_STARTUP: usize = 301;
const IDM_ALERTS: usize = 302;
const IDM_HOVER_PANEL: usize = 303;
const IDM_LANG_AUTO: usize = 350;
const IDM_LANG_PT_BR: usize = 351;
const IDM_LANG_EN: usize = 352;
const IDM_REFRESH: usize = 401;
const IDM_EXIT: usize = 402;
const IDM_DEVICE_BASE: usize = 1000;
const IDM_DEVICE_STRIDE: usize = 4;
const DEVICE_ACTION_VISIBLE: usize = 0;
const DEVICE_ACTION_ALERTS: usize = 1;

/// Runtime state of one device known during this session.
struct Entry {
    info: DeviceInfo,
    uid: u32,
    present: bool,
    reading: Option<Reading>,
    read_at: Option<Instant>,
    last_valid: Option<(Reading, Instant)>,
    alerted: bool,
    icon_shown: bool,
}

impl Entry {
    fn new(info: DeviceInfo, uid: u32) -> Self {
        Self {
            info,
            uid,
            present: true,
            reading: None,
            read_at: None,
            last_valid: None,
            alerted: false,
            icon_shown: false,
        }
    }
}

struct MenuDevice {
    id: String,
    name: String,
    manufacturer: String,
    model: String,
    category: &'static str,
    connection: &'static str,
    present: bool,
    reading: Option<Reading>,
}

static DEVICES: Mutex<Vec<Entry>> = Mutex::new(Vec::new());
static SETTINGS: Mutex<Option<Config>> = Mutex::new(None);
static PREFS: Mutex<Vec<config::DevicePref>> = Mutex::new(Vec::new());
static BUSY: AtomicBool = AtomicBool::new(false);
static PENDING: AtomicBool = AtomicBool::new(false);
static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);
static PANEL: AtomicIsize = AtomicIsize::new(0);
static HOVER_UID: AtomicU32 = AtomicU32::new(0);
static TOOLTIP_FALLBACK: AtomicBool = AtomicBool::new(false);
static APP_ICON_SHOWN: AtomicBool = AtomicBool::new(false);

/// Recovers from poisoning so one panicking thread cannot cascade into the UI thread.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}
fn w(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(Some(0)).collect()
}
fn copy_w(dst: &mut [u16], value: &str) {
    dst.fill(0);
    let cap = dst.len().saturating_sub(1);
    for (a, b) in dst.iter_mut().take(cap).zip(value.encode_utf16()) {
        *a = b;
    }
}
/// Escapes `&` so device names are not interpreted as menu mnemonics.
fn menu_text(value: &str) -> String {
    value.replace('&', "&&")
}
fn checked(enabled: bool) -> u32 {
    if enabled {
        MF_CHECKED
    } else {
        0
    }
}
fn settings() -> Config {
    (*lock(&SETTINGS)).unwrap_or_default()
}
fn interval_ms(config: Config) -> u32 {
    config.interval_minutes * 60_000
}
fn status_text(present: bool, reading: Option<Reading>) -> String {
    let s = i18n::t();
    if !present {
        return s.status_disconnected.into();
    }
    reading.map_or_else(|| s.status_no_response.into(), Reading::describe)
}

fn fnv1a(value: &str) -> u32 {
    let mut hash: u32 = 0x811c_9dc5;
    for byte in value.bytes() {
        hash ^= u32::from(byte);
        hash = hash.wrapping_mul(0x0100_0193);
    }
    hash
}

/// Stable tray id: legacy ids keep Windows placement preferences of existing users;
/// other devices get a hash-derived id so Windows also remembers their placement.
fn assign_uid(info: &DeviceInfo, entries: &[Entry]) -> u32 {
    let used = |uid: u32| uid == APP_ICON_UID || entries.iter().any(|e| e.uid == uid);
    if let Some(legacy) = info.legacy_uid.map(u32::from) {
        if !used(legacy) {
            return legacy;
        }
    }
    let mut offset = fnv1a(info.id.as_str()) % DYNAMIC_UID_SPAN;
    for _ in 0..DYNAMIC_UID_SPAN {
        let candidate = DYNAMIC_UID_BASE + offset;
        if !used(candidate) {
            return candidate;
        }
        offset = (offset + 1) % DYNAMIC_UID_SPAN;
    }
    DYNAMIC_UID_BASE
}

fn find_or_insert(entries: &mut Vec<Entry>, info: &DeviceInfo) -> (usize, bool) {
    if let Some(index) = entries.iter().position(|e| e.info.id == info.id) {
        return (index, false);
    }
    let uid = assign_uid(info, entries);
    entries.push(Entry::new(info.clone(), uid));
    (entries.len() - 1, true)
}

/// Registers devices found by a report-free enumeration (used at startup).
fn apply_presence(entries: &mut Vec<Entry>, found: &[DeviceInfo]) {
    for info in found {
        let (index, _) = find_or_insert(entries, info);
        entries[index].present = true;
    }
}

/// Merges a full scan. Returns true when anything visible changed.
fn apply_scan(entries: &mut Vec<Entry>, found: Vec<Detected>, now: Instant) -> bool {
    let mut changed = false;
    for entry in entries.iter_mut() {
        if entry.present && !found.iter().any(|d| d.info.id == entry.info.id) {
            entry.present = false;
            entry.reading = None;
            changed = true;
        }
    }
    for detected in found {
        let (index, inserted) = find_or_insert(entries, &detected.info);
        let entry = &mut entries[index];
        changed |= inserted;
        if !entry.present {
            entry.present = true;
            changed = true;
        }
        if entry.info != detected.info {
            entry.info = detected.info;
            changed = true;
        }
        if entry.reading != detected.reading {
            entry.reading = detected.reading;
            changed = true;
        }
        entry.read_at = Some(now);
        if let Some(reading) = detected.reading {
            entry.last_valid = Some((reading, now));
        }
    }
    changed
}

fn poll(hwnd: HWND) {
    if BUSY.swap(true, Ordering::AcqRel) {
        PENDING.store(true, Ordering::Release);
        return;
    }
    PENDING.store(false, Ordering::Release);
    let handle = hwnd as usize;
    let spawned = thread::Builder::new()
        .name("vandovolt-poll".into())
        .spawn(move || {
            // HID I/O happens without holding any lock; the merge is short.
            let changed = devices::scan()
                .is_some_and(|found| apply_scan(&mut lock(&DEVICES), found, Instant::now()));
            BUSY.store(false, Ordering::Release);
            let rescan = PENDING.swap(false, Ordering::AcqRel);
            unsafe {
                if changed {
                    PostMessageW(handle as HWND, UPDATE, 0, 0);
                }
                if rescan {
                    PostMessageW(handle as HWND, RESCAN, 0, 0);
                }
            }
        });
    if spawned.is_err() {
        BUSY.store(false, Ordering::Release);
    }
}

unsafe fn notify_data(hwnd: HWND, uid: u32, native_tip: bool) -> NOTIFYICONDATAW {
    let mut data: NOTIFYICONDATAW = zeroed();
    data.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    data.hWnd = hwnd;
    data.uID = uid;
    data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    if native_tip {
        data.uFlags |= NIF_SHOWTIP;
    }
    data.uCallbackMessage = TRAY;
    data.Anonymous.uVersion = NOTIFYICON_VERSION_4;
    data
}
fn device_native_tip(config: Config) -> bool {
    !config.hover_panel || TOOLTIP_FALLBACK.load(Ordering::Acquire)
}
/// Adds or modifies a tray icon. Takes ownership of `icon` (the shell keeps its own copy).
unsafe fn shell_icon(
    hwnd: HWND,
    uid: u32,
    operation: u32,
    icon: HICON,
    tip: &str,
    native_tip: bool,
) -> bool {
    let mut data = notify_data(hwnd, uid, native_tip);
    data.hIcon = icon;
    copy_w(&mut data.szTip, tip);
    let ok = Shell_NotifyIconW(operation, &data) != 0;
    if ok && operation == NIM_ADD {
        data.uFlags = NIF_MESSAGE;
        Shell_NotifyIconW(NIM_SETVERSION, &data);
    }
    if !icon.is_null() {
        DestroyIcon(icon);
    }
    ok
}
unsafe fn delete_icon(hwnd: HWND, uid: u32) {
    let data = notify_data(hwnd, uid, false);
    Shell_NotifyIconW(NIM_DELETE, &data);
}
unsafe fn update_device_icon(hwnd: HWND, entry: &Entry, operation: u32, config: Config) -> bool {
    let level = entry.reading.and_then(Reading::tray_level);
    let icon = icon::create(entry.info.category.glyph(), level, config.style);
    let tip = format!(
        "{APP_NAME} — {}: {}",
        entry.info.name,
        status_text(entry.present, entry.reading)
    );
    shell_icon(
        hwnd,
        entry.uid,
        operation,
        icon,
        &tip,
        device_native_tip(config),
    )
}
unsafe fn app_icon_handle() -> HICON {
    let cx = GetSystemMetrics(SM_CXSMICON).max(16);
    let cy = GetSystemMetrics(SM_CYSMICON).max(16);
    LoadImageW(
        GetModuleHandleW(null()),
        std::ptr::without_provenance::<u16>(APP_ICON_RESOURCE_ID),
        IMAGE_ICON,
        cx,
        cy,
        LR_DEFAULTCOLOR,
    ) as HICON
}

/// Reconciles tray icons with device presence and preferences.
/// `refresh` regenerates icons that are already visible.
unsafe fn sync_icons(hwnd: HWND, refresh: bool) {
    let config = settings();
    let prefs = lock(&PREFS).clone();
    let mut shown = 0usize;
    let mut present = 0usize;
    let mut removed = false;
    {
        let mut entries = lock(&DEVICES);
        for entry in entries.iter_mut() {
            if entry.present {
                present += 1;
            }
            let visible = entry.present && config::pref(&prefs, entry.info.id.as_str()).visible;
            if visible {
                if !entry.icon_shown {
                    entry.icon_shown = update_device_icon(hwnd, entry, NIM_ADD, config);
                } else if refresh {
                    update_device_icon(hwnd, entry, NIM_MODIFY, config);
                }
            } else if entry.icon_shown {
                delete_icon(hwnd, entry.uid);
                entry.icon_shown = false;
                removed = true;
            }
            if entry.icon_shown {
                shown += 1;
            }
        }
    }
    if removed {
        hide_panel(hwnd);
    }
    if shown == 0 {
        let s = i18n::t();
        let tip = if present == 0 {
            format!("{APP_NAME} — {}", s.tip_no_devices)
        } else {
            format!("{APP_NAME} — {}", s.tip_hidden_devices)
        };
        if !APP_ICON_SHOWN.load(Ordering::Acquire) {
            if shell_icon(hwnd, APP_ICON_UID, NIM_ADD, app_icon_handle(), &tip, true) {
                APP_ICON_SHOWN.store(true, Ordering::Release);
            }
        } else if refresh {
            shell_icon(
                hwnd,
                APP_ICON_UID,
                NIM_MODIFY,
                app_icon_handle(),
                &tip,
                true,
            );
        }
    } else if APP_ICON_SHOWN.swap(false, Ordering::AcqRel) {
        delete_icon(hwnd, APP_ICON_UID);
    }
}

unsafe fn delete_all_icons(hwnd: HWND) {
    for entry in lock(&DEVICES).iter_mut() {
        if entry.icon_shown {
            delete_icon(hwnd, entry.uid);
            entry.icon_shown = false;
        }
    }
    if APP_ICON_SHOWN.swap(false, Ordering::AcqRel) {
        delete_icon(hwnd, APP_ICON_UID);
    }
}

unsafe fn alert(hwnd: HWND, uid: u32, name: &str, reading: Reading) {
    let mut data = notify_data(hwnd, uid, false);
    data.uFlags = NIF_INFO;
    copy_w(
        &mut data.szInfoTitle,
        &format!("{APP_NAME} — {}", i18n::t().alert_title_suffix),
    );
    copy_w(&mut data.szInfo, &format!("{name}: {}", reading.describe()));
    data.dwInfoFlags = NIIF_WARNING;
    Shell_NotifyIconW(NIM_MODIFY, &data);
}

/// Emits one low-battery alert per discharge cycle and device (same rule as before:
/// re-armed only when the level rises above the threshold or charging starts).
unsafe fn check_alerts(hwnd: HWND) {
    let config = settings();
    let prefs = lock(&PREFS).clone();
    let app_icon = APP_ICON_SHOWN
        .load(Ordering::Acquire)
        .then_some(APP_ICON_UID);
    let mut entries = lock(&DEVICES);
    let fallback = entries
        .iter()
        .find(|e| e.icon_shown)
        .map(|e| e.uid)
        .or(app_icon);
    for entry in entries.iter_mut() {
        let Some(reading) = entry.reading.filter(|_| entry.present) else {
            continue;
        };
        if reading.is_low() && !reading.is_charging() {
            let enabled = config.alerts && config::pref(&prefs, entry.info.id.as_str()).alerts;
            if enabled && !entry.alerted {
                let target = if entry.icon_shown {
                    Some(entry.uid)
                } else {
                    fallback
                };
                if let Some(uid) = target {
                    alert(hwnd, uid, &entry.info.name, reading);
                    entry.alerted = true;
                }
            }
        } else {
            entry.alerted = false;
        }
    }
}

unsafe fn add_item(menu: HMENU, id: usize, text: &str, flags: u32) {
    AppendMenuW(menu, flags, id, w(text).as_ptr());
}
unsafe fn add_devices_submenu(menu: HMENU, devices: &[MenuDevice]) {
    let s = i18n::t();
    let devices_menu = CreatePopupMenu();
    if devices_menu.is_null() {
        return;
    }
    let prefs = lock(&PREFS).clone();
    if devices.is_empty() {
        add_item(
            devices_menu,
            0,
            s.menu_no_devices_detected,
            MF_STRING | MF_DISABLED,
        );
    }
    for (index, device) in devices.iter().enumerate() {
        let submenu = CreatePopupMenu();
        if submenu.is_null() {
            continue;
        }
        let pref = config::pref(&prefs, &device.id);
        let disabled = MF_STRING | MF_DISABLED;
        add_item(
            submenu,
            0,
            &menu_text(&format!(
                "{}: {}",
                s.menu_state_prefix,
                status_text(device.present, device.reading)
            )),
            disabled,
        );
        add_item(
            submenu,
            0,
            &menu_text(&format!("{} {}", device.manufacturer, device.model)),
            disabled,
        );
        add_item(
            submenu,
            0,
            &format!(
                "{}: {} · {}: {}",
                s.menu_category_label, device.category, s.menu_connection_label, device.connection
            ),
            disabled,
        );
        AppendMenuW(submenu, MF_SEPARATOR, 0, null());
        let base = IDM_DEVICE_BASE + index * IDM_DEVICE_STRIDE;
        add_item(
            submenu,
            base + DEVICE_ACTION_VISIBLE,
            s.menu_show_tray_icon,
            MF_STRING | checked(pref.visible),
        );
        add_item(
            submenu,
            base + DEVICE_ACTION_ALERTS,
            s.menu_low_battery_alerts,
            MF_STRING | checked(pref.alerts),
        );
        AppendMenuW(
            devices_menu,
            MF_POPUP,
            submenu as usize,
            w(&menu_text(&device.name)).as_ptr(),
        );
    }
    AppendMenuW(
        menu,
        MF_POPUP,
        devices_menu as usize,
        w(s.menu_devices).as_ptr(),
    );
}
unsafe fn popup_menu(hwnd: HWND) {
    hide_panel(hwnd);
    let s = i18n::t();
    let config = settings();
    let devices: Vec<MenuDevice> = lock(&DEVICES)
        .iter()
        .take(MAX_MENU_DEVICES)
        .map(|e| MenuDevice {
            id: e.info.id.as_str().to_owned(),
            name: e.info.name.clone(),
            manufacturer: e.info.manufacturer.clone(),
            model: e.info.model.clone(),
            category: e.info.category.label(),
            connection: e.info.connection.label(),
            present: e.present,
            reading: e.reading,
        })
        .collect();
    let menu = CreatePopupMenu();
    if menu.is_null() {
        return;
    }
    add_item(menu, 0, APP_NAME, MF_STRING | MF_DISABLED);
    let mut any_present = false;
    for device in devices.iter().filter(|d| d.present) {
        any_present = true;
        add_item(
            menu,
            0,
            &menu_text(&format!(
                "{}: {}",
                device.name,
                status_text(device.present, device.reading)
            )),
            MF_STRING | MF_DISABLED,
        );
    }
    if !any_present {
        add_item(
            menu,
            0,
            s.menu_no_devices_connected,
            MF_STRING | MF_DISABLED,
        );
    }
    AppendMenuW(menu, MF_SEPARATOR, 0, null());
    add_devices_submenu(menu, &devices);

    let styles = CreatePopupMenu();
    if !styles.is_null() {
        add_item(
            styles,
            IDM_STYLE_ICON_PERCENT,
            s.menu_style_icon_percent,
            MF_STRING | checked(config.style == Style::IconPercent),
        );
        add_item(
            styles,
            IDM_STYLE_PERCENT,
            s.menu_style_percent,
            MF_STRING | checked(config.style == Style::Percent),
        );
        add_item(
            styles,
            IDM_STYLE_GAUGE,
            s.menu_style_gauge,
            MF_STRING | checked(config.style == Style::Gauge),
        );
        AppendMenuW(
            menu,
            MF_POPUP,
            styles as usize,
            w(s.menu_display_style).as_ptr(),
        );
    }

    let intervals = CreatePopupMenu();
    if !intervals.is_null() {
        for minutes in [1u32, 5, 10, 15, 30] {
            let label = if minutes == 1 {
                s.menu_1_minute.into()
            } else {
                format!(
                    "{} {}{}",
                    minutes,
                    s.menu_minutes_word,
                    if minutes == 5 {
                        s.menu_default_suffix
                    } else {
                        ""
                    }
                )
            };
            add_item(
                intervals,
                IDM_INTERVAL_BASE + minutes as usize,
                &label,
                MF_STRING | checked(config.interval_minutes == minutes),
            );
        }
        AppendMenuW(
            menu,
            MF_POPUP,
            intervals as usize,
            w(s.menu_update_interval).as_ptr(),
        );
    }

    let languages = CreatePopupMenu();
    if !languages.is_null() {
        add_item(
            languages,
            IDM_LANG_AUTO,
            s.menu_lang_auto,
            MF_STRING | checked(config.language == Language::Auto),
        );
        add_item(
            languages,
            IDM_LANG_PT_BR,
            "Português (Brasil)",
            MF_STRING | checked(config.language == Language::PtBr),
        );
        add_item(
            languages,
            IDM_LANG_EN,
            "English",
            MF_STRING | checked(config.language == Language::En),
        );
        AppendMenuW(
            menu,
            MF_POPUP,
            languages as usize,
            w(s.menu_language).as_ptr(),
        );
    }

    add_item(
        menu,
        IDM_STARTUP,
        s.menu_start_with_windows,
        MF_STRING | checked(config.start_with_windows),
    );
    add_item(
        menu,
        IDM_ALERTS,
        s.menu_low_battery_alerts,
        MF_STRING | checked(config.alerts),
    );
    add_item(
        menu,
        IDM_HOVER_PANEL,
        s.menu_hover_panel,
        MF_STRING | checked(config.hover_panel),
    );
    AppendMenuW(menu, MF_SEPARATOR, 0, null());
    add_item(menu, IDM_REFRESH, s.menu_refresh_now, MF_STRING);
    add_item(menu, IDM_EXIT, s.menu_exit, MF_STRING);

    let mut point: POINT = zeroed();
    GetCursorPos(&mut point);
    SetForegroundWindow(hwnd);
    let command = TrackPopupMenu(
        menu,
        TPM_RETURNCMD | TPM_RIGHTBUTTON,
        point.x,
        point.y,
        0,
        hwnd,
        null(),
    );
    // Destroys all attached submenus as well.
    DestroyMenu(menu);
    let ids: Vec<String> = devices.into_iter().map(|d| d.id).collect();
    handle_command(hwnd, command as usize, &ids);
    PostMessageW(hwnd, WM_NULL, 0, 0);
}
unsafe fn handle_command(hwnd: HWND, command: usize, device_ids: &[String]) {
    let mut config = settings();
    let mut icons_changed = false;
    let mut timer_changed = false;
    match command {
        IDM_STYLE_ICON_PERCENT => {
            config.style = Style::IconPercent;
            icons_changed = true;
        }
        IDM_STYLE_PERCENT => {
            config.style = Style::Percent;
            icons_changed = true;
        }
        IDM_STYLE_GAUGE => {
            config.style = Style::Gauge;
            icons_changed = true;
        }
        IDM_STARTUP => {
            let enabled = !config.start_with_windows;
            if Config::apply_startup(enabled) {
                config.start_with_windows = enabled;
            }
        }
        IDM_ALERTS => {
            config.alerts = !config.alerts;
            if !config.alerts {
                for entry in lock(&DEVICES).iter_mut() {
                    entry.alerted = false;
                }
            }
        }
        IDM_HOVER_PANEL => {
            config.hover_panel = !config.hover_panel;
            TOOLTIP_FALLBACK.store(false, Ordering::Release);
            icons_changed = true;
            if !config.hover_panel {
                hide_panel(hwnd);
            }
        }
        IDM_LANG_AUTO => {
            config.language = Language::Auto;
            i18n::set_language(config.language);
            icons_changed = true;
        }
        IDM_LANG_PT_BR => {
            config.language = Language::PtBr;
            i18n::set_language(config.language);
            icons_changed = true;
        }
        IDM_LANG_EN => {
            config.language = Language::En;
            i18n::set_language(config.language);
            icons_changed = true;
        }
        IDM_REFRESH => {
            poll(hwnd);
            return;
        }
        IDM_EXIT => {
            DestroyWindow(hwnd);
            return;
        }
        value
            if value > IDM_INTERVAL_BASE
                && matches!(value - IDM_INTERVAL_BASE, 1 | 5 | 10 | 15 | 30) =>
        {
            config.interval_minutes = (value - IDM_INTERVAL_BASE) as u32;
            timer_changed = true;
        }
        value
            if (IDM_DEVICE_BASE..IDM_DEVICE_BASE + device_ids.len() * IDM_DEVICE_STRIDE)
                .contains(&value) =>
        {
            let offset = value - IDM_DEVICE_BASE;
            let id = device_ids[offset / IDM_DEVICE_STRIDE].as_str();
            match offset % IDM_DEVICE_STRIDE {
                DEVICE_ACTION_VISIBLE => {
                    config::update_pref(&mut lock(&PREFS), id, |p| p.visible = !p.visible);
                }
                DEVICE_ACTION_ALERTS => {
                    config::update_pref(&mut lock(&PREFS), id, |p| p.alerts = !p.alerts);
                    for entry in lock(&DEVICES)
                        .iter_mut()
                        .filter(|e| e.info.id.as_str() == id)
                    {
                        entry.alerted = false;
                    }
                }
                _ => return,
            }
            icons_changed = true;
        }
        _ => return,
    }
    *lock(&SETTINGS) = Some(config);
    let prefs = lock(&PREFS).clone();
    config.save(&prefs);
    if timer_changed {
        SetTimer(hwnd, TIMER_POLL, interval_ms(config), None);
    }
    if icons_changed {
        sync_icons(hwnd, true);
    }
}

unsafe fn hide_panel(hwnd: HWND) {
    KillTimer(hwnd, TIMER_HOVER);
    HOVER_UID.store(0, Ordering::Release);
    panel::hide(PANEL.load(Ordering::Acquire) as HWND);
}

unsafe fn schedule_panel(hwnd: HWND, uid: u32) {
    if !settings().hover_panel || TOOLTIP_FALLBACK.load(Ordering::Acquire) {
        return;
    }
    HOVER_UID.store(uid, Ordering::Release);
    SetTimer(hwnd, TIMER_HOVER, HOVER_DELAY_MS, None);
}

unsafe fn show_hover_panel(hwnd: HWND) {
    KillTimer(hwnd, TIMER_HOVER);
    let uid = HOVER_UID.load(Ordering::Acquire);
    if uid == 0 {
        return;
    }
    let view = lock(&DEVICES)
        .iter()
        .find(|e| e.uid == uid && e.icon_shown)
        .map(|e| panel::View {
            name: e.info.name.clone(),
            glyph: e.info.category.glyph(),
            present: e.present,
            reading: e.reading,
            read_at: e.read_at,
            last_valid: e.last_valid,
        });
    let Some(view) = view else {
        return;
    };
    if !panel::show(PANEL.load(Ordering::Acquire) as HWND, hwnd, uid, view) {
        TOOLTIP_FALLBACK.store(true, Ordering::Release);
        sync_icons(hwnd, true);
    }
}

unsafe fn is_device_uid(uid: u32) -> bool {
    lock(&DEVICES).iter().any(|e| e.uid == uid && e.icon_shown)
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let taskbar_created = TASKBAR_CREATED.load(Ordering::Acquire);
    if taskbar_created != 0 && message == taskbar_created {
        // Explorer restarted: every icon must be added again.
        for entry in lock(&DEVICES).iter_mut() {
            entry.icon_shown = false;
        }
        APP_ICON_SHOWN.store(false, Ordering::Release);
        sync_icons(hwnd, true);
        return 0;
    }
    match message {
        WM_TIMER => {
            match wparam {
                TIMER_POLL => poll(hwnd),
                TIMER_HOVER => show_hover_panel(hwnd),
                TIMER_DEVICE_CHANGE => {
                    KillTimer(hwnd, TIMER_DEVICE_CHANGE);
                    poll(hwnd);
                }
                _ => {}
            }
            0
        }
        UPDATE => {
            sync_icons(hwnd, true);
            check_alerts(hwnd);
            0
        }
        RESCAN => {
            poll(hwnd);
            0
        }
        WM_DEVICECHANGE => {
            if wparam == DBT_DEVNODES_CHANGED {
                SetTimer(hwnd, TIMER_DEVICE_CHANGE, DEVICE_CHANGE_DEBOUNCE_MS, None);
            }
            1
        }
        WM_POWERBROADCAST => {
            if matches!(wparam, PBT_APMRESUMEAUTOMATIC | PBT_APMRESUMESUSPEND) {
                SetTimer(hwnd, TIMER_DEVICE_CHANGE, DEVICE_CHANGE_DEBOUNCE_MS, None);
            }
            1
        }
        WM_SETTINGCHANGE | WM_DPICHANGED | WM_DISPLAYCHANGE => {
            hide_panel(hwnd);
            sync_icons(hwnd, true);
            0
        }
        TRAY => {
            let event = (lparam as u32) & 0xffff;
            let uid = (lparam as u32) >> 16;
            if event == NIN_POPUPOPEN {
                if is_device_uid(uid) {
                    schedule_panel(hwnd, uid);
                }
            } else if event == NIN_POPUPCLOSE {
                hide_panel(hwnd);
            } else if event == WM_CONTEXTMENU || event == WM_RBUTTONUP {
                popup_menu(hwnd);
            } else if event == WM_LBUTTONUP {
                poll(hwnd);
            }
            0
        }
        WM_DESTROY => {
            KillTimer(hwnd, TIMER_POLL);
            KillTimer(hwnd, TIMER_DEVICE_CHANGE);
            hide_panel(hwnd);
            let panel = PANEL.swap(0, Ordering::AcqRel) as HWND;
            panel::destroy(panel);
            delete_all_icons(hwnd);
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, message, wparam, lparam),
    }
}

unsafe fn close_legacy_instance() {
    let class = w(LEGACY_MESSAGE_WINDOW_CLASS);
    let title = w(LEGACY_WINDOW_TITLE);
    let legacy = FindWindowW(class.as_ptr(), title.as_ptr());
    if !legacy.is_null() {
        let mut result = 0usize;
        SendMessageTimeoutW(
            legacy,
            WM_CLOSE,
            0,
            0,
            SMTO_ABORTIFHUNG | SMTO_BLOCK,
            1000,
            &mut result,
        );
    }
}

fn main() {
    unsafe {
        // Defense in depth: restrict implicit/dynamic DLL resolution to Windows System32.
        SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32);
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let mutex_name = w(SINGLE_INSTANCE_MUTEX);
        let mutex = CreateMutexW(null(), 0, mutex_name.as_ptr());
        if mutex.is_null() {
            return;
        }
        if GetLastError() == ERROR_ALREADY_EXISTS {
            CloseHandle(mutex);
            return;
        }
        close_legacy_instance();
        let (config, prefs) = Config::load();
        i18n::set_language(config.language);
        *lock(&SETTINGS) = Some(config);
        *lock(&PREFS) = prefs;
        let taskbar_msg = w("TaskbarCreated");
        TASKBAR_CREATED.store(
            RegisterWindowMessageW(taskbar_msg.as_ptr()),
            Ordering::Release,
        );
        let instance = GetModuleHandleW(null());
        let class = w(MESSAGE_WINDOW_CLASS);
        let mut window_class: WNDCLASSW = zeroed();
        window_class.lpfnWndProc = Some(window_proc);
        window_class.hInstance = instance;
        window_class.lpszClassName = class.as_ptr();
        if RegisterClassW(&window_class) == 0 {
            CloseHandle(mutex);
            return;
        }
        // Hidden top-level window: receives shell, timer, device-change and power messages.
        let window_title = w(APP_NAME);
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            class.as_ptr(),
            window_title.as_ptr(),
            WS_OVERLAPPED,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if hwnd.is_null() {
            CloseHandle(mutex);
            return;
        }
        PANEL.store(panel::create(instance) as isize, Ordering::Release);
        // Report-free enumeration so connected devices get their icons immediately.
        if let Some(found) = devices::detect() {
            apply_presence(&mut lock(&DEVICES), &found);
        }
        sync_icons(hwnd, false);
        SetTimer(hwnd, TIMER_POLL, interval_ms(settings()), None);
        poll(hwnd);
        let mut message: MSG = zeroed();
        while GetMessageW(&mut message, null_mut(), 0, 0) > 0 {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
        CloseHandle(mutex);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use model::{Battery, ChargeState};

    fn info(index: usize) -> DeviceInfo {
        protocols::ALL[index].info().unwrap()
    }
    fn reading(percent: u8) -> Reading {
        Reading {
            battery: Battery::Exact(percent),
            charge: ChargeState::Discharging,
        }
    }

    #[test]
    fn legacy_uids_are_preserved_and_dynamic_uids_fit_16_bits() {
        let mut entries = Vec::new();
        apply_presence(&mut entries, &[info(0), info(1)]);
        assert_eq!(entries[0].uid, 1);
        assert_eq!(entries[1].uid, 2);

        let mut dynamic = info(0);
        dynamic.id = model::DeviceId::new("generic-test-device").unwrap();
        dynamic.legacy_uid = Some(1); // already taken: must fall back to a hashed id
        let uid = assign_uid(&dynamic, &entries);
        assert!((DYNAMIC_UID_BASE..DYNAMIC_UID_BASE + DYNAMIC_UID_SPAN).contains(&uid));
        assert!(uid <= 0xffff && uid != APP_ICON_UID);
        assert_eq!(uid, assign_uid(&dynamic, &entries), "uid must be stable");
    }

    #[test]
    fn scan_merge_tracks_presence_and_keeps_last_valid_reading() {
        let mut entries = Vec::new();
        let t0 = Instant::now();
        let first = vec![
            Detected {
                info: info(0),
                reading: Some(reading(48)),
            },
            Detected {
                info: info(1),
                reading: None,
            },
        ];
        assert!(apply_scan(&mut entries, first.clone(), t0));
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].last_valid.map(|v| v.0), Some(reading(48)));
        // Identical scan: nothing visible changed.
        assert!(!apply_scan(&mut entries, first, t0));

        // Headset stops answering, mouse receiver unplugged.
        let second = vec![Detected {
            info: info(0),
            reading: None,
        }];
        assert!(apply_scan(&mut entries, second, t0));
        assert!(entries[0].present && entries[0].reading.is_none());
        assert_eq!(entries[0].last_valid.map(|v| v.0), Some(reading(48)));
        assert!(!entries[1].present);
        assert_eq!(entries[1].uid, 2);

        // Mouse comes back with the same stable tray id.
        let third = vec![Detected {
            info: info(1),
            reading: Some(reading(90)),
        }];
        assert!(apply_scan(&mut entries, third, t0));
        assert!(entries[1].present && !entries[0].present);
        assert_eq!(entries.len(), 2);
    }

    #[test]
    fn menu_text_escapes_mnemonics() {
        assert_eq!(menu_text("A&B"), "A&&B");
    }

    #[test]
    fn handles_multiple_devices_sleep_and_disconnect_cycles() {
        let mut entries = Vec::new();
        let t0 = Instant::now();
        let mut batch = Vec::new();
        for index in 0..12u8 {
            batch.push(Detected {
                info: DeviceInfo {
                    id: model::DeviceId::new(&format!("sim-dev-{index}")).unwrap(),
                    name: format!("Simulated Device {index}"),
                    manufacturer: "Test".into(),
                    model: format!("Model {index}"),
                    category: model::Category::Other,
                    connection: model::Connection::Bluetooth,
                    legacy_uid: None,
                },
                reading: Some(reading(20 + index * 5)),
            });
        }
        assert!(apply_scan(&mut entries, batch.clone(), t0));
        assert_eq!(entries.len(), 12);
        // All 12 dynamic tray UIDs must be distinct and within 16-bit range.
        let mut uids: Vec<u32> = entries.iter().map(|e| e.uid).collect();
        uids.sort_unstable();
        uids.dedup();
        assert_eq!(uids.len(), 12);

        // Simulate half sleeping (present, reading: None) and half disconnected.
        let half_sleeping: Vec<Detected> = batch[..6]
            .iter()
            .map(|d| Detected {
                info: d.info.clone(),
                reading: None,
            })
            .collect();
        assert!(apply_scan(&mut entries, half_sleeping, t0));
        for entry in &entries[..6] {
            assert!(entry.present && entry.reading.is_none());
            assert!(entry.last_valid.is_some());
        }
        for entry in &entries[6..] {
            assert!(!entry.present && entry.reading.is_none());
            assert!(entry.last_valid.is_some());
        }
    }
}
