//! XInput wireless controller battery provider (read-only).
//!
//! Uses `XInputGetBatteryInformation` loaded dynamically from Windows `System32`
//! (`xinput1_4.dll`, falling back to `xinput1_3.dll`) via `LOAD_LIBRARY_SEARCH_SYSTEM32`.
//!
//! Covers wireless controllers operating in XInput mode on Windows:
//! Xbox Wireless Controllers, 8BitDo, GameSir, Flydigi, EasySMX, Logitech F710, etc.
//!
//! Read-only: never calls `XInputSetState` or alters buttons, rumble, or game input.
//! XInput only provides four discrete battery levels, reported honestly as `Battery::Approximate`.

use crate::{
    devices::Detected,
    i18n,
    model::{
        ApproxLevel, Battery, Category, ChargeState, Connection, DeviceId, DeviceInfo, Reading,
    },
};
use std::{ffi::c_void, ptr::null_mut, sync::OnceLock};
use windows_sys::Win32::{
    Foundation::{FreeLibrary, ERROR_SUCCESS},
    System::LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32},
};

const XUSER_MAX_COUNT: u32 = 4;
const BATTERY_DEVTYPE_GAMEPAD: u8 = 0x00;

const BATTERY_TYPE_DISCONNECTED: u8 = 0x00;
const BATTERY_TYPE_WIRED: u8 = 0x01;
const BATTERY_TYPE_ALKALINE: u8 = 0x02;
const BATTERY_TYPE_NIMH: u8 = 0x03;
const BATTERY_TYPE_UNKNOWN: u8 = 0xFF;

const BATTERY_LEVEL_EMPTY: u8 = 0x00;
const BATTERY_LEVEL_LOW: u8 = 0x01;
const BATTERY_LEVEL_MEDIUM: u8 = 0x02;
const BATTERY_LEVEL_FULL: u8 = 0x03;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct XInputBatteryInformation {
    battery_type: u8,
    battery_level: u8,
}

type GetBatteryInfoFn = unsafe extern "system" fn(u32, u8, *mut XInputBatteryInformation) -> u32;

static XINPUT_FN: OnceLock<Option<GetBatteryInfoFn>> = OnceLock::new();

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(Some(0)).collect()
}

fn load_xinput() -> Option<GetBatteryInfoFn> {
    *XINPUT_FN.get_or_init(|| {
        for dll in ["xinput1_4.dll", "xinput1_3.dll"] {
            let name = wide(dll);
            // SAFETY: `name` is NUL-terminated UTF-16; LOAD_LIBRARY_SEARCH_SYSTEM32
            // prevents DLL search-order hijacking from the working or app directory.
            // The system DLL stays loaded for the lifetime of the process.
            let module =
                unsafe { LoadLibraryExW(name.as_ptr(), null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32) };
            if module.is_null() {
                continue;
            }
            // SAFETY: `module` is a valid HMODULE and symbol name is NUL-terminated ASCII.
            let proc = unsafe {
                GetProcAddress(module, c"XInputGetBatteryInformation".as_ptr() as *const u8)
            };
            if let Some(symbol) = proc {
                // SAFETY: `XInputGetBatteryInformation` has the documented Win32 stdcall signature
                // `DWORD WINAPI XInputGetBatteryInformation(DWORD, BYTE, XINPUT_BATTERY_INFORMATION*)`.
                let func: GetBatteryInfoFn =
                    unsafe { std::mem::transmute(symbol as *const c_void) };
                return Some(func);
            }
            // SAFETY: `module` was loaded above and is not retained on symbol-lookup failure.
            unsafe {
                FreeLibrary(module);
            }
        }
        None
    })
}

fn slot_info(slot: u32) -> Option<DeviceInfo> {
    let number = slot + 1;
    let s = i18n::t();
    Some(DeviceInfo {
        id: DeviceId::new(&format!("xinput-gamepad-{number}"))?,
        name: format!("{} {number}", s.xinput_name_prefix),
        manufacturer: "XInput".into(),
        model: format!("{} {number})", s.xinput_model_prefix),
        category: Category::Gamepad,
        connection: Connection::XInput,
        legacy_uid: None,
    })
}

fn parse_battery_info(info: XInputBatteryInformation) -> Option<Reading> {
    match info.battery_type {
        BATTERY_TYPE_DISCONNECTED | BATTERY_TYPE_WIRED => return None,
        BATTERY_TYPE_ALKALINE | BATTERY_TYPE_NIMH | BATTERY_TYPE_UNKNOWN => {}
        _ => return None,
    }
    let battery = match info.battery_level {
        BATTERY_LEVEL_EMPTY => Battery::Approximate(ApproxLevel::Critical),
        BATTERY_LEVEL_LOW => Battery::Approximate(ApproxLevel::Low),
        BATTERY_LEVEL_MEDIUM => Battery::Approximate(ApproxLevel::Medium),
        BATTERY_LEVEL_FULL => Battery::Approximate(ApproxLevel::Full),
        _ => Battery::Unknown,
    };
    Some(Reading {
        battery,
        charge: ChargeState::Unknown,
    })
}

fn query_slot(func: GetBatteryInfoFn, slot: u32) -> Option<Reading> {
    let mut info = XInputBatteryInformation::default();
    // SAFETY: `func` was resolved from System32 XInput DLL and `info` is a valid writable struct.
    let status = unsafe { func(slot, BATTERY_DEVTYPE_GAMEPAD, &mut info) };
    if status != ERROR_SUCCESS {
        return None;
    }
    parse_battery_info(info)
}

/// Lists wireless XInput controllers currently reporting battery status.
pub fn detect() -> Option<Vec<DeviceInfo>> {
    let func = load_xinput()?;
    let mut found = Vec::new();
    for slot in 0..XUSER_MAX_COUNT {
        if query_slot(func, slot).is_some() {
            if let Some(info) = slot_info(slot) {
                found.push(info);
            }
        }
    }
    Some(found)
}

/// Reads battery levels for all connected wireless XInput controllers.
pub fn scan() -> Option<Vec<Detected>> {
    let func = load_xinput()?;
    let mut found = Vec::new();
    for slot in 0..XUSER_MAX_COUNT {
        if let Some(reading) = query_slot(func, slot) {
            if let Some(info) = slot_info(slot) {
                found.push(Detected {
                    info,
                    reading: Some(reading),
                });
            }
        }
    }
    Some(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_xinput_battery_levels_honestly() {
        assert_eq!(
            parse_battery_info(XInputBatteryInformation {
                battery_type: BATTERY_TYPE_DISCONNECTED,
                battery_level: BATTERY_LEVEL_FULL,
            }),
            None
        );
        assert_eq!(
            parse_battery_info(XInputBatteryInformation {
                battery_type: BATTERY_TYPE_WIRED,
                battery_level: BATTERY_LEVEL_FULL,
            }),
            None
        );
        assert_eq!(
            parse_battery_info(XInputBatteryInformation {
                battery_type: BATTERY_TYPE_ALKALINE,
                battery_level: BATTERY_LEVEL_EMPTY,
            }),
            Some(Reading {
                battery: Battery::Approximate(ApproxLevel::Critical),
                charge: ChargeState::Unknown,
            })
        );
        assert_eq!(
            parse_battery_info(XInputBatteryInformation {
                battery_type: BATTERY_TYPE_NIMH,
                battery_level: BATTERY_LEVEL_LOW,
            }),
            Some(Reading {
                battery: Battery::Approximate(ApproxLevel::Low),
                charge: ChargeState::Unknown,
            })
        );
        assert_eq!(
            parse_battery_info(XInputBatteryInformation {
                battery_type: BATTERY_TYPE_NIMH,
                battery_level: BATTERY_LEVEL_MEDIUM,
            }),
            Some(Reading {
                battery: Battery::Approximate(ApproxLevel::Medium),
                charge: ChargeState::Unknown,
            })
        );
        assert_eq!(
            parse_battery_info(XInputBatteryInformation {
                battery_type: BATTERY_TYPE_UNKNOWN,
                battery_level: BATTERY_LEVEL_FULL,
            }),
            Some(Reading {
                battery: Battery::Approximate(ApproxLevel::Full),
                charge: ChargeState::Unknown,
            })
        );
        assert_eq!(
            parse_battery_info(XInputBatteryInformation {
                battery_type: BATTERY_TYPE_NIMH,
                battery_level: 0x99,
            }),
            Some(Reading {
                battery: Battery::Unknown,
                charge: ChargeState::Unknown,
            })
        );
    }

    #[test]
    fn slot_info_builds_valid_ids() {
        for slot in 0..XUSER_MAX_COUNT {
            let info = slot_info(slot).expect("valid slot info");
            assert_eq!(info.id.as_str(), format!("xinput-gamepad-{}", slot + 1));
            assert_eq!(info.category, Category::Gamepad);
            assert_eq!(info.connection, Connection::XInput);
        }
    }
}
