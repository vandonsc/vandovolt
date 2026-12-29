//! Device model shared by protocols, the device manager, tray icons, menu and panel.
//!
//! Battery information is modelled honestly: protocols that only expose coarse
//! levels must report `Battery::Approximate`, never an invented percentage.

use crate::i18n;

/// Exact readings at or below this value are treated as low battery.
pub const LOW_BATTERY_PERCENT: u8 = 10;
const MAX_DEVICE_ID_LEN: usize = 64;

/// Returns true for identifiers safe to persist in `config.ini` and to use as keys.
pub fn is_valid_device_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_DEVICE_ID_LEN
        && value.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'.' | b'_')
        })
}

/// Stable identifier of a physical device model/unit, independent of HID interface order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceId(String);

impl DeviceId {
    pub fn new(value: &str) -> Option<Self> {
        is_valid_device_id(value).then(|| Self(value.to_owned()))
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

// Variants not yet produced by any protocol are reserved for later roadmap stages.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Mouse,
    Headset,
    Headphones,
    Keyboard,
    Gamepad,
    Other,
}

impl Category {
    pub fn label(self) -> &'static str {
        let s = i18n::t();
        match self {
            Self::Mouse => s.cat_mouse,
            Self::Headset => s.cat_headset,
            Self::Headphones => s.cat_headphones,
            Self::Keyboard => s.cat_keyboard,
            Self::Gamepad => s.cat_gamepad,
            Self::Other => s.cat_other,
        }
    }
    pub fn glyph(self) -> Glyph {
        match self {
            Self::Headset | Self::Headphones => Glyph::Headset,
            Self::Mouse => Glyph::Mouse,
            Self::Keyboard => Glyph::Keyboard,
            Self::Gamepad => Glyph::Gamepad,
            Self::Other => Glyph::Generic,
        }
    }
}

/// Visual symbol used by tray icons and the hover panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glyph {
    Headset,
    Mouse,
    Keyboard,
    Gamepad,
    Generic,
}

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Connection {
    /// USB HID interface whose physical link (cable or receiver) is not distinguished.
    UsbHid,
    UsbReceiver,
    UsbCable,
    Bluetooth,
    XInput,
    Unknown,
}

impl Connection {
    pub fn label(self) -> &'static str {
        let s = i18n::t();
        match self {
            Self::UsbHid => s.conn_usb_hid,
            Self::UsbReceiver => s.conn_usb_receiver,
            Self::UsbCable => s.conn_usb_cable,
            Self::Bluetooth => s.conn_bluetooth,
            Self::XInput => s.conn_xinput,
            Self::Unknown => s.conn_unknown,
        }
    }
}

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApproxLevel {
    Critical,
    Low,
    Medium,
    High,
    Full,
}

impl ApproxLevel {
    pub fn label(self) -> &'static str {
        let s = i18n::t();
        match self {
            Self::Critical => s.approx_critical,
            Self::Low => s.approx_low,
            Self::Medium => s.approx_medium,
            Self::High => s.approx_high,
            Self::Full => s.approx_full,
        }
    }
    pub fn title(self) -> &'static str {
        let s = i18n::t();
        match self {
            Self::Critical => s.approx_critical_title,
            Self::Low => s.approx_low_title,
            Self::Medium => s.approx_medium_title,
            Self::High => s.approx_high_title,
            Self::Full => s.approx_full_title,
        }
    }
    /// Short 2-letter tier tag for compact 16 px tray icons (never a fake percentage).
    pub fn compact_tag(self) -> &'static str {
        let s = i18n::t();
        match self {
            Self::Critical => s.tag_critical,
            Self::Low => s.tag_low,
            Self::Medium => s.tag_medium,
            Self::High => s.tag_high,
            Self::Full => s.tag_full,
        }
    }
    /// Visual fill for progress bars only; never displayed as a number.
    pub fn nominal_fraction(self) -> f32 {
        match self {
            Self::Critical => 0.1,
            Self::Low => 0.25,
            Self::Medium => 0.5,
            Self::High => 0.75,
            Self::Full => 1.0,
        }
    }
}

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Battery {
    Exact(u8),
    Approximate(ApproxLevel),
    Unknown,
}

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChargeState {
    Charging,
    Discharging,
    Full,
    Unknown,
}

/// One validated battery reading returned by a protocol.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reading {
    pub battery: Battery,
    pub charge: ChargeState,
}

/// Level consumed by the compact tray renderer, preserving the distinction
/// between exact percentages and approximate hardware tiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayLevel {
    Exact { percent: u8, charging: bool },
    Approximate { level: ApproxLevel, charging: bool },
}

impl TrayLevel {
    pub fn is_charging(self) -> bool {
        match self {
            Self::Exact { charging, .. } | Self::Approximate { charging, .. } => charging,
        }
    }
    pub fn is_low(self) -> bool {
        match self {
            Self::Exact { percent, .. } => percent <= LOW_BATTERY_PERCENT,
            Self::Approximate { level, .. } => level == ApproxLevel::Critical,
        }
    }
    /// Visual fill ratio (0..=100) for gauge silhouettes only; never printed as a number for approximate tiers.
    pub fn fill_percent(self) -> i32 {
        match self {
            Self::Exact { percent, .. } => i32::from(percent.min(100)),
            Self::Approximate { level, .. } => (level.nominal_fraction() * 100.0).round() as i32,
        }
    }
    pub fn text(self, percent_sign: bool) -> String {
        match self {
            Self::Exact { percent, .. } => {
                if percent_sign {
                    format!("{percent}%")
                } else {
                    percent.to_string()
                }
            }
            Self::Approximate { level, .. } => level.compact_tag().into(),
        }
    }
}

impl Reading {
    pub fn is_charging(self) -> bool {
        self.charge == ChargeState::Charging
    }
    pub fn is_low(self) -> bool {
        match self.battery {
            Battery::Exact(percent) => percent <= LOW_BATTERY_PERCENT,
            Battery::Approximate(level) => level == ApproxLevel::Critical,
            Battery::Unknown => false,
        }
    }
    /// Converts a reading for the tray icon without inventing percentages for approximate levels.
    pub fn tray_level(self) -> Option<TrayLevel> {
        match self.battery {
            Battery::Exact(percent) => Some(TrayLevel::Exact {
                percent: percent.min(100),
                charging: self.is_charging(),
            }),
            Battery::Approximate(level) => Some(TrayLevel::Approximate {
                level,
                charging: self.is_charging(),
            }),
            Battery::Unknown => None,
        }
    }
    pub fn short_label(self) -> String {
        let s = i18n::t();
        match self.battery {
            Battery::Exact(percent) => format!("{percent}%"),
            Battery::Approximate(level) => format!("{} {}", level.title(), s.approx_short_suffix),
            Battery::Unknown => s.level_unknown.into(),
        }
    }
    pub fn describe(self) -> String {
        let s = i18n::t();
        let mut text = match self.battery {
            Battery::Exact(percent) => format!("{percent}%"),
            Battery::Approximate(level) => format!("{}{}", s.approx_prefix, level.label()),
            Battery::Unknown => s.level_unknown.into(),
        };
        match self.charge {
            ChargeState::Charging => text.push_str(s.state_charging_suffix),
            ChargeState::Full => text.push_str(s.state_full_suffix),
            _ => {}
        }
        text
    }
}

/// Static and dynamic identity of a detected device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceInfo {
    pub id: DeviceId,
    pub name: String,
    pub manufacturer: String,
    pub model: String,
    pub category: Category,
    pub connection: Connection,
    /// Tray icon id used by earlier versions; keeps Windows icon placement preferences.
    pub legacy_uid: Option<u16>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_id_validation() {
        assert!(is_valid_device_id("hyperx-cloud-iii-wireless"));
        assert!(is_valid_device_id("bt.00_11"));
        assert!(!is_valid_device_id(""));
        assert!(!is_valid_device_id("Upper"));
        assert!(!is_valid_device_id("has space"));
        assert!(!is_valid_device_id("a=b"));
        assert!(!is_valid_device_id(&"a".repeat(65)));
    }

    #[test]
    fn reading_semantics() {
        let _guard = i18n::TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        i18n::set_language(i18n::Language::PtBr);
        let low = Reading {
            battery: Battery::Exact(10),
            charge: ChargeState::Discharging,
        };
        assert!(low.is_low());
        assert_eq!(low.describe(), "10%");
        assert_eq!(
            low.tray_level(),
            Some(TrayLevel::Exact {
                percent: 10,
                charging: false
            })
        );
        let charging = Reading {
            battery: Battery::Exact(55),
            charge: ChargeState::Charging,
        };
        assert!(!charging.is_low());
        assert_eq!(charging.describe(), "55% — carregando");
        let approx = Reading {
            battery: Battery::Approximate(ApproxLevel::Medium),
            charge: ChargeState::Unknown,
        };
        assert_eq!(
            approx.tray_level(),
            Some(TrayLevel::Approximate {
                level: ApproxLevel::Medium,
                charging: false
            })
        );
        assert_eq!(approx.tray_level().unwrap().text(true), "MD");
        assert_eq!(approx.describe(), "nível aproximado: médio");
        assert!(Reading {
            battery: Battery::Approximate(ApproxLevel::Critical),
            charge: ChargeState::Unknown
        }
        .is_low());
    }
}
