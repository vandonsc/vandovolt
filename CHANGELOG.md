# Changelog

All notable changes to **VandoVolt** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [v0.1.0-beta.2] — Pre-release (Windows x64)

- Fixed `GH_REPO` environment configuration and Markdown formatting in `.github/workflows/release.yml` so GitHub Releases attach `VandoVolt-v0.1.0-beta.2-windows-x64.zip` and `SHA256SUMS.txt` cleanly.

## [v0.1.0-beta.1] — Pre-release (Windows x64)

First public pre-release of **VandoVolt** for Windows 11 x64 (`VandoVolt v0.1.0-beta.1 — Windows x64`).

### Added
- Official **VandoVolt** branding (`assets/branding/vandovolt.ico`, `vandovolt-mark.png`), embedded Windows `VERSIONINFO` (`FileDescription = "VandoVolt"`, `ProductName = "VandoVolt"`), and `asInvoker` PerMonitorV2 application manifest.
- Dynamic multi-device architecture (`src/model.rs`, `src/protocols/`, `src/devices.rs`) with stable device IDs, hotplug detection (`WM_DEVICECHANGE` / `WM_POWERBROADCAST`), per-device last valid reading, dynamic tray icons, and a *Devices* submenu with per-device visibility and alert preferences.
- Read-only wireless controller support: **XInput** (`xinput1_4.dll`), **Sony DualSense / DualSense Edge**, **Sony DualShock 4**, and **Nintendo Switch Pro / Joy-Con**, plus a Fluent-style gamepad vector icon and honest approximate level tags (`CR`/`BX`/`MD`/`AL`/`CH` in `pt-BR`, `CR`/`LO`/`MD`/`HI`/`FL` in `en`).
- Native Windows **Bluetooth Battery Service** reader (`cfgmgr32.dll` / `DEVPKEY_Bluetooth_Battery`), **Logitech HID++ 2.0** (`0x1004` / `0x1000`), and a Fluent-style keyboard vector icon.
- Built-in localization for **English** and **Portuguese (Brazil)** (`src/i18n.rs`) with automatic Windows UI language detection and tray menu switcher.
- Security hardening (`SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32)`, `asInvoker` manifest, static CRT linkage eliminating `VCRUNTIME140.dll`, bounded 64 KB atomic `config.ini`, GDI/GDI+ null/overflow guards, 30 automated unit/security/GDI-leak tests) and full security/performance/compatibility documentation.
- Automated GitHub Actions release pipeline (`.github/workflows/release.yml`) producing portable `VandoVolt-v0.1.0-beta.1-windows-x64.zip` + `SHA256SUMS.txt`.

### Preserved
- Validated USB HID telemetry protocols for **HyperX Cloud III Wireless** and **NZXT Lift Elite Wireless** remain unchanged.
- Verified, idempotent migration from legacy `%LOCALAPPDATA%\PeripheralBattery` to `%LOCALAPPDATA%\VandoVolt`.
