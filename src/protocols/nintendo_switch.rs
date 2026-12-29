//! Nintendo Switch Pro Controller & Joy-Con passive HID battery parser (read-only).
//!
//! Reference: Linux kernel `drivers/hid/hid-nintendo.c`.
//! Interface: VID 0x057E, PID 0x2009 (Pro Controller) | 0x2006 (Joy-Con L) | 0x2007 (Joy-Con R),
//! UsagePage 0x0001 (Generic Desktop), Usage 0x0005 (Gamepad).
//!
//! Strictly passive: reads standard input reports (`0x21`, `0x30`..=`0x33`) without
//! sending subcommands, preserving rumble, LEDs, and active games.

use super::{hid_io::receive_passive, Descriptor};
use crate::model::{ApproxLevel, Battery, Category, ChargeState, Connection, Reading};
use hidapi::HidDevice;

pub const PRO_CONTROLLER: Descriptor = Descriptor {
    id: "nintendo-switch-pro",
    manufacturer: "Nintendo",
    model: "Switch Pro Controller",
    name: "Nintendo Switch Pro Controller",
    category: Category::Gamepad,
    connection: Connection::UsbHid,
    legacy_uid: None,
    matches: matches_pro,
    read,
};

pub const JOYCON_LEFT: Descriptor = Descriptor {
    id: "nintendo-joycon-left",
    manufacturer: "Nintendo",
    model: "Joy-Con (L)",
    name: "Nintendo Joy-Con (L)",
    category: Category::Gamepad,
    connection: Connection::Bluetooth,
    legacy_uid: None,
    matches: matches_joycon_left,
    read,
};

pub const JOYCON_RIGHT: Descriptor = Descriptor {
    id: "nintendo-joycon-right",
    manufacturer: "Nintendo",
    model: "Joy-Con (R)",
    name: "Nintendo Joy-Con (R)",
    category: Category::Gamepad,
    connection: Connection::Bluetooth,
    legacy_uid: None,
    matches: matches_joycon_right,
    read,
};

fn matches_pro(vendor_id: u16, product_id: u16, usage_page: u16, usage: u16) -> bool {
    matches!(
        (vendor_id, product_id, usage_page, usage),
        (0x057e, 0x2009, 0x0001, 0x0005)
    )
}

fn matches_joycon_left(vendor_id: u16, product_id: u16, usage_page: u16, usage: u16) -> bool {
    matches!(
        (vendor_id, product_id, usage_page, usage),
        (0x057e, 0x2006, 0x0001, 0x0005)
    )
}

fn matches_joycon_right(vendor_id: u16, product_id: u16, usage_page: u16, usage: u16) -> bool {
    matches!(
        (vendor_id, product_id, usage_page, usage),
        (0x057e, 0x2007, 0x0001, 0x0005)
    )
}

pub fn parse_report(report: &[u8]) -> Option<Reading> {
    if report.len() < 3 {
        return None;
    }
    if !matches!(report[0], 0x21 | 0x30 | 0x31 | 0x32 | 0x33) {
        return None;
    }
    let status = report[2];
    let charging = (status & 0x10) != 0;
    let level_bits = (status >> 5) & 0x07;
    let battery = match level_bits {
        0 | 1 => Battery::Approximate(ApproxLevel::Critical),
        2 => Battery::Approximate(ApproxLevel::Low),
        3 => Battery::Approximate(ApproxLevel::Medium),
        4 => Battery::Approximate(ApproxLevel::Full),
        _ => Battery::Unknown,
    };
    let charge = if charging {
        ChargeState::Charging
    } else if level_bits == 4 {
        ChargeState::Full
    } else {
        ChargeState::Discharging
    };
    Some(Reading { battery, charge })
}

fn read(device: &HidDevice) -> Option<Reading> {
    receive_passive(device, parse_report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_standard_switch_reports() {
        // 0x30 full report, byte[2] = 0x80 (level 4 = full, charging = 0)
        assert_eq!(
            parse_report(&[0x30, 0x01, 0x80]),
            Some(Reading {
                battery: Battery::Approximate(ApproxLevel::Full),
                charge: ChargeState::Full,
            })
        );
        // byte[2] = 0x50 (level 2 = low, charging = 1)
        assert_eq!(
            parse_report(&[0x30, 0x01, 0x50]),
            Some(Reading {
                battery: Battery::Approximate(ApproxLevel::Low),
                charge: ChargeState::Charging,
            })
        );
        // byte[2] = 0x20 (level 1 = critical, discharging)
        assert_eq!(
            parse_report(&[0x21, 0x05, 0x20]),
            Some(Reading {
                battery: Battery::Approximate(ApproxLevel::Critical),
                charge: ChargeState::Discharging,
            })
        );
        // Simple HID report 0x3F does not carry battery byte[2] in this layout.
        assert_eq!(parse_report(&[0x3f, 0x00, 0x80]), None);
        assert_eq!(parse_report(&[0x30, 0x01]), None);
    }
}
