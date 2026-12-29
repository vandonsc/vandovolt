//! Battery protocols. Each module owns one verified device family.
//!
//! Rules for new protocols (see `docs/ARCHITECTURE.md`):
//! - match the exact `(VID, PID, UsagePage, Usage)` before opening or writing;
//! - send only documented or verified telemetry queries;
//! - treat every report as untrusted input and validate lengths and ranges;
//! - report approximate levels as `Battery::Approximate`, never as percentages.

pub mod bt_battery;
pub mod dualsense;
pub mod dualshock4;
mod hid_io;
pub mod hyperx_cloud_iii;
pub mod logitech_hidpp;
pub mod nintendo_switch;
pub mod nzxt_lift_elite;
pub mod xinput;

use crate::model::{Category, Connection, DeviceId, DeviceInfo, Reading};
use hidapi::HidDevice;

pub struct Descriptor {
    pub id: &'static str,
    pub manufacturer: &'static str,
    pub model: &'static str,
    pub name: &'static str,
    pub category: Category,
    pub connection: Connection,
    pub legacy_uid: Option<u16>,
    /// `(vendor_id, product_id, usage_page, usage)` filter.
    pub matches: fn(u16, u16, u16, u16) -> bool,
    pub read: fn(&HidDevice) -> Option<Reading>,
}

impl Descriptor {
    pub fn info(&self) -> Option<DeviceInfo> {
        Some(DeviceInfo {
            id: DeviceId::new(self.id)?,
            name: self.name.to_owned(),
            manufacturer: self.manufacturer.to_owned(),
            model: self.model.to_owned(),
            category: self.category,
            connection: self.connection,
            legacy_uid: self.legacy_uid,
        })
    }
}

pub const ALL: &[&Descriptor] = &[
    &hyperx_cloud_iii::DESCRIPTOR,
    &nzxt_lift_elite::DESCRIPTOR,
    &dualsense::DESCRIPTOR,
    &dualshock4::DESCRIPTOR,
    &nintendo_switch::PRO_CONTROLLER,
    &nintendo_switch::JOYCON_LEFT,
    &nintendo_switch::JOYCON_RIGHT,
];

pub fn find(
    vendor_id: u16,
    product_id: u16,
    usage_page: u16,
    usage: u16,
) -> Option<&'static Descriptor> {
    ALL.iter()
        .copied()
        .find(|descriptor| (descriptor.matches)(vendor_id, product_id, usage_page, usage))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn descriptors_are_consistent() {
        for (index, descriptor) in ALL.iter().enumerate() {
            assert!(descriptor.info().is_some(), "invalid id {}", descriptor.id);
            for other in &ALL[index + 1..] {
                assert_ne!(descriptor.id, other.id);
                if descriptor.legacy_uid.is_some() {
                    assert_ne!(descriptor.legacy_uid, other.legacy_uid);
                }
            }
        }
    }

    #[test]
    fn interface_matching_is_strict() {
        assert_eq!(
            find(0x03f0, 0x05b7, 0xff13, 1).map(|d| d.id),
            Some("hyperx-cloud-iii-wireless")
        );
        assert_eq!(
            find(0x03f0, 0x0c9d, 0xff13, 1).map(|d| d.id),
            Some("hyperx-cloud-iii-wireless")
        );
        assert_eq!(
            find(0x1e71, 0x2101, 0xffca, 1).map(|d| d.id),
            Some("nzxt-lift-elite-wireless")
        );
        assert_eq!(
            find(0x1e71, 0x2129, 0xffca, 1).map(|d| d.id),
            Some("nzxt-lift-elite-wireless")
        );
        assert_eq!(
            find(0x054c, 0x0ce6, 0x0001, 0x0005).map(|d| d.id),
            Some("sony-dualsense")
        );
        assert_eq!(
            find(0x054c, 0x09cc, 0x0001, 0x0005).map(|d| d.id),
            Some("sony-dualshock-4")
        );
        assert_eq!(
            find(0x057e, 0x2009, 0x0001, 0x0005).map(|d| d.id),
            Some("nintendo-switch-pro")
        );
        // Same VID/PID on a different HID collection must never be written to.
        assert!(find(0x03f0, 0x05b7, 0x000c, 1).is_none());
        assert!(find(0x1e71, 0x2101, 0xffca, 2).is_none());
        assert!(find(0x054c, 0x0ce6, 0x000c, 1).is_none());
        assert!(find(0x046d, 0xc547, 0xff00, 1).is_none());
    }

    #[test]
    fn parsers_handle_malformed_and_adversarial_reports_without_panicking() {
        let samples: &[&[u8]] = &[
            &[],
            &[0x00],
            &[0xff],
            &[0x01; 64],
            &[0x31; 78],
            &[0x11; 78],
            &[0x30; 64],
            &[0xff; 256],
        ];
        for sample in samples {
            let _ = dualsense::parse_report(sample);
            let _ = dualshock4::parse_report(sample);
            let _ = nintendo_switch::parse_report(sample);
            let _ = logitech_hidpp::parse_unified_battery(sample);
            let _ = logitech_hidpp::parse_battery_status(sample);
        }
    }
}
