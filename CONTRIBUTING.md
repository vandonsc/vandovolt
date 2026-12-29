# Contributing to VandoVolt

Thank you for your interest in contributing to **VandoVolt**!

## Core Engineering Principles

Before opening a pull request, please review [`AGENTS.md`](AGENTS.md) and keep these permanent rules in mind:

1. **Lightweight & Native:** Pure Rust + Windows native Win32/GDI/GDI+ APIs. No Electron, Tauri, WebView2, heavy UI frameworks, or background services.
2. **100% Offline & Private:** Zero telemetry, analytics, ads, or network calls.
3. **Security First:** Validate all HID/Bluetooth/INI inputs, minimize `unsafe` with `// SAFETY:` comments, and **never send unverified or unknown proprietary commands** to peripherals.
4. **Honest Compatibility:** Never invent exact percentages when hardware only reports coarse tiers, and only mark a device as **Tested** after real-hardware verification.

## Adding a New Peripheral Protocol

See [`docs/ADDING_PROTOCOLS.md`](docs/ADDING_PROTOCOLS.md) for the step-by-step protocol implementation guide.

## Local Validation Checklist

Run all checks before submitting a PR:

```powershell
cargo fmt --check
cargo check --locked
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
```

Include unit tests with valid, truncated, and out-of-range frames for any new parser.
