//! NZXT Lift Elite Wireless — validated on real hardware (Stage 01 baseline).
//!
//! Interface: VID 0x1E71, PID 0x2101 | 0x2129, UsagePage 0xFFCA, Usage 0x0001.
//! Query (unchanged): `4E 02 81 00 B0`; response header `4E 02 97`.

use super::{
    hid_io::{drain, receive},
    Descriptor,
};
use crate::model::{Battery, Category, ChargeState, Connection, Reading};
use hidapi::HidDevice;

pub const DESCRIPTOR: Descriptor = Descriptor {
    id: "nzxt-lift-elite-wireless",
    manufacturer: "NZXT",
    model: "Lift Elite Wireless",
    name: "NZXT Lift Elite Wireless",
    category: Category::Mouse,
    // Both PIDs are read through USB HID; the physical link is not distinguished.
    connection: Connection::UsbHid,
    legacy_uid: Some(2),
    matches: matches_interface,
    read,
};

fn matches_interface(vendor_id: u16, product_id: u16, usage_page: u16, usage: u16) -> bool {
    matches!(
        (vendor_id, product_id, usage_page, usage),
        (0x1e71, 0x2101 | 0x2129, 0xffca, 1)
    )
}

fn parse_mouse(b: &[u8]) -> Option<Reading> {
    if b.len() < 27 || b[..3] != [0x4e, 2, 0x97] {
        return None;
    }
    let p = u16::from_le_bytes([b[17], b[18]]);
    if p > 100 {
        return None;
    }
    Some(Reading {
        battery: Battery::Exact(p as u8),
        charge: if b[22] & 1 != 0 {
            ChargeState::Charging
        } else {
            ChargeState::Discharging
        },
    })
}

fn read(d: &HidDevice) -> Option<Reading> {
    drain(d);
    let mut q = [0; 64];
    q[..5].copy_from_slice(&[0x4e, 2, 0x81, 0, 0xb0]);
    d.write(&q).ok()?;
    receive(d, parse_mouse)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mouse_frames() {
        let mut b = [0; 64];
        b[..3].copy_from_slice(&[0x4e, 2, 0x97]);
        b[17] = 77;
        b[22] = 1;
        assert_eq!(
            parse_mouse(&b),
            Some(Reading {
                battery: Battery::Exact(77),
                charge: ChargeState::Charging
            })
        );
        b[22] = 0;
        assert_eq!(
            parse_mouse(&b).map(|r| r.charge),
            Some(ChargeState::Discharging)
        );
        b[18] = 1;
        assert_eq!(parse_mouse(&b), None);
        assert_eq!(parse_mouse(&b[..26]), None);
    }
}
