//! HyperX Cloud III Wireless — validated on real hardware (Stage 01 baseline).
//!
//! Interface: VID 0x03F0, PID 0x05B7 | 0x0C9D, UsagePage 0xFF13, Usage 0x0001.
//! Queries (unchanged): `0x66 0x89` battery percent, `0x66 0x8A` charging state.

use super::{
    hid_io::{drain, receive},
    Descriptor,
};
use crate::model::{Battery, Category, ChargeState, Connection, Reading};
use hidapi::HidDevice;

pub const DESCRIPTOR: Descriptor = Descriptor {
    id: "hyperx-cloud-iii-wireless",
    manufacturer: "HyperX",
    model: "Cloud III Wireless",
    name: "HyperX Cloud III Wireless",
    category: Category::Headset,
    connection: Connection::UsbReceiver,
    legacy_uid: Some(1),
    matches: matches_interface,
    read,
};

fn matches_interface(vendor_id: u16, product_id: u16, usage_page: u16, usage: u16) -> bool {
    matches!(
        (vendor_id, product_id, usage_page, usage),
        (0x03f0, 0x05b7 | 0x0c9d, 0xff13, 1)
    )
}

fn hyper_query<T>(d: &HidDevice, cmd: u8, parse: impl Fn(&[u8]) -> Option<T>) -> Option<T> {
    drain(d);
    let mut q = [0; 62];
    q[0] = 0x66;
    q[1] = cmd;
    if d.write(&q).is_err() {
        d.send_feature_report(&q).ok()?;
    }
    receive(d, parse)
}

fn parse_headset(b: &[u8]) -> Option<u8> {
    if b.len() < 5
        || b[0] != 0x66
        || !matches!(b[1], 0x89 | 0x0d)
        || (b[2] == 0 && b[3] == 0)
        || b[4] > 100
    {
        None
    } else {
        Some(b[4])
    }
}

fn parse_charging(b: &[u8]) -> Option<bool> {
    if b.len() >= 3 && b[0] == 0x66 && matches!(b[1], 0x8a | 0x0c) && b[2] <= 2 {
        Some(b[2] == 1)
    } else {
        None
    }
}

fn read(d: &HidDevice) -> Option<Reading> {
    let percent = hyper_query(d, 0x89, parse_headset)?;
    let charge = match hyper_query(d, 0x8a, parse_charging) {
        Some(true) => ChargeState::Charging,
        Some(false) => ChargeState::Discharging,
        // Previously displayed as "not charging"; now reported honestly as unknown.
        None => ChargeState::Unknown,
    };
    Some(Reading {
        battery: Battery::Exact(percent),
        charge,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headset_frames() {
        assert_eq!(parse_headset(&[0x66, 0x89, 0x0e, 0xd7, 48]), Some(48));
        assert_eq!(parse_headset(&[0x66, 0x89, 0, 0, 48]), None);
        assert_eq!(parse_headset(&[0x66, 0x89, 1, 0, 101]), None);
        assert_eq!(parse_headset(&[0x66, 0x89, 1]), None);
    }

    #[test]
    fn charging_frames() {
        assert_eq!(parse_charging(&[0x66, 0x8a, 1]), Some(true));
        assert_eq!(parse_charging(&[0x66, 0x0c, 0]), Some(false));
        assert_eq!(parse_charging(&[0x66, 0x8a, 3]), None);
        assert_eq!(parse_charging(&[0x66, 0x8a]), None);
    }
}
