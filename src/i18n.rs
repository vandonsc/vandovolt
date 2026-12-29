//! Lightweight zero-dependency localization (`pt-BR` and `en`).
//!
//! Uses static string tables so UI, menu, panel, and model logic are never duplicated.

use std::sync::atomic::{AtomicU8, Ordering};

const LANG_PT_BR: u8 = 0;
const LANG_EN: u8 = 1;
const PRIMARY_LANG_PORTUGUESE: u16 = 0x16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    Auto,
    PtBr,
    En,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActiveLang {
    PtBr,
    En,
}

static ACTIVE: AtomicU8 = AtomicU8::new(LANG_PT_BR);

#[link(name = "kernel32")]
extern "system" {
    fn GetUserDefaultUILanguage() -> u16;
}

pub fn detect_system_lang() -> ActiveLang {
    // SAFETY: `GetUserDefaultUILanguage` takes no pointers and returns a Win32 LANGID.
    let lang_id = unsafe { GetUserDefaultUILanguage() };
    if (lang_id & 0x03ff) == PRIMARY_LANG_PORTUGUESE {
        ActiveLang::PtBr
    } else {
        ActiveLang::En
    }
}

pub fn set_language(pref: Language) {
    let resolved = match pref {
        Language::Auto => detect_system_lang(),
        Language::PtBr => ActiveLang::PtBr,
        Language::En => ActiveLang::En,
    };
    let code = match resolved {
        ActiveLang::PtBr => LANG_PT_BR,
        ActiveLang::En => LANG_EN,
    };
    ACTIVE.store(code, Ordering::Release);
}

pub fn active() -> ActiveLang {
    match ACTIVE.load(Ordering::Acquire) {
        LANG_EN => ActiveLang::En,
        _ => ActiveLang::PtBr,
    }
}

pub struct Strings {
    pub cat_mouse: &'static str,
    pub cat_headset: &'static str,
    pub cat_headphones: &'static str,
    pub cat_keyboard: &'static str,
    pub cat_gamepad: &'static str,
    pub cat_other: &'static str,

    pub conn_usb_hid: &'static str,
    pub conn_usb_receiver: &'static str,
    pub conn_usb_cable: &'static str,
    pub conn_bluetooth: &'static str,
    pub conn_xinput: &'static str,
    pub conn_unknown: &'static str,

    pub approx_critical: &'static str,
    pub approx_low: &'static str,
    pub approx_medium: &'static str,
    pub approx_high: &'static str,
    pub approx_full: &'static str,

    pub approx_critical_title: &'static str,
    pub approx_low_title: &'static str,
    pub approx_medium_title: &'static str,
    pub approx_high_title: &'static str,
    pub approx_full_title: &'static str,

    pub tag_critical: &'static str,
    pub tag_low: &'static str,
    pub tag_medium: &'static str,
    pub tag_high: &'static str,
    pub tag_full: &'static str,

    pub approx_short_suffix: &'static str,
    pub approx_prefix: &'static str,
    pub level_unknown: &'static str,
    pub state_charging_suffix: &'static str,
    pub state_full_suffix: &'static str,

    pub status_disconnected: &'static str,
    pub status_no_response: &'static str,
    pub panel_disconnected: &'static str,
    pub panel_no_response: &'static str,
    pub panel_charging_approx: &'static str,
    pub panel_charging: &'static str,
    pub panel_low_approx: &'static str,
    pub panel_low: &'static str,
    pub panel_full: &'static str,
    pub panel_approx: &'static str,
    pub panel_connected: &'static str,
    pub panel_discharging: &'static str,

    pub ago_now: &'static str,
    pub ago_min_prefix: &'static str,
    pub ago_min_suffix: &'static str,
    pub ago_hr_prefix: &'static str,
    pub ago_hr_suffix: &'static str,
    pub updated_prefix: &'static str,
    pub last_reading_prefix: &'static str,
    pub not_updated_yet: &'static str,
    pub no_valid_reading: &'static str,

    pub tip_no_devices: &'static str,
    pub tip_hidden_devices: &'static str,
    pub alert_title_suffix: &'static str,

    pub menu_devices: &'static str,
    pub menu_no_devices_detected: &'static str,
    pub menu_no_devices_connected: &'static str,
    pub menu_state_prefix: &'static str,
    pub menu_category_label: &'static str,
    pub menu_connection_label: &'static str,
    pub menu_show_tray_icon: &'static str,
    pub menu_low_battery_alerts: &'static str,
    pub menu_display_style: &'static str,
    pub menu_style_icon_percent: &'static str,
    pub menu_style_percent: &'static str,
    pub menu_style_gauge: &'static str,
    pub menu_update_interval: &'static str,
    pub menu_1_minute: &'static str,
    pub menu_minutes_word: &'static str,
    pub menu_default_suffix: &'static str,
    pub menu_language: &'static str,
    pub menu_lang_auto: &'static str,
    pub menu_start_with_windows: &'static str,
    pub menu_hover_panel: &'static str,
    pub menu_refresh_now: &'static str,
    pub menu_exit: &'static str,

    pub xinput_name_prefix: &'static str,
    pub xinput_model_prefix: &'static str,
    pub bt_default_name: &'static str,
}

static PT_BR: Strings = Strings {
    cat_mouse: "Mouse",
    cat_headset: "Headset",
    cat_headphones: "Fones de ouvido",
    cat_keyboard: "Teclado",
    cat_gamepad: "Controle",
    cat_other: "Periférico",

    conn_usb_hid: "USB HID",
    conn_usb_receiver: "Receptor USB 2.4 GHz",
    conn_usb_cable: "Cabo USB",
    conn_bluetooth: "Bluetooth",
    conn_xinput: "XInput",
    conn_unknown: "Desconhecida",

    approx_critical: "crítico",
    approx_low: "baixo",
    approx_medium: "médio",
    approx_high: "alto",
    approx_full: "cheio",

    approx_critical_title: "Crítico",
    approx_low_title: "Baixo",
    approx_medium_title: "Médio",
    approx_high_title: "Alto",
    approx_full_title: "Cheio",

    tag_critical: "CR",
    tag_low: "BX",
    tag_medium: "MD",
    tag_high: "AL",
    tag_full: "CH",

    approx_short_suffix: "(aprox.)",
    approx_prefix: "nível aproximado: ",
    level_unknown: "nível desconhecido",
    state_charging_suffix: " — carregando",
    state_full_suffix: " — carga completa",

    status_disconnected: "desconectado",
    status_no_response: "sem resposta",
    panel_disconnected: "Desconectado",
    panel_no_response: "Sem resposta do dispositivo",
    panel_charging_approx: "Conectado · carregando (aprox.)",
    panel_charging: "Conectado · carregando",
    panel_low_approx: "Conectado · bateria baixa (aprox.)",
    panel_low: "Conectado · bateria baixa",
    panel_full: "Conectado · carga completa",
    panel_approx: "Conectado · nível aproximado",
    panel_connected: "Conectado",
    panel_discharging: "Conectado · descarregando",

    ago_now: "agora",
    ago_min_prefix: "há ",
    ago_min_suffix: " min",
    ago_hr_prefix: "há ",
    ago_hr_suffix: " h",
    updated_prefix: "Atualizado ",
    last_reading_prefix: "Última leitura: ",
    not_updated_yet: "Ainda não atualizado",
    no_valid_reading: "Nenhuma leitura válida recebida",

    tip_no_devices: "nenhum dispositivo compatível detectado",
    tip_hidden_devices: "ícones de dispositivos ocultos",
    alert_title_suffix: "Bateria baixa",

    menu_devices: "Dispositivos",
    menu_no_devices_detected: "Nenhum dispositivo compatível detectado",
    menu_no_devices_connected: "Nenhum dispositivo compatível conectado",
    menu_state_prefix: "Estado",
    menu_category_label: "Categoria",
    menu_connection_label: "Conexão",
    menu_show_tray_icon: "Mostrar ícone na área de notificação",
    menu_low_battery_alerts: "Alertas de bateria baixa",
    menu_display_style: "Estilo de exibição",
    menu_style_icon_percent: "Ícone + porcentagem",
    menu_style_percent: "Somente porcentagem",
    menu_style_gauge: "Ícone com indicador de carga",
    menu_update_interval: "Intervalo de atualização",
    menu_1_minute: "1 minuto",
    menu_minutes_word: "minutos",
    menu_default_suffix: " (padrão)",
    menu_language: "Idioma",
    menu_lang_auto: "Automático (Windows)",
    menu_start_with_windows: "Iniciar com o Windows",
    menu_hover_panel: "Exibir painel de bateria ao passar o mouse",
    menu_refresh_now: "Atualizar agora",
    menu_exit: "Sair",

    xinput_name_prefix: "Controle XInput",
    xinput_model_prefix: "Controle sem fio (slot",
    bt_default_name: "Dispositivo Bluetooth",
};

static EN: Strings = Strings {
    cat_mouse: "Mouse",
    cat_headset: "Headset",
    cat_headphones: "Headphones",
    cat_keyboard: "Keyboard",
    cat_gamepad: "Gamepad",
    cat_other: "Peripheral",

    conn_usb_hid: "USB HID",
    conn_usb_receiver: "2.4 GHz USB Receiver",
    conn_usb_cable: "USB Cable",
    conn_bluetooth: "Bluetooth",
    conn_xinput: "XInput",
    conn_unknown: "Unknown",

    approx_critical: "critical",
    approx_low: "low",
    approx_medium: "medium",
    approx_high: "high",
    approx_full: "full",

    approx_critical_title: "Critical",
    approx_low_title: "Low",
    approx_medium_title: "Medium",
    approx_high_title: "High",
    approx_full_title: "Full",

    tag_critical: "CR",
    tag_low: "LO",
    tag_medium: "MD",
    tag_high: "HI",
    tag_full: "FL",

    approx_short_suffix: "(approx.)",
    approx_prefix: "approx. level: ",
    level_unknown: "unknown level",
    state_charging_suffix: " — charging",
    state_full_suffix: " — fully charged",

    status_disconnected: "disconnected",
    status_no_response: "no response",
    panel_disconnected: "Disconnected",
    panel_no_response: "Device not responding",
    panel_charging_approx: "Connected · charging (approx.)",
    panel_charging: "Connected · charging",
    panel_low_approx: "Connected · low battery (approx.)",
    panel_low: "Connected · low battery",
    panel_full: "Connected · fully charged",
    panel_approx: "Connected · approx. level",
    panel_connected: "Connected",
    panel_discharging: "Connected · discharging",

    ago_now: "just now",
    ago_min_prefix: "",
    ago_min_suffix: " min ago",
    ago_hr_prefix: "",
    ago_hr_suffix: " h ago",
    updated_prefix: "Updated ",
    last_reading_prefix: "Last reading: ",
    not_updated_yet: "Not updated yet",
    no_valid_reading: "No valid reading received",

    tip_no_devices: "no compatible device detected",
    tip_hidden_devices: "device icons hidden",
    alert_title_suffix: "Low battery",

    menu_devices: "Devices",
    menu_no_devices_detected: "No compatible devices detected",
    menu_no_devices_connected: "No compatible devices connected",
    menu_state_prefix: "Status",
    menu_category_label: "Category",
    menu_connection_label: "Connection",
    menu_show_tray_icon: "Show icon in notification area",
    menu_low_battery_alerts: "Low battery alerts",
    menu_display_style: "Display style",
    menu_style_icon_percent: "Icon + percentage",
    menu_style_percent: "Percentage only",
    menu_style_gauge: "Icon with charge gauge",
    menu_update_interval: "Update interval",
    menu_1_minute: "1 minute",
    menu_minutes_word: "minutes",
    menu_default_suffix: " (default)",
    menu_language: "Language",
    menu_lang_auto: "Automatic (Windows)",
    menu_start_with_windows: "Start with Windows",
    menu_hover_panel: "Show battery panel on hover",
    menu_refresh_now: "Refresh now",
    menu_exit: "Exit",

    xinput_name_prefix: "XInput Controller",
    xinput_model_prefix: "Wireless controller (slot",
    bt_default_name: "Bluetooth Device",
};

pub fn t() -> &'static Strings {
    match active() {
        ActiveLang::PtBr => &PT_BR,
        ActiveLang::En => &EN,
    }
}

#[cfg(test)]
pub static TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switches_between_pt_br_and_en() {
        let _guard = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        set_language(Language::En);
        assert_eq!(active(), ActiveLang::En);
        assert_eq!(t().menu_exit, "Exit");
        assert_eq!(t().tag_low, "LO");

        set_language(Language::PtBr);
        assert_eq!(active(), ActiveLang::PtBr);
        assert_eq!(t().menu_exit, "Sair");
        assert_eq!(t().tag_low, "BX");
    }
}
