//! Logitech HID++ 2.0 battery protocol (documented features `0x1004` & `0x1000`).
//!
//! References:
//! - Logitech HID++ 2.0 Specification (public protocol docs)
//! - Linux kernel `drivers/hid/hid-logitech-hidpp.c`
//!
//! Interface filter: VID `0x046D`, UsagePage `0xFF00`, Usage `0x0002` (long HID++ 20-byte report).
//! Sends only documented read-only queries (`IRoot::GetFeature`, `0x1004::GetStatus`,
//! `0x1000::GetBatteryLevelStatus`) and validates every response header, device index,
//! software ID, and value range.

use crate::{
    devices::Detected,
    model::{
        ApproxLevel, Battery, Category, ChargeState, Connection, DeviceId, DeviceInfo, Reading,
    },
};
use hidapi::{HidApi, HidDevice};
use std::{
    panic::{catch_unwind, AssertUnwindSafe},
    time::{Duration, Instant},
};

const LOGITECH_VID: u16 = 0x046d;
const HIDPP_USAGE_PAGE: u16 = 0xff00;
const HIDPP_LONG_USAGE: u16 = 0x0002;

const REPORT_ID_SHORT: u8 = 0x10;
const REPORT_ID_LONG: u8 = 0x11;
const SW_ID: u8 = 0x0a;
const ERROR_FEATURE_IDX: u8 = 0xff;
const FEATURE_UNIFIED_BATTERY: u16 = 0x1004;
const FEATURE_BATTERY_STATUS: u16 = 0x1000;

fn matches_hidpp_interface(vendor_id: u16, usage_page: u16, usage: u16) -> bool {
    vendor_id == LOGITECH_VID && usage_page == HIDPP_USAGE_PAGE && usage == HIDPP_LONG_USAGE
}

fn is_receiver_pid(pid: u16) -> bool {
    matches!(
        pid,
        // Unifying, Nano, Lightspeed, and Logi Bolt receivers
        0xc52b
            | 0xc52f
            | 0xc532
            | 0xc534
            | 0xc539
            | 0xc53a
            | 0xc53d
            | 0xc53f
            | 0xc541
            | 0xc545
            | 0xc547
            | 0xc548
    )
}

fn hidpp_query(
    device: &HidDevice,
    dev_idx: u8,
    feat_idx: u8,
    func_id: u8,
    params: &[u8],
) -> Option<[u8; 20]> {
    let mut req = [0u8; 20];
    req[0] = REPORT_ID_LONG;
    req[1] = dev_idx;
    req[2] = feat_idx;
    req[3] = (func_id << 4) | SW_ID;
    let copy_len = params.len().min(16);
    req[4..4 + copy_len].copy_from_slice(&params[..copy_len]);

    device.write(&req).ok()?;

    let end = Instant::now() + Duration::from_millis(160);
    let mut buf = [0u8; 64];
    while Instant::now() < end {
        let n = device.read_timeout(&mut buf, 40).ok()?;
        if n < 7 {
            continue;
        }
        if !matches!(buf[0], REPORT_ID_SHORT | REPORT_ID_LONG) || buf[1] != dev_idx {
            continue;
        }
        // HID++ 2.0 error report (0xFF) or HID++ 1.0 error (0x8F) for this device: stop immediately.
        if buf[2] == ERROR_FEATURE_IDX || buf[2] == 0x8f {
            return None;
        }
        if buf[2] == feat_idx && (buf[3] & 0x0f) == SW_ID {
            let mut out = [0u8; 20];
            let take = n.min(20);
            out[..take].copy_from_slice(&buf[..take]);
            return Some(out);
        }
    }
    None
}

fn find_feature_index(device: &HidDevice, dev_idx: u8, feature_id: u16) -> Option<u8> {
    let [hi, lo] = feature_id.to_be_bytes();
    let resp = hidpp_query(device, dev_idx, 0x00, 0x00, &[hi, lo])?;
    let idx = resp[4];
    (idx != 0).then_some(idx)
}

fn map_charge_status(status: u8) -> ChargeState {
    match status {
        0 => ChargeState::Discharging,
        1 | 2 | 4 => ChargeState::Charging,
        3 => ChargeState::Full,
        _ => ChargeState::Unknown,
    }
}

/// Parses response of HID++ 2.0 feature `0x1004` (`UNIFIED_BATTERY`, function 1 `GetStatus`).
pub fn parse_unified_battery(resp: &[u8]) -> Option<Reading> {
    if resp.len() < 7 {
        return None;
    }
    let soc = resp[4];
    let level_mask = resp[5];
    let charge = map_charge_status(resp[6]);
    let battery = if (1..=100).contains(&soc) {
        Battery::Exact(soc)
    } else if level_mask & 0x08 != 0 {
        Battery::Approximate(ApproxLevel::Full)
    } else if level_mask & 0x04 != 0 {
        Battery::Approximate(ApproxLevel::High)
    } else if level_mask & 0x02 != 0 {
        Battery::Approximate(ApproxLevel::Low)
    } else if level_mask & 0x01 != 0 {
        Battery::Approximate(ApproxLevel::Critical)
    } else if soc == 0 && charge == ChargeState::Discharging {
        Battery::Unknown
    } else {
        return None;
    };
    Some(Reading { battery, charge })
}

/// Parses response of HID++ 2.0 feature `0x1000` (`BATTERY_STATUS`, function 0).
pub fn parse_battery_status(resp: &[u8]) -> Option<Reading> {
    if resp.len() < 7 {
        return None;
    }
    let level = resp[4];
    if level > 100 {
        return None;
    }
    let charge = map_charge_status(resp[6]);
    Some(Reading {
        battery: Battery::Exact(level),
        charge,
    })
}

fn query_device_index(device: &HidDevice, dev_idx: u8) -> Option<Reading> {
    if let Some(idx) = find_feature_index(device, dev_idx, FEATURE_UNIFIED_BATTERY) {
        if let Some(resp) = hidpp_query(device, dev_idx, idx, 0x01, &[]) {
            if let Some(reading) = parse_unified_battery(&resp) {
                return Some(reading);
            }
        }
    }
    if let Some(idx) = find_feature_index(device, dev_idx, FEATURE_BATTERY_STATUS) {
        if let Some(resp) = hidpp_query(device, dev_idx, idx, 0x00, &[]) {
            if let Some(reading) = parse_battery_status(&resp) {
                return Some(reading);
            }
        }
    }
    None
}

fn infer_category(name: &str) -> Category {
    let lower = name.to_ascii_lowercase();
    if lower.contains("mouse")
        || lower.contains("superlight")
        || lower.contains("g502")
        || lower.contains("g305")
        || lower.contains("g pro")
        || lower.contains("mx master")
        || lower.contains("mx anywhere")
        || lower.contains("lift")
    {
        Category::Mouse
    } else if lower.contains("keyboard")
        || lower.contains("mx keys")
        || lower.contains("g915")
        || lower.contains("pop keys")
    {
        Category::Keyboard
    } else if lower.contains("headset") || lower.contains("g733") || lower.contains("pro x") {
        Category::Headset
    } else {
        Category::Other
    }
}

fn build_info(
    pid: u16,
    dev_idx: u8,
    product_name: Option<&str>,
    receiver: bool,
) -> Option<DeviceInfo> {
    let id = DeviceId::new(&format!("logitech-{pid:04x}-{dev_idx:02x}"))?;
    let base_name = product_name
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Logitech HID++");
    let name = if receiver {
        format!("{base_name} #{dev_idx}")
    } else {
        base_name.to_owned()
    };
    Some(DeviceInfo {
        id,
        category: infer_category(&name),
        model: name.clone(),
        name,
        manufacturer: "Logitech".into(),
        connection: if receiver {
            Connection::UsbReceiver
        } else {
            Connection::UsbHid
        },
        legacy_uid: None,
    })
}

/// Scans Logitech HID++ 2.0 interfaces (`VID 0x046D`, `UsagePage 0xFF00`, `Usage 0x0002`).
pub fn scan_with_api(api: &HidApi) -> Vec<Detected> {
    let mut found: Vec<Detected> = Vec::new();
    for info in api.device_list() {
        if !matches_hidpp_interface(info.vendor_id(), info.usage_page(), info.usage()) {
            continue;
        }
        let pid = info.product_id();
        let receiver = is_receiver_pid(pid);
        let Ok(handle) = info.open_device(api) else {
            continue;
        };
        let indices: &[u8] = if receiver {
            &[1, 2, 3, 4, 5, 6]
        } else {
            &[0xff]
        };
        let product_name = info.product_string();

        for &dev_idx in indices {
            let reading = catch_unwind(AssertUnwindSafe(|| query_device_index(&handle, dev_idx)))
                .ok()
                .flatten();
            let Some(reading) = reading else {
                continue;
            };
            let Some(device_info) = build_info(pid, dev_idx, product_name, receiver) else {
                continue;
            };
            if !found.iter().any(|d| d.info.id == device_info.id) {
                found.push(Detected {
                    info: device_info,
                    reading: Some(reading),
                });
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_unified_battery_exact_and_approximate() {
        // Exact 78%, discharging
        assert_eq!(
            parse_unified_battery(&[0x11, 0x01, 0x05, 0x1a, 78, 0x04, 0x00]),
            Some(Reading {
                battery: Battery::Exact(78),
                charge: ChargeState::Discharging,
            })
        );
        // Coarse only (soc=0, mask=0x02 Low), recharging
        assert_eq!(
            parse_unified_battery(&[0x11, 0x01, 0x05, 0x1a, 0, 0x02, 0x01]),
            Some(Reading {
                battery: Battery::Approximate(ApproxLevel::Low),
                charge: ChargeState::Charging,
            })
        );
        // Full (soc=100, status=3)
        assert_eq!(
            parse_unified_battery(&[0x11, 0xff, 0x05, 0x1a, 100, 0x08, 0x03]),
            Some(Reading {
                battery: Battery::Exact(100),
                charge: ChargeState::Full,
            })
        );
        // Too short
        assert_eq!(parse_unified_battery(&[0x11, 0x01, 0x05]), None);
    }

    #[test]
    fn parses_classic_battery_status() {
        assert_eq!(
            parse_battery_status(&[0x11, 0x01, 0x04, 0x0a, 65, 50, 0x00]),
            Some(Reading {
                battery: Battery::Exact(65),
                charge: ChargeState::Discharging,
            })
        );
        assert_eq!(
            parse_battery_status(&[0x11, 0x01, 0x04, 0x0a, 101, 50, 0x00]),
            None
        );
    }

    #[test]
    fn strict_hidpp_interface_filter() {
        assert!(matches_hidpp_interface(0x046d, 0xff00, 0x0002));
        assert!(!matches_hidpp_interface(0x046d, 0x0001, 0x0002));
        assert!(!matches_hidpp_interface(0x1532, 0xff00, 0x0002));
    }
}
