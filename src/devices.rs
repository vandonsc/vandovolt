//! Device discovery and battery polling across all implemented providers
//! (USB HID protocols and read-only XInput).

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

fn push_unique_info(found: &mut Vec<DeviceInfo>, device: DeviceInfo) {
    if !found.iter().any(|existing| existing.id == device.id) {
        found.push(device);
    }
}

fn merge_detected(found: &mut Vec<Detected>, incoming: Detected) {
    if let Some(existing) = found.iter_mut().find(|d| d.info.id == incoming.info.id) {
        if let Some(value) = incoming.reading {
            if existing.reading.is_none() || value.is_charging() {
                existing.reading = Some(value);
            }
        }
    } else {
        found.push(incoming);
    }
}

fn detect_hid() -> Option<Vec<DeviceInfo>> {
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
        if let Some(device) = descriptor.info() {
            push_unique_info(&mut found, device);
        }
    }
    Some(found)
}

fn scan_hid() -> Option<Vec<Detected>> {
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
    for detected in protocols::logitech_hidpp::scan_with_api(&api) {
        merge_detected(&mut found, detected);
    }
    Some(found)
}

/// Lists supported devices without opening HID handles or sending any report.
/// Returns `None` only when every provider fails to enumerate.
pub fn detect() -> Option<Vec<DeviceInfo>> {
    let mut found = Vec::new();
    let mut any_ok = false;

    if let Some(hid) = catch_unwind(AssertUnwindSafe(detect_hid)).ok().flatten() {
        any_ok = true;
        for device in hid {
            push_unique_info(&mut found, device);
        }
    }
    if let Some(xinput) = catch_unwind(AssertUnwindSafe(protocols::xinput::detect))
        .ok()
        .flatten()
    {
        any_ok = true;
        for device in xinput {
            push_unique_info(&mut found, device);
        }
    }
    if let Some(bt) = catch_unwind(AssertUnwindSafe(protocols::bt_battery::detect))
        .ok()
        .flatten()
    {
        any_ok = true;
        for device in bt {
            push_unique_info(&mut found, device);
        }
    }

    any_ok.then_some(found)
}

/// Enumerates supported interfaces/providers and queries each one independently.
pub fn scan() -> Option<Vec<Detected>> {
    let mut found = Vec::new();
    let mut any_ok = false;

    if let Some(hid) = catch_unwind(AssertUnwindSafe(scan_hid)).ok().flatten() {
        any_ok = true;
        for device in hid {
            merge_detected(&mut found, device);
        }
    }
    if let Some(xinput) = catch_unwind(AssertUnwindSafe(protocols::xinput::scan))
        .ok()
        .flatten()
    {
        any_ok = true;
        for device in xinput {
            merge_detected(&mut found, device);
        }
    }
    if let Some(bt) = catch_unwind(AssertUnwindSafe(protocols::bt_battery::scan))
        .ok()
        .flatten()
    {
        any_ok = true;
        for device in bt {
            merge_detected(&mut found, device);
        }
    }

    any_ok.then_some(found)
}
