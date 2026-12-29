//! Device discovery and battery polling. Protocol specifics live in `crate::protocols`.

use crate::{
    model::{DeviceInfo, Reading},
    protocols,
};
use hidapi::HidApi;
use std::panic::{catch_unwind, AssertUnwindSafe};

/// One supported device found during a scan, with the best reading among its interfaces.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Detected {
    pub info: DeviceInfo,
    pub reading: Option<Reading>,
}

/// Lists supported devices without opening them or sending any report.
/// Returns `None` when HID enumeration itself fails (state must then be kept).
pub fn detect() -> Option<Vec<DeviceInfo>> {
    let api = HidApi::new().ok()?;
    let mut found: Vec<DeviceInfo> = Vec::new();
    for info in api.device_list() {
        let Some(descriptor) = protocols::find(
            info.vendor_id(),
            info.product_id(),
            info.usage_page(),
            info.usage(),
        ) else {
            continue;
        };
        if found
            .iter()
            .any(|device| device.id.as_str() == descriptor.id)
        {
            continue;
        }
        if let Some(device) = descriptor.info() {
            found.push(device);
        }
    }
    Some(found)
}

/// Enumerates supported interfaces and queries each one.
///
/// Interfaces sharing a stable device id are deduplicated: the first valid
/// reading wins and is only replaced by a reading that reports charging
/// (same rule as the original two-slot implementation).
pub fn scan() -> Option<Vec<Detected>> {
    let api = HidApi::new().ok()?;
    let mut found: Vec<Detected> = Vec::new();
    for info in api.device_list() {
        let Some(descriptor) = protocols::find(
            info.vendor_id(),
            info.product_id(),
            info.usage_page(),
            info.usage(),
        ) else {
            continue;
        };
        let index = match found
            .iter()
            .position(|device| device.info.id.as_str() == descriptor.id)
        {
            Some(index) => index,
            None => {
                let Some(device) = descriptor.info() else {
                    continue;
                };
                found.push(Detected {
                    info: device,
                    reading: None,
                });
                found.len() - 1
            }
        };
        let Ok(handle) = info.open_device(&api) else {
            continue;
        };
        // A misbehaving protocol must never take down the tray or other devices.
        let value = catch_unwind(AssertUnwindSafe(|| (descriptor.read)(&handle)))
            .ok()
            .flatten();
        if let Some(value) = value {
            let slot = &mut found[index].reading;
            if slot.is_none() || value.is_charging() {
                *slot = Some(value);
            }
        }
    }
    Some(found)
}
