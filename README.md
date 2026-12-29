# VandoVolt

*A lightweight, secure and open-source wireless peripheral battery monitor for Windows, built with Rust.*

[Português (Brasil)](README.pt-BR.md) · [Compatibility Matrix](docs/COMPATIBILITY.md) · [Security Policy](SECURITY.md) · [Performance](docs/PERFORMANCE.md)

---

## Overview

**VandoVolt** runs quietly in the Windows 11 notification area (System Tray), displaying real-time battery status for wireless mice, headsets, keyboards, gamepads, and Bluetooth peripherals using **native Win32, GDI, GDI+, and DWM APIs** — with no Electron, no WebView2, no background Windows services, and zero telemetry.

### Key Highlights

- **Ultra-lightweight:** ~`2.82 MB` private memory, `0%` idle CPU, `7` GDI objects, `378 KB` standalone executable (see [real measurements](docs/PERFORMANCE.md)).
- **100% Offline & Private:** Zero network connections, zero analytics, zero ads, no automatic remote updates.
- **Security by Design:** Embedded `asInvoker` manifest (no UAC admin required), `LOAD_LIBRARY_SEARCH_SYSTEM32` DLL protection, bounded atomic config I/O, and zero unverified proprietary commands (see [Threat Model](docs/THREAT_MODEL.md) & [Security Audit](docs/SECURITY_AUDIT.md)).
- **Windows 11 Fluent Native Design:** Automatic light/dark theme (`AppsUseLightTheme`), Per-Monitor DPI Awareness V2, 4× supersampled antialiased tray icons in 3 styles (*Icon + percentage*, *Percentage only*, *Integrated charge gauge*), and an on-demand hover panel.
- **Bilingual UI:** Automatic Windows language detection with built-in **English** and **Portuguese (Brazil)** support via the tray menu.

---

## Compatibility Summary

VandoVolt only claims support for actually implemented protocols and never invents exact percentages when hardware only reports coarse tiers:

- **Tested on real hardware:** HyperX Cloud III Wireless, NZXT Lift Elite Wireless.
- **Implemented (awaiting community/real-hardware validation):**
  - **Bluetooth Battery Service** (native Windows `DEVPKEY_Bluetooth_Battery` — Logitech, Keychron, JBL, Microsoft, Razer/Corsair/SteelSeries/ASUS/Glorious/Redragon in Bluetooth mode, etc.)
  - **Logitech HID++ 2.0** (`0x1004` Unified Battery & `0x1000` Battery Status)
  - **XInput Wireless Controllers** (Xbox, 8BitDo, GameSir, Flydigi, EasySMX, Logitech F710 in XInput mode — read-only, zero game interference)
  - **Sony DualSense / DualSense Edge & DualShock 4** (passive read-only HID)
  - **Nintendo Switch Pro Controller & Joy-Con L/R** (passive read-only HID)

See the full honest breakdown (**Tested**, **Implemented**, **Partial**, **Not Supported**) in [`docs/COMPATIBILITY.md`](docs/COMPATIBILITY.md).

---

## Download

Download the latest portable Windows x64 build directly from **GitHub Releases** — no Rust, Cargo, or Visual Studio required:

- **Official Releases:** https://github.com/vandonsc/vandovolt/releases

### How to Install & Run (Portable)

1. Download `VandoVolt-v0.1.0-beta.1-windows-x64.zip` and `SHA256SUMS.txt` from the official Releases page.
2. *(Recommended)* Verify the ZIP file integrity in PowerShell:
   ```powershell
   Get-FileHash .\VandoVolt-v0.1.0-beta.1-windows-x64.zip -Algorithm SHA256
   ```
   Compare the output hash against `SHA256SUMS.txt`.
3. Extract the ZIP to any folder of your choice (for example, `%LOCALAPPDATA%\VandoVolt`).
4. Double-click `VandoVolt.exe` — no administrator privileges (UAC) are required.
5. **Enable automatic startup:** Right-click any VandoVolt icon in the Windows notification area (System Tray) and enable **Start with Windows**.
6. **Exit cleanly:** Right-click any VandoVolt tray icon and click **Exit**.
7. **Remove / Uninstall:** Disable **Start with Windows** in the tray menu (if enabled), click **Exit**, delete the extracted folder (`VandoVolt.exe`), and optionally delete `%LOCALAPPDATA%\VandoVolt\config.ini` to remove saved preferences.

> **Code Signing & Checksum Notice:** `VandoVolt.exe` is currently **not digitally signed** (Authenticode), so Windows SmartScreen may show an *"Unknown publisher"* warning. SHA-256 checksums verify file integrity against corruption during download, but **do not replace a digital signature or guarantee origin authenticity**.

### System Requirements & Tested Devices

- **Supported Windows versions:** Windows 11 (`x64` / `x86_64`).
- **Devices tested on real physical hardware:**
  - **HyperX Cloud III Wireless**
  - **NZXT Lift Elite Wireless**
- **Compatibility scope:** Support depends strictly on implemented protocols (see [`docs/COMPATIBILITY.md`](docs/COMPATIBILITY.md)). VandoVolt does **not** claim universal compatibility with all wireless peripherals.

## Building from Source (Developers)

Requires Rust (`x86_64-pc-windows-msvc`), Visual Studio C++ Build Tools, and Windows SDK:

```powershell
cargo test --locked
cargo build --release --locked
# Optional: create portable ZIP + SHA256SUMS.txt in dist/
powershell -ExecutionPolicy Bypass -File scripts\package_portable.ps1
```

Or simply run `compilar.cmd` followed by `instalar.cmd`.

---

## Documentation

- [`docs/COMPATIBILITY.md`](docs/COMPATIBILITY.md) — Official peripheral compatibility matrix
- [`docs/CONTROLLERS.md`](docs/CONTROLLERS.md) — Wireless controller APIs & protocols
- [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) — Modular architecture & data flow
- [`docs/ADDING_PROTOCOLS.md`](docs/ADDING_PROTOCOLS.md) — How to add a new protocol safely
- [`docs/PERFORMANCE.md`](docs/PERFORMANCE.md) — Measured resource usage & reliability tests
- [`SECURITY.md`](SECURITY.md) · [`docs/THREAT_MODEL.md`](docs/THREAT_MODEL.md) · [`docs/SECURITY_AUDIT.md`](docs/SECURITY_AUDIT.md)
- [`CONTRIBUTING.md`](CONTRIBUTING.md) · [`CHANGELOG.md`](CHANGELOG.md) · [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md)

## License

Licensed under the [MIT License](LICENSE).
