# Changelog

All notable changes to **VandoVolt** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased] — 0.1.0 (Pre-release on `development`)

### Added
- Official **VandoVolt** branding (`assets/branding/vandovolt.ico`, `vandovolt-mark.png`), embedded Windows `VERSIONINFO` (`FileDescription = "VandoVolt"`), and `asInvoker` PerMonitorV2 application manifest.
- Dynamic multi-device architecture (`src/model.rs`, `src/protocols/`, `src/devices.rs`) with stable device IDs, hotplug detection (`WM_DEVICECHANGE` / `WM_POWERBROADCAST`), per-device last valid reading, dynamic tray icons, and a *Devices* submenu with per-device visibility and alert preferences.
- Read-only wireless controller support: **XInput** (`xinput1_4.dll`), **Sony DualSense / DualSense Edge**, **Sony DualShock 4**, and **Nintendo Switch Pro / Joy-Con**, plus a Fluent-style gamepad vector icon and honest approximate level tags (`CR`/`BX`/`MD`/`AL`/`CH` in `pt-BR`, `CR`/`LO`/`MD`/`HI`/`FL` in `en`).
- Native Windows **Bluetooth Battery Service** reader (`cfgmgr32.dll` / `DEVPKEY_Bluetooth_Battery`), **Logitech HID++ 2.0** (`0x1004` / `0x1000`), and a Fluent-style keyboard vector icon.
- Built-in localization for **English** and **Portuguese (Brazil)** (`src/i18n.rs`) with automatic Windows UI language detection and tray menu switcher.
- Security hardening (`SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32)`, `asInvoker` manifest, bounded 64 KB atomic `config.ini`, GDI/GDI+ null/overflow guards, 30+ automated unit/security/GDI-leak tests) and full documentation (`SECURITY.md`, `docs/THREAT_MODEL.md`, `docs/SECURITY_ARCHITECTURE.md`, `docs/SECURITY_AUDIT.md`, `docs/PERFORMANCE.md`, `docs/COMPATIBILITY.md`).
- Portable Windows distribution packaging script (`scripts/package_portable.ps1`) with SHA-256 checksums and GitHub Actions CI/security workflows.

### Preserved
- Validated USB HID telemetry protocols for **HyperX Cloud III Wireless** and **NZXT Lift Elite Wireless** remain unchanged.
- Verified, idempotent migration from legacy `%LOCALAPPDATA%\PeripheralBattery` to `%LOCALAPPDATA%\VandoVolt`.
