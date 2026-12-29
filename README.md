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

## Installation (End Users — No Rust Required)

End users do **not** need Rust or Visual Studio Build Tools:

1. Download the portable package `VandoVolt-<version>-win64-portable.zip` (when published) and verify its SHA-256 checksum against `SHA256SUMS.txt`.
2. Extract `VandoVolt.exe` to any folder and run it directly — or run `instalar.cmd` to install into `%LOCALAPPDATA%\VandoVolt` and enable Windows startup.
3. Right-click any tray icon to configure display style, polling interval (default: 5 minutes), language, per-device visibility/alerts, hover panel, and Windows startup.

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
