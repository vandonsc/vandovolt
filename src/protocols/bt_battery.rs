//! Windows Bluetooth Battery Service (BAS / HFP) passive reader via `cfgmgr32.dll`.
//!
//! Reads the standard Windows PnP property `DEVPKEY_Bluetooth_Battery`
//! (`{104EA319-6EE2-4701-BD47-8DDBF425BBE5}`, pid 2, `DEVPROP_TYPE_BYTE`) from
//! currently present (`CM_GETIDLIST_FILTER_PRESENT`) Bluetooth device nodes.
//!
//! Strictly read-only: never opens exclusive GATT connections, never pairs/writes,
//! and only surfaces devices that actually report a valid `0..=100` battery byte.

use crate::{
    devices::Detected,
    i18n,
    model::{Battery, Category, ChargeState, Connection, DeviceId, DeviceInfo, Reading},
};
use std::{ffi::c_void, ptr::null_mut, sync::OnceLock};
use windows_sys::Win32::{
    Foundation::FreeLibrary,
    System::LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32},
};

const CR_SUCCESS: u32 = 0;
const CM_GETIDLIST_FILTER_PRESENT: u32 = 0x0000_0100;
const CM_LOCATE_DEVNODE_NORMAL: u32 = 0x0000_0000;
const DEVPROP_TYPE_BYTE: u32 = 0x0000_0003;
const DEVPROP_TYPE_STRING: u32 = 0x0000_0012;
const MAX_ID_LIST_CHARS: usize = 512 * 1024;
const MAX_STRING_BYTES: usize = 1024;

#[repr(C)]
#[derive(Clone, Copy)]
struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
struct DevPropKey {
    fmtid: Guid,
    pid: u32,
}

/// Windows `DEVPKEY_Bluetooth_Battery` (`{104EA319-6EE2-4701-BD47-8DDBF425BBE5}`, 2).
const DEVPKEY_BLUETOOTH_BATTERY: DevPropKey = DevPropKey {
    fmtid: Guid {
        data1: 0x104e_a319,
        data2: 0x6ee2,
        data3: 0x4701,
        data4: [0xbd, 0x47, 0x8d, 0xdb, 0xf4, 0x25, 0xbb, 0xe5],
    },
    pid: 2,
};

const DEVPKEY_DEVICE_GUID: Guid = Guid {
    data1: 0xa45c_254e,
    data2: 0xdf1c,
    data3: 0x4efd,
    data4: [0x80, 0x20, 0x67, 0xd1, 0x46, 0xa8, 0x50, 0xe0],
};

const DEVPKEY_DEVICE_DESC: DevPropKey = DevPropKey {
    fmtid: DEVPKEY_DEVICE_GUID,
    pid: 2,
};
const DEVPKEY_DEVICE_CLASS: DevPropKey = DevPropKey {
    fmtid: DEVPKEY_DEVICE_GUID,
    pid: 9,
};
const DEVPKEY_DEVICE_MANUFACTURER: DevPropKey = DevPropKey {
    fmtid: DEVPKEY_DEVICE_GUID,
    pid: 13,
};
const DEVPKEY_DEVICE_FRIENDLY_NAME: DevPropKey = DevPropKey {
    fmtid: DEVPKEY_DEVICE_GUID,
    pid: 14,
};

type GetIdListSizeFn = unsafe extern "system" fn(*mut u32, *const u16, u32) -> u32;
type GetIdListFn = unsafe extern "system" fn(*const u16, *mut u16, u32, u32) -> u32;
type LocateDevNodeFn = unsafe extern "system" fn(*mut u32, *mut u16, u32) -> u32;
type GetDevNodePropFn =
    unsafe extern "system" fn(u32, *const DevPropKey, *mut u32, *mut u8, *mut u32, u32) -> u32;

struct CfgMgrApi {
    get_id_list_size: GetIdListSizeFn,
    get_id_list: GetIdListFn,
    locate_devnode: LocateDevNodeFn,
    get_devnode_prop: GetDevNodePropFn,
}

static CFGMGR: OnceLock<Option<CfgMgrApi>> = OnceLock::new();

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(Some(0)).collect()
}

fn load_api() -> Option<&'static CfgMgrApi> {
    CFGMGR
        .get_or_init(|| {
            let name = wide("cfgmgr32.dll");
            // SAFETY: NUL-terminated UTF-16 name; LOAD_LIBRARY_SEARCH_SYSTEM32
            // restricts resolution strictly to Windows System32.
            let module =
                unsafe { LoadLibraryExW(name.as_ptr(), null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32) };
            if module.is_null() {
                return None;
            }
            unsafe {
                let s1 =
                    GetProcAddress(module, c"CM_Get_Device_ID_List_SizeW".as_ptr() as *const u8);
                let s2 = GetProcAddress(module, c"CM_Get_Device_ID_ListW".as_ptr() as *const u8);
                let s3 = GetProcAddress(module, c"CM_Locate_DevNodeW".as_ptr() as *const u8);
                let s4 = GetProcAddress(module, c"CM_Get_DevNode_PropertyW".as_ptr() as *const u8);
                match (s1, s2, s3, s4) {
                    (Some(s1), Some(s2), Some(s3), Some(s4)) => Some(CfgMgrApi {
                        get_id_list_size: std::mem::transmute::<*const c_void, GetIdListSizeFn>(
                            s1 as *const c_void,
                        ),
                        get_id_list: std::mem::transmute::<*const c_void, GetIdListFn>(
                            s2 as *const c_void,
                        ),
                        locate_devnode: std::mem::transmute::<*const c_void, LocateDevNodeFn>(
                            s3 as *const c_void,
                        ),
                        get_devnode_prop: std::mem::transmute::<*const c_void, GetDevNodePropFn>(
                            s4 as *const c_void,
                        ),
                    }),
                    _ => {
                        FreeLibrary(module);
                        None
                    }
                }
            }
        })
        .as_ref()
}

fn read_battery_byte(api: &CfgMgrApi, devinst: u32) -> Option<u8> {
    let mut prop_type = 0u32;
    let mut value = 0u8;
    let mut size = 1u32;
    // SAFETY: valid devinst, valid property key pointer, 1-byte output buffer.
    let status = unsafe {
        (api.get_devnode_prop)(
            devinst,
            &DEVPKEY_BLUETOOTH_BATTERY,
            &mut prop_type,
            &mut value,
            &mut size,
            0,
        )
    };
    if status == CR_SUCCESS && prop_type == DEVPROP_TYPE_BYTE && size == 1 && value <= 100 {
        Some(value)
    } else {
        None
    }
}

fn read_string_prop(api: &CfgMgrApi, devinst: u32, key: &DevPropKey) -> Option<String> {
    let mut prop_type = 0u32;
    let mut size = 0u32;
    // SAFETY: probing required buffer size with null output pointer.
    unsafe {
        (api.get_devnode_prop)(devinst, key, &mut prop_type, null_mut(), &mut size, 0);
    }
    if prop_type != DEVPROP_TYPE_STRING || size < 2 || size as usize > MAX_STRING_BYTES {
        return None;
    }
    let mut bytes = vec![0u8; size as usize];
    let status = unsafe {
        (api.get_devnode_prop)(
            devinst,
            key,
            &mut prop_type,
            bytes.as_mut_ptr(),
            &mut size,
            0,
        )
    };
    if status != CR_SUCCESS || prop_type != DEVPROP_TYPE_STRING {
        return None;
    }
    let units: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&chunk| u16::from_le_bytes(chunk))
        .take_while(|&c| c != 0)
        .collect();
    let text = String::from_utf16_lossy(&units).trim().to_owned();
    (!text.is_empty()).then_some(text)
}

fn is_bluetooth_instance_id(instance_id: &str) -> bool {
    let upper = instance_id.to_ascii_uppercase();
    upper.starts_with("BTHENUM\\")
        || upper.starts_with("BTHLE\\")
        || upper.starts_with("BTHLEDEVICE\\")
}

/// Extracts a 12-hex-digit Bluetooth address from a Windows PnP instance ID when present.
fn extract_bt_address(instance_id: &str) -> Option<String> {
    for token in instance_id.split(['\\', '&', '_', '#']) {
        if token.len() == 12 && token.bytes().all(|b| b.is_ascii_hexdigit()) {
            let lower = token.to_ascii_lowercase();
            if lower != "000000000000" {
                return Some(lower);
            }
        }
    }
    None
}

fn stable_bt_id(instance_id: &str, name: &str) -> Option<DeviceId> {
    if let Some(addr) = extract_bt_address(instance_id) {
        return DeviceId::new(&format!("bt-{addr}"));
    }
    let mut hash: u32 = 0x811c_9dc5;
    for byte in name.bytes() {
        hash ^= u32::from(byte.to_ascii_lowercase());
        hash = hash.wrapping_mul(0x0100_0193);
    }
    DeviceId::new(&format!("bt-{hash:08x}"))
}

fn infer_category(name: &str, class: Option<&str>) -> Category {
    let lower = name.to_ascii_lowercase();
    if lower.contains("mouse") || lower.contains("mx master") || lower.contains("mx anywhere") {
        return Category::Mouse;
    }
    if lower.contains("keyboard")
        || lower.contains("teclado")
        || lower.contains("keychron")
        || lower.contains("mx keys")
        || lower.contains("k380")
    {
        return Category::Keyboard;
    }
    if lower.contains("headset") || lower.contains("quantum") || lower.contains("arctis") {
        return Category::Headset;
    }
    if lower.contains("headphone")
        || lower.contains("earbud")
        || lower.contains("buds")
        || lower.contains("airpods")
        || lower.contains("fone")
        || lower.contains("jbl")
        || lower.contains("wh-")
        || lower.contains("wf-")
        || lower.contains("audio")
    {
        return Category::Headphones;
    }
    if lower.contains("controller")
        || lower.contains("gamepad")
        || lower.contains("xbox")
        || lower.contains("8bitdo")
        || lower.contains("dualsense")
        || lower.contains("dualshock")
        || lower.contains("joy-con")
        || lower.contains("pro controller")
    {
        return Category::Gamepad;
    }
    if let Some(cls) = class {
        let cls_lower = cls.to_ascii_lowercase();
        if cls_lower == "mouse" {
            return Category::Mouse;
        }
        if cls_lower == "keyboard" {
            return Category::Keyboard;
        }
        if cls_lower == "audioendpoint" || cls_lower == "media" {
            return Category::Headphones;
        }
    }
    Category::Other
}

fn clean_display_name(raw: &str) -> String {
    let trimmed = raw
        .trim_end_matches(" Hands-Free AG Audio")
        .trim_end_matches(" Hands-Free")
        .trim_end_matches(" Stereo")
        .trim();
    if trimmed.is_empty() {
        raw.trim().to_owned()
    } else {
        trimmed.to_owned()
    }
}

fn present_instance_ids(api: &CfgMgrApi) -> Option<Vec<String>> {
    let mut len = 0u32;
    // SAFETY: querying length of multi-sz PnP device ID list for present devices.
    let status =
        unsafe { (api.get_id_list_size)(&mut len, null_mut(), CM_GETIDLIST_FILTER_PRESENT) };
    if status != CR_SUCCESS || len == 0 || (len as usize) > MAX_ID_LIST_CHARS {
        return None;
    }
    let mut buffer = vec![0u16; len as usize];
    let status = unsafe {
        (api.get_id_list)(
            null_mut(),
            buffer.as_mut_ptr(),
            len,
            CM_GETIDLIST_FILTER_PRESENT,
        )
    };
    if status != CR_SUCCESS {
        return None;
    }
    let mut result = Vec::new();
    for slice in buffer.split(|&c| c == 0) {
        if slice.is_empty() {
            break;
        }
        let id = String::from_utf16_lossy(slice);
        if is_bluetooth_instance_id(&id) {
            result.push(id);
        }
    }
    Some(result)
}

/// Scans present Bluetooth devices exposing `DEVPKEY_Bluetooth_Battery`.
pub fn scan() -> Option<Vec<Detected>> {
    let api = load_api()?;
    let ids = present_instance_ids(api)?;
    let mut found: Vec<Detected> = Vec::new();

    for instance_id in ids {
        let mut wide_id = wide(&instance_id);
        let mut devinst = 0u32;
        // SAFETY: `wide_id` is mutable NUL-terminated UTF-16 as required by CM_Locate_DevNodeW.
        let status = unsafe {
            (api.locate_devnode)(&mut devinst, wide_id.as_mut_ptr(), CM_LOCATE_DEVNODE_NORMAL)
        };
        if status != CR_SUCCESS {
            continue;
        }
        let Some(percent) = read_battery_byte(api, devinst) else {
            continue;
        };
        let raw_name = read_string_prop(api, devinst, &DEVPKEY_DEVICE_FRIENDLY_NAME)
            .or_else(|| read_string_prop(api, devinst, &DEVPKEY_DEVICE_DESC))
            .unwrap_or_else(|| i18n::t().bt_default_name.into());
        let name = clean_display_name(&raw_name);
        let Some(id) = stable_bt_id(&instance_id, &name) else {
            continue;
        };
        if found.iter().any(|existing| existing.info.id == id) {
            continue;
        }
        let manufacturer = read_string_prop(api, devinst, &DEVPKEY_DEVICE_MANUFACTURER)
            .filter(|m| !m.eq_ignore_ascii_case("microsoft") && !m.starts_with('('))
            .unwrap_or_else(|| "Bluetooth".into());
        let class = read_string_prop(api, devinst, &DEVPKEY_DEVICE_CLASS);
        let category = infer_category(&name, class.as_deref());

        found.push(Detected {
            info: DeviceInfo {
                id,
                model: name.clone(),
                name,
                manufacturer,
                category,
                connection: Connection::Bluetooth,
                legacy_uid: None,
            },
            reading: Some(Reading {
                battery: Battery::Exact(percent),
                charge: ChargeState::Unknown,
            }),
        });
    }

    Some(found)
}

/// Lists present Bluetooth devices currently exposing `DEVPKEY_Bluetooth_Battery`.
pub fn detect() -> Option<Vec<DeviceInfo>> {
    Some(scan()?.into_iter().map(|d| d.info).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_bt_mac_and_builds_stable_id() {
        let inst = r"BTHENUM\{0000111E-0000-1000-8000-00805F9B34FB}_VID&0002046D_PID&B034\7&123456&0&AABBCCDDEEFF_C00000000";
        assert_eq!(extract_bt_address(inst).as_deref(), Some("aabbccddeeff"));
        assert_eq!(
            stable_bt_id(inst, "MX Master 3S").unwrap().as_str(),
            "bt-aabbccddeeff"
        );
        assert!(is_bluetooth_instance_id(inst));
        assert!(!is_bluetooth_instance_id(r"USB\VID_03F0&PID_05B7\0001"));
    }

    #[test]
    fn infers_categories_and_cleans_audio_suffixes() {
        assert_eq!(
            clean_display_name("JBL Tune 720BT Hands-Free AG Audio"),
            "JBL Tune 720BT"
        );
        assert_eq!(infer_category("MX Master 3S", None), Category::Mouse);
        assert_eq!(infer_category("Keychron K8 Pro", None), Category::Keyboard);
        assert_eq!(infer_category("JBL Tune 720BT", None), Category::Headphones);
        assert_eq!(
            infer_category("Xbox Wireless Controller", None),
            Category::Gamepad
        );
        assert_eq!(infer_category("Unknown Sensor", None), Category::Other);
    }
}
