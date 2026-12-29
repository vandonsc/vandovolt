use crate::{i18n::Language, model::is_valid_device_id};
use std::{
    env, fs,
    io::Read,
    path::{Component, Path, PathBuf},
    ptr::null_mut,
};
use windows_sys::Win32::System::Registry::*;

const RUN_SUBKEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const APP_DIR_NAME: &str = "VandoVolt";
const LEGACY_APP_DIR_NAME: &str = "PeripheralBattery";
const STARTUP_VALUE_NAME: &str = "VandoVolt";
const LEGACY_STARTUP_VALUE_NAME: &str = "PeripheralBattery";
const CONFIG_FILE_NAME: &str = "config.ini";
const EXE_FILE_NAME: &str = "VandoVolt.exe";
const MAX_CONFIG_BYTES: u64 = 64 * 1024;
const MAX_DEVICE_PREFS: usize = 64;
const DEVICE_KEY_PREFIX: &str = "device.";

/// Per-device preferences, keyed by the stable device id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DevicePref {
    pub id: String,
    pub visible: bool,
    pub alerts: bool,
}

impl DevicePref {
    fn new(id: &str) -> Self {
        Self {
            id: id.to_owned(),
            visible: true,
            alerts: true,
        }
    }
    fn is_default(&self) -> bool {
        self.visible && self.alerts
    }
}

/// Effective preference for a device (defaults when never customized).
pub fn pref(prefs: &[DevicePref], id: &str) -> DevicePref {
    prefs
        .iter()
        .find(|p| p.id == id)
        .cloned()
        .unwrap_or_else(|| DevicePref::new(id))
}

/// Updates (or creates, within limits) the preference of a valid device id.
pub fn update_pref(prefs: &mut Vec<DevicePref>, id: &str, change: impl FnOnce(&mut DevicePref)) {
    if !is_valid_device_id(id) {
        return;
    }
    if let Some(existing) = prefs.iter_mut().find(|p| p.id == id) {
        change(existing);
        return;
    }
    if prefs.len() >= MAX_DEVICE_PREFS {
        return;
    }
    let mut created = DevicePref::new(id);
    change(&mut created);
    prefs.push(created);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    IconPercent,
    Percent,
    Gauge,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    pub style: Style,
    pub interval_minutes: u32,
    pub start_with_windows: bool,
    pub alerts: bool,
    pub hover_panel: bool,
    pub language: Language,
}

fn w(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(Some(0)).collect()
}

fn paths() -> Option<(PathBuf, PathBuf)> {
    let local = PathBuf::from(env::var_os("LOCALAPPDATA")?);
    Some((
        local.join(APP_DIR_NAME).join(CONFIG_FILE_NAME),
        local.join(LEGACY_APP_DIR_NAME).join(CONFIG_FILE_NAME),
    ))
}

fn installed_exe_path() -> Option<PathBuf> {
    let local = PathBuf::from(env::var_os("LOCALAPPDATA")?);
    Some(local.join(APP_DIR_NAME).join(EXE_FILE_NAME))
}

fn is_cargo_target_exe(path: &Path) -> bool {
    let mut saw_target = false;
    for component in path.components() {
        let Component::Normal(segment) = component else {
            continue;
        };
        if segment.eq_ignore_ascii_case("target") {
            saw_target = true;
        } else if saw_target
            && (segment.eq_ignore_ascii_case("debug") || segment.eq_ignore_ascii_case("release"))
        {
            return true;
        }
    }
    false
}

fn preferred_startup_exe() -> Option<PathBuf> {
    let current = env::current_exe().ok()?;
    if is_cargo_target_exe(&current) {
        if let Some(installed) = installed_exe_path() {
            if installed.is_file() {
                return Some(installed);
            }
        }
    }
    Some(current)
}

fn registry_value_exists(name: &str) -> bool {
    let subkey = w(RUN_SUBKEY);
    let value_name = w(name);
    let mut size = 0u32;
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            value_name.as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            null_mut(),
            &mut size,
        ) == 0
    }
}

fn startup_exists() -> bool {
    registry_value_exists(STARTUP_VALUE_NAME)
}

fn read_bounded(path: &Path) -> Option<Vec<u8>> {
    let file = fs::File::open(path).ok()?;
    let len = file.metadata().ok()?.len();
    if len > MAX_CONFIG_BYTES {
        return None;
    }
    let mut bytes = Vec::with_capacity(len as usize);
    file.take(MAX_CONFIG_BYTES + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    if bytes.len() as u64 > MAX_CONFIG_BYTES {
        return None;
    }
    Some(bytes)
}

fn read_config_text(path: &Path) -> Option<String> {
    String::from_utf8(read_bounded(path)?).ok()
}

fn write_atomic(path: &Path, contents: &str) -> bool {
    let Some(directory) = path.parent() else {
        return false;
    };
    if fs::create_dir_all(directory).is_err() {
        return false;
    }
    let temporary = directory.join("config.ini.tmp");
    if fs::write(&temporary, contents).is_err() {
        let _ = fs::remove_file(&temporary);
        return false;
    }
    if fs::rename(&temporary, path).is_ok() {
        return true;
    }
    let _ = fs::remove_file(&temporary);
    false
}

fn migrate_config_files(current: &Path, legacy: &Path) -> bool {
    if current.exists() || !legacy.is_file() {
        return false;
    }
    let Some(legacy_bytes) = read_bounded(legacy) else {
        return false;
    };
    if std::str::from_utf8(&legacy_bytes).is_err() {
        return false;
    }
    let Some(directory) = current.parent() else {
        return false;
    };
    if fs::create_dir_all(directory).is_err() {
        return false;
    }
    let temporary = directory.join("config.ini.migrating");
    let migrated = fs::write(&temporary, &legacy_bytes).is_ok()
        && matches!(read_bounded(&temporary), Some(written) if written == legacy_bytes)
        && !current.exists()
        && fs::rename(&temporary, current).is_ok();
    if !migrated {
        let _ = fs::remove_file(&temporary);
    }
    migrated
}

fn migrate_config() -> Option<PathBuf> {
    let (current, legacy) = paths()?;
    let _ = migrate_config_files(&current, &legacy);
    Some(current)
}

fn parse_ini(text: &str, config: &mut Config, prefs: &mut Vec<DevicePref>) {
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with(';') {
            continue;
        }
        let Some((key, value)) = trimmed.split_once('=') else {
            continue;
        };
        match key.trim() {
            "style" => {
                config.style = match value.trim() {
                    "percent" => Style::Percent,
                    "gauge" => Style::Gauge,
                    _ => Style::IconPercent,
                }
            }
            "interval" => {
                if let Ok(value) = value.trim().parse() {
                    if matches!(value, 1 | 5 | 10 | 15 | 30) {
                        config.interval_minutes = value;
                    }
                }
            }
            "startup" => config.start_with_windows = value.trim() == "true",
            "alerts" => config.alerts = value.trim() != "false",
            "hover_panel" => config.hover_panel = value.trim() != "false",
            "language" => {
                config.language = match value.trim().to_ascii_lowercase().as_str() {
                    "pt-br" | "pt_br" | "pt" => Language::PtBr,
                    "en" | "en-us" | "en_us" => Language::En,
                    _ => Language::Auto,
                }
            }
            other => {
                let Some((id, field)) = other
                    .strip_prefix(DEVICE_KEY_PREFIX)
                    .and_then(|rest| rest.rsplit_once('.'))
                else {
                    continue;
                };
                let enabled = value.trim() != "false";
                match field {
                    "visible" => update_pref(prefs, id, |p| p.visible = enabled),
                    "alerts" => update_pref(prefs, id, |p| p.alerts = enabled),
                    _ => {}
                }
            }
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            style: Style::IconPercent,
            interval_minutes: 5,
            start_with_windows: startup_exists(),
            alerts: true,
            hover_panel: true,
            language: Language::Auto,
        }
    }
}

impl Config {
    pub fn load() -> (Self, Vec<DevicePref>) {
        let mut result = Self::default();
        let mut prefs = Vec::new();
        let Some(path) = migrate_config() else {
            return (result, prefs);
        };
        migrate_startup_entry();
        if let Some(text) = read_config_text(&path) {
            parse_ini(&text, &mut result, &mut prefs);
        }
        // The registry is authoritative because installers or the user may have
        // changed this setting outside the application.
        result.start_with_windows = startup_exists();
        (result, prefs)
    }

    fn to_ini_string(self, prefs: &[DevicePref]) -> String {
        let style = match self.style {
            Style::IconPercent => "icon_percent",
            Style::Percent => "percent",
            Style::Gauge => "gauge",
        };
        let language = match self.language {
            Language::Auto => "auto",
            Language::PtBr => "pt-BR",
            Language::En => "en",
        };
        let mut text = format!(
            "style={style}\ninterval={}\nstartup={}\nalerts={}\nhover_panel={}\nlanguage={language}\n",
            self.interval_minutes, self.start_with_windows, self.alerts, self.hover_panel
        );
        for pref in prefs
            .iter()
            .filter(|p| !p.is_default() && is_valid_device_id(&p.id))
            .take(MAX_DEVICE_PREFS)
        {
            text.push_str(&format!(
                "{DEVICE_KEY_PREFIX}{id}.visible={}\n{DEVICE_KEY_PREFIX}{id}.alerts={}\n",
                pref.visible,
                pref.alerts,
                id = pref.id
            ));
        }
        text
    }

    pub fn save(self, prefs: &[DevicePref]) {
        let Some((path, _)) = paths() else { return };
        let _ = write_atomic(&path, &self.to_ini_string(prefs));
    }

    pub fn apply_startup(enabled: bool) -> bool {
        let exe = if enabled {
            let Ok(exe) = env::current_exe() else {
                return false;
            };
            Some(exe)
        } else {
            None
        };
        apply_startup_with_exe(exe.as_deref())
    }
}

fn delete_legacy_startup_only() {
    let key_name = w(RUN_SUBKEY);
    let legacy_value_name = w(LEGACY_STARTUP_VALUE_NAME);
    let mut key: HKEY = null_mut();
    unsafe {
        if RegCreateKeyExW(
            HKEY_CURRENT_USER,
            key_name.as_ptr(),
            0,
            std::ptr::null(),
            0,
            KEY_SET_VALUE,
            null_mut(),
            &mut key,
            null_mut(),
        ) == 0
        {
            let _ = RegDeleteValueW(key, legacy_value_name.as_ptr());
            RegCloseKey(key);
        }
    }
}

fn apply_startup_with_exe(exe: Option<&Path>) -> bool {
    let key_name = w(RUN_SUBKEY);
    let value_name = w(STARTUP_VALUE_NAME);
    let legacy_value_name = w(LEGACY_STARTUP_VALUE_NAME);
    let mut key: HKEY = null_mut();
    unsafe {
        if RegCreateKeyExW(
            HKEY_CURRENT_USER,
            key_name.as_ptr(),
            0,
            std::ptr::null(),
            0,
            KEY_SET_VALUE,
            null_mut(),
            &mut key,
            null_mut(),
        ) != 0
        {
            return false;
        }
        let result = if let Some(exe) = exe {
            let value = w(&format!("\"{}\"", exe.display()));
            let written = RegSetValueExW(
                key,
                value_name.as_ptr(),
                0,
                REG_SZ,
                value.as_ptr() as *const u8,
                (value.len() * 2) as u32,
            ) == 0
                && startup_exists();
            if written {
                let _ = RegDeleteValueW(key, legacy_value_name.as_ptr());
            }
            written
        } else {
            let current_removed =
                RegDeleteValueW(key, value_name.as_ptr()) == 0 || !startup_exists();
            let legacy_removed = RegDeleteValueW(key, legacy_value_name.as_ptr()) == 0
                || !registry_value_exists(LEGACY_STARTUP_VALUE_NAME);
            current_removed && legacy_removed
        };
        RegCloseKey(key);
        result
    }
}

fn migrate_startup_entry() {
    if !registry_value_exists(LEGACY_STARTUP_VALUE_NAME) {
        return;
    }
    if startup_exists() {
        // VandoVolt already has an active Run entry; remove only the duplicate legacy entry.
        delete_legacy_startup_only();
        return;
    }
    if let Some(exe) = preferred_startup_exe() {
        let _ = apply_startup_with_exe(Some(&exe));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = env::temp_dir().join(format!(
            "vandovolt_test_{label}_{}_{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn ini_roundtrip_and_invalid_values() {
        let original = Config {
            style: Style::Gauge,
            interval_minutes: 15,
            start_with_windows: true,
            alerts: false,
            hover_panel: false,
            language: Language::En,
        };
        let mut prefs = Vec::new();
        update_pref(&mut prefs, "nzxt-lift-elite-wireless", |p| {
            p.visible = false
        });
        update_pref(&mut prefs, "hyperx-cloud-iii-wireless", |p| p.alerts = true);
        let serialized = original.to_ini_string(&prefs);
        // Default preferences are not written, keeping the file minimal.
        assert!(!serialized.contains("hyperx"));
        let mut parsed = Config {
            style: Style::IconPercent,
            interval_minutes: 5,
            start_with_windows: false,
            alerts: true,
            hover_panel: true,
            language: Language::Auto,
        };
        let mut parsed_prefs = Vec::new();
        parse_ini(&serialized, &mut parsed, &mut parsed_prefs);
        assert_eq!(parsed, original);
        assert!(!pref(&parsed_prefs, "nzxt-lift-elite-wireless").visible);
        assert!(pref(&parsed_prefs, "nzxt-lift-elite-wireless").alerts);
        assert!(pref(&parsed_prefs, "unknown-device").visible);

        // Invalid interval and unknown keys must leave validated fields intact.
        parse_ini(
            "# comment\ninterval=99\nstyle=percent\nunknown=1\n",
            &mut parsed,
            &mut parsed_prefs,
        );
        assert_eq!(parsed.interval_minutes, 15);
        assert_eq!(parsed.style, Style::Percent);
    }

    #[test]
    fn device_prefs_reject_invalid_ids_and_respect_limit() {
        let mut config = Config {
            style: Style::IconPercent,
            interval_minutes: 5,
            start_with_windows: false,
            alerts: true,
            hover_panel: true,
            language: Language::Auto,
        };
        let mut prefs = Vec::new();
        parse_ini(
            "device.Bad Id.visible=false\ndevice..alerts=false\ndevice.ok-1.color=red\ndevice.ok-2.alerts=false\n",
            &mut config,
            &mut prefs,
        );
        assert_eq!(prefs.len(), 1);
        assert_eq!(prefs[0].id, "ok-2");
        assert!(!prefs[0].alerts);

        let mut many = String::new();
        for index in 0..200 {
            many.push_str(&format!("device.d{index}.visible=false\n"));
        }
        let mut limited = Vec::new();
        parse_ini(&many, &mut config, &mut limited);
        assert_eq!(limited.len(), MAX_DEVICE_PREFS);
    }

    #[test]
    fn config_parser_rejects_traversal_and_control_char_device_ids() {
        let mut config = Config {
            style: Style::IconPercent,
            interval_minutes: 5,
            start_with_windows: false,
            alerts: true,
            hover_panel: true,
            language: Language::Auto,
        };
        let mut prefs = Vec::new();
        parse_ini(
            "device...\\evil.visible=false\ndevice.a/b.alerts=false\ndevice.ctrl\x00id.visible=false\ninterval=-5\nstyle=../../x\n",
            &mut config,
            &mut prefs,
        );
        assert!(prefs.is_empty());
        assert_eq!(config.interval_minutes, 5);
        assert_eq!(config.style, Style::IconPercent);
    }

    #[test]
    fn legacy_migration_preserves_source_and_never_overwrites_current() {
        let root = unique_temp_dir("migration");
        let legacy = root.join("PeripheralBattery").join("config.ini");
        let current = root.join("VandoVolt").join("config.ini");
        fs::create_dir_all(legacy.parent().unwrap()).unwrap();
        let legacy_contents =
            "style=gauge\ninterval=10\nstartup=true\nalerts=false\nhover_panel=true\n";
        fs::write(&legacy, legacy_contents).unwrap();

        assert!(migrate_config_files(&current, &legacy));
        assert_eq!(fs::read_to_string(&current).unwrap(), legacy_contents);
        assert_eq!(fs::read_to_string(&legacy).unwrap(), legacy_contents);

        // Idempotency: existing VandoVolt config must never be overwritten by legacy config.
        let updated_contents =
            "style=percent\ninterval=30\nstartup=false\nalerts=true\nhover_panel=false\n";
        assert!(write_atomic(&current, updated_contents));
        assert!(!migrate_config_files(&current, &legacy));
        assert_eq!(fs::read_to_string(&current).unwrap(), updated_contents);

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn oversized_config_is_rejected() {
        let root = unique_temp_dir("oversized");
        let big = root.join("config.ini");
        let oversized = vec![b'a'; (MAX_CONFIG_BYTES as usize) + 16];
        fs::write(&big, oversized).unwrap();
        assert!(read_bounded(&big).is_none());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn detects_cargo_target_executable_paths() {
        assert!(is_cargo_target_exe(Path::new(
            r"F:\PROG\vandovolt\target\release\VandoVolt.exe"
        )));
        assert!(is_cargo_target_exe(Path::new(
            r"F:\PROG\vandovolt\target\x86_64-pc-windows-msvc\release\VandoVolt.exe"
        )));
        assert!(!is_cargo_target_exe(Path::new(
            r"C:\Users\vando\AppData\Local\VandoVolt\VandoVolt.exe"
        )));
    }
}
