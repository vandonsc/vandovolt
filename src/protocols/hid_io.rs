//! Shared HID request/response helpers (moved unchanged from the original `devices.rs`).

use hidapi::HidDevice;
use std::time::{Duration, Instant};

/// Discards up to eight pending input reports so stale frames are not parsed.
pub fn drain(d: &HidDevice) {
    let mut b = [0; 256];
    for _ in 0..8 {
        if !matches!(d.read_timeout(&mut b,0),Ok(n) if n>0) {
            break;
        }
    }
}

/// Waits up to 1.5 s for the first report accepted by `parse`.
pub fn receive<T>(d: &HidDevice, parse: impl Fn(&[u8]) -> Option<T>) -> Option<T> {
    let end = Instant::now() + Duration::from_millis(1500);
    let mut b = [0; 256];
    while Instant::now() < end {
        let n = d.read_timeout(&mut b, 100).ok()?;
        if let Some(v) = parse(&b[..n]) {
            return Some(v);
        }
    }
    None
}

/// Passively reads already-streaming HID input reports for up to 250 ms without
/// writing any output or feature report to the device.
pub fn receive_passive<T>(d: &HidDevice, parse: impl Fn(&[u8]) -> Option<T>) -> Option<T> {
    let end = Instant::now() + Duration::from_millis(250);
    let mut b = [0; 256];
    while Instant::now() < end {
        let n = d.read_timeout(&mut b, 40).ok()?;
        if n > 0 {
            if let Some(v) = parse(&b[..n]) {
                return Some(v);
            }
        }
    }
    None
}
