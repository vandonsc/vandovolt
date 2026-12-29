# Third-Party Notices — VandoVolt

VandoVolt is licensed under the [MIT License](LICENSE). All runtime and build dependencies in `Cargo.lock` were verified for legal compatibility with MIT.

## Rust Dependencies

| Crate | Version | License | Notes |
| --- | --- | --- | --- |
| `hidapi` (`windows-native`) | `2.6.7` | MIT (vendored C `hidapi` dual-licensed BSD-3-Clause / GPLv3 / HIDAPI) | Used under its permissive MIT / BSD-3-Clause terms with the Windows native backend. |
| `windows-sys` | `0.59.0`, `0.61.2` | MIT OR Apache-2.0 | Official Microsoft Win32 FFI bindings. |
| `windows-targets` / `windows_x86_64_msvc` | `0.52.6` | MIT OR Apache-2.0 | Import libraries for Windows MSVC targets. |
| `windows-link` | `0.2.1` | MIT OR Apache-2.0 | Linker helpers for `windows-sys`. |
| `cc` | `1.11.2` | MIT OR Apache-2.0 | Build-time C compiler invocation for `hidapi`. |
| `find-msvc-tools` | `0.1.15` | MIT OR Apache-2.0 | Build-time MSVC discovery. |
| `cfg-if` | `1.0.5` | MIT OR Apache-2.0 | Compile-time configuration macro. |
| `libc` | `0.2.191` | MIT OR Apache-2.0 | C FFI types. |
| `pkg-config` | `0.3.34` | MIT OR Apache-2.0 | Build-time probe helper. |
| `shlex` | `2.0.1` | MIT OR Apache-2.0 | Build-time shell quoting helper. |

## Protocol Documentation References

All protocol parsers in `src/protocols/` are clean-room Rust implementations written from scratch based on public wire-format specifications and documentation (no GPL code copied):

- **Bluetooth SIG Battery Service (BAS):** GATT UUID `0x180F` / `0x2A19` and Windows `DEVPKEY_Bluetooth_Battery`.
- **Microsoft XInput:** Public Win32 `XInputGetBatteryInformation` specification.
- **Logitech HID++ 2.0:** Public Logitech HID++ 2.0 specification (`IRoot 0x0000`, `Unified Battery 0x1004`, `Battery Status 0x1000`).
- **Sony DualSense / DualShock 4 & Nintendo Switch HID:** Publicly documented input report layouts referenced by Linux kernel HID documentation (`hid-playstation`, `hid-nintendo`).
