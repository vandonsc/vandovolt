//! Battery protocols. Each module owns one verified device family.
//!
//! Rules for new protocols (see `docs/ARCHITECTURE.md`):
//! - match the exact `(VID, PID, UsagePage, Usage)` before opening or writing;
//! - send only documented or verified telemetry queries;
//! - treat every report as untrusted input and validate lengths and ranges;
//! - report approximate levels as `Battery::Approximate`, never as percentages.

mod hid_io;
pub mod hyperx_cloud_iii;
pub mod nzxt_lift_elite;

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

pub const ALL: &[&Descriptor] = &[&hyperx_cloud_iii::DESCRIPTOR, &nzxt_lift_elite::DESCRIPTOR];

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
        // Same VID/PID on a different HID collection must never be written to.
        assert!(find(0x03f0, 0x05b7, 0x000c, 1).is_none());
        assert!(find(0x1e71, 0x2101, 0xffca, 2).is_none());
        assert!(find(0x046d, 0xc547, 0xff00, 1).is_none());
    }
}
