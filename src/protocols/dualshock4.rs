//! Sony DualShock 4 passive HID battery parser (read-only).
//!
//! Reference: Linux kernel `drivers/hid/hid-playstation.c` & `hid-sony.c`.
//! Interface: VID 0x054C, PID 0x05C4 (v1) | 0x09CC (v2) | 0x0BA0 (USB Wireless Adaptor),
//! UsagePage 0x0001 (Generic Desktop), Usage 0x0005 (Gamepad).
//!
//! Strictly passive: never writes output or feature reports.
//! Hardware exposes discrete 0..=10 steps, mapped honestly to `Battery::Approximate`.

use super::{hid_io::receive_passive, Descriptor};
use crate::model::{ApproxLevel, Battery, Category, ChargeState, Connection, Reading};
use hidapi::HidDevice;

pub const DESCRIPTOR: Descriptor = Descriptor {
    id: "sony-dualshock-4",
    manufacturer: "Sony",
    model: "DualShock 4",
    name: "Sony DualShock 4",
    category: Category::Gamepad,
    connection: Connection::UsbHid,
    legacy_uid: None,
    matches: matches_interface,
    read,
};

fn matches_interface(vendor_id: u16, product_id: u16, usage_page: u16, usage: u16) -> bool {
    matches!(
        (vendor_id, product_id, usage_page, usage),
        (0x054c, 0x05c4 | 0x09cc | 0x0ba0, 0x0001, 0x0005)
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
    let status = match report.first().copied()? {
        // USB input report (64 bytes): battery/cable status byte at offset 30.
        0x01 if report.len() >= 31 => report[30],
        // Bluetooth extended input report (78 bytes): status byte at offset 32.
        0x11 if report.len() >= 33 => report[32],
        _ => return None,
    };

    let cable = (status & 0x10) != 0;
    let raw = status & 0x0f;

    let (battery, charge) = if cable {
        if raw > 11 {
            (Battery::Unknown, ChargeState::Unknown)
        } else if raw >= 10 {
            (Battery::Approximate(ApproxLevel::Full), ChargeState::Full)
        } else {
            (
                Battery::Approximate(step_to_approx(raw)),
                ChargeState::Charging,
            )
        }
    } else if raw <= 10 {
        (
            Battery::Approximate(step_to_approx(raw)),
            ChargeState::Discharging,
        )
    } else {
        (Battery::Unknown, ChargeState::Discharging)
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
        usb[30] = 0x18; // cable=1, step=8 (high, charging)
        assert_eq!(
            parse_report(&usb),
            Some(Reading {
                battery: Battery::Approximate(ApproxLevel::High),
                charge: ChargeState::Charging,
            })
        );

        usb[30] = 0x1b; // cable=1, step=11 (full)
        assert_eq!(
            parse_report(&usb),
            Some(Reading {
                battery: Battery::Approximate(ApproxLevel::Full),
                charge: ChargeState::Full,
            })
        );

        let mut bt = [0u8; 78];
        bt[0] = 0x11;
        bt[32] = 0x02; // cable=0, step=2 (low, discharging)
        assert_eq!(
            parse_report(&bt),
            Some(Reading {
                battery: Battery::Approximate(ApproxLevel::Low),
                charge: ChargeState::Discharging,
            })
        );

        // Short BT report without battery status is ignored safely.
        assert_eq!(parse_report(&[0x01; 10]), None);
    }
}
