# Guide: Adding a New Peripheral Protocol

This guide explains how to implement a new battery telemetry protocol in **VandoVolt** safely and cleanly.

## Mandatory Safety Rules

1. **Strict Interface Matching:** Match `(Vendor ID, Product ID, UsagePage, Usage)` before opening or writing to any HID interface. Never write to generic mouse/keyboard/consumer collections.
2. **Telemetry Only:** Never send firmware update, RGB, DPI, macro, or unverified vendor commands. Prefer strictly passive read-only parsing (`hid_io::receive_passive`) whenever the device streams battery data in standard input reports.
3. **Untrusted Input Validation:** Check minimum slice lengths and value ranges (`<= 100` for percentages) before indexing or converting bytes. Zero `unsafe` is allowed in protocol parsers.
4. **Honest Precision:** Return `Battery::Exact(0..=100)` only when the hardware provides a real percentage; return `Battery::Approximate(ApproxLevel)` when the hardware reports discrete tiers.

## Step-by-Step

1. Create `src/protocols/<vendor_model>.rs` exporting a `pub const DESCRIPTOR: Descriptor` (for USB HID devices) or a dedicated provider module (`detect()` + `scan()` for non-HID APIs).
2. Register the module in `src/protocols/mod.rs` (add to `ALL` for HID descriptors, or wire into `src/devices.rs` wrapped in `catch_unwind` for multi-device providers).
3. Add unit tests covering:
   - Valid frames (discharging, charging, full, low).
   - Truncated, empty, and `0xFF`-filled malformed frames.
   - Out-of-range values (`> 100`) and wrong report IDs.
4. Update [`docs/COMPATIBILITY.md`](COMPATIBILITY.md) marking the status as **Implemented** until verified on real physical hardware, at which point it may be promoted to **Tested**.
5. Run the full validation suite:
   ```powershell
   cargo fmt --check
   cargo check --locked
   cargo clippy --locked --all-targets -- -D warnings
   cargo test --locked
   cargo build --release --locked
   ```
