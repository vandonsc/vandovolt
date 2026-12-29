//! Sony DualSense & DualSense Edge passive HID battery parser (read-only).
//!
//! Reference: Linux kernel `drivers/hid/hid-playstation.c`.
//! Interface: VID 0x054C, PID 0x0CE6 (DualSense) | 0x0DF2 (DualSense Edge),
//! UsagePage 0x0001 (Generic Desktop), Usage 0x0005 (Gamepad).
//!
//! Strictly passive: never writes output or feature reports, so LEDs, adaptive
//! triggers, haptics, and games are completely unaffected.
//! Hardware reports battery in 11 coarse steps (0..=10), mapped honestly to
//! `Battery::Approximate`.

use super::{hid_io::receive_passive, Descriptor};
use crate::model::{ApproxLevel, Battery, Category, ChargeState, Connection, Reading};
use hidapi::HidDevice;

pub const DESCRIPTOR: Descriptor = Descriptor {
    id: "sony-dualsense",
    manufacturer: "Sony",
    model: "DualSense",
    name: "Sony DualSense",
    category: Category::Gamepad,
    connection: Connection::UsbHid,
    legacy_uid: None,
    matches: matches_interface,
    read,
};

fn matches_interface(vendor_id: u16, product_id: u16, usage_page: u16, usage: u16) -> bool {
    matches!(
        (vendor_id, product_id, usage_page, usage),
        (0x054c, 0x0ce6 | 0x0df2, 0x0001, 0x0005)
    )
}

fn step_to_approx(step: u8) -> ApproxLevel {
    match step {
        0..=1 => ApproxLevel::Critical,
        2..=3 => ApproxLevel::Low,
        4..=6 => ApproxLevel::Medium,
        7..=9 => ApproxLevel::High,
        _ => ApproxLevel::Full,
    }
}

pub fn parse_report(report: &[u8]) -> Option<Reading> {
    let status0 = match report.first().copied()? {
        // USB standard input report (64 bytes): status[0] at offset 53.
        0x01 if report.len() >= 54 => report[53],
        // Bluetooth extended input report (78 bytes): status[0] at offset 54.
        0x31 if report.len() >= 55 => report[54],
        _ => return None,
    };

    let raw_level = status0 & 0x0f;
    let raw_state = (status0 >> 4) & 0x0f;
    let charge = match raw_state {
        0x0 => ChargeState::Discharging,
        0x1 => ChargeState::Charging,
        0x2 => ChargeState::Full,
        _ => ChargeState::Unknown,
    };

    let battery = if charge == ChargeState::Full {
        Battery::Approximate(ApproxLevel::Full)
    } else if raw_level <= 10 && matches!(raw_state, 0x0..=0x2) {
        Battery::Approximate(step_to_approx(raw_level))
    } else {
        Battery::Unknown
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
    fn parses_usb_and_bluetooth_reports() {
        let mut usb = [0u8; 64];
        usb[0] = 0x01;
        usb[53] = 0x15; // charging (0x1), step 5 (medium)
        assert_eq!(
            parse_report(&usb),
            Some(Reading {
                battery: Battery::Approximate(ApproxLevel::Medium),
                charge: ChargeState::Charging,
            })
        );

        let mut bt = [0u8; 78];
        bt[0] = 0x31;
        bt[54] = 0x01; // discharging (0x0), step 1 (critical)
        assert_eq!(
            parse_report(&bt),
            Some(Reading {
                battery: Battery::Approximate(ApproxLevel::Critical),
                charge: ChargeState::Discharging,
            })
        );

        bt[54] = 0x20; // full (0x2)
        assert_eq!(
            parse_report(&bt),
            Some(Reading {
                battery: Battery::Approximate(ApproxLevel::Full),
                charge: ChargeState::Full,
            })
        );

        // Short Bluetooth basic report (10 bytes) has no battery field.
        assert_eq!(parse_report(&[0x01; 10]), None);
        // Abnormal/error battery state (0x0B) reports unknown without panic.
        bt[54] = 0xb0;
        assert_eq!(
            parse_report(&bt),
            Some(Reading {
                battery: Battery::Unknown,
                charge: ChargeState::Unknown,
            })
        );
    }
}
