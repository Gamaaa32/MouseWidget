//! Logitech HID++ 2.0 battery reading.
//! Tries features 0x1004 (Unified Battery), 0x1000 (Battery Level Status), 0x1001 (Battery Voltage).
//! Reference: Solaar (github.com/pwr-Solaar/Solaar) lib/logitech_receiver.

use super::{drain, Reading};
use crate::config::LogitechConfig;
use hidapi::{HidApi, HidDevice};
use std::time::{Duration, Instant};

const VID: u16 = 0x046d;
const LONG: u8 = 0x11;
const SHORT: u8 = 0x10;
const SW_ID: u8 = 0x0b;
const TIMEOUT: Duration = Duration::from_millis(350);

enum HppErr {
    /// Receiver says no device at this index / device not reachable.
    NoDevice,
    Timeout,
    Io(String),
}

pub fn read(api: &HidApi, c: &LogitechConfig) -> Reading {
    // On Windows each HID collection is its own path. HID++ long reports live on 0xff00/0x0002
    // (Unifying/Lightspeed/Bolt) or 0xff43/0x0302 (newer receivers, e.g. G Pro X3 Superstrike c0a9,
    // which answers on device index 0xff).
    let receivers: Vec<_> = api
        .device_list()
        .filter(|d| {
            d.vendor_id() == VID
                && matches!((d.usage_page(), d.usage()), (0xff00, 0x0002) | (0xff43, 0x0302))
                && c.pid.map_or(true, |p| d.product_id() == p)
        })
        .collect();

    if receivers.is_empty() {
        return Reading::Absent;
    }

    let indices: Vec<u8> = match c.device_index {
        Some(i) => vec![i],
        // 0xff first: receivers with an integrated device answer there, and it skips 6 timeouts.
        None => vec![0xff, 1, 2, 3, 4, 5, 6],
    };

    let mut last_io: Option<String> = None;
    let mut opened_any = false;
    for info in receivers {
        let dev = match info.open_device(api) {
            Ok(d) => d,
            Err(e) => {
                last_io = Some(e.to_string());
                continue;
            }
        };
        opened_any = true;
        for &idx in &indices {
            match battery(&dev, idx) {
                Ok(Some((battery, charging))) => return Reading::Ok { battery, charging },
                Ok(None) | Err(HppErr::NoDevice) | Err(HppErr::Timeout) => {}
                Err(HppErr::Io(e)) => last_io = Some(e),
            }
        }
    }

    if opened_any {
        // Receiver is there, mouse didn't answer -> asleep / off.
        Reading::Asleep
    } else {
        Reading::Error(last_io.unwrap_or_else(|| "cannot open receiver".into()))
    }
}

fn battery(dev: &HidDevice, idx: u8) -> Result<Option<(u8, bool)>, HppErr> {
    // 0x1004 Unified Battery: fn 1 GetStatus -> [soc%, level flags, charging status, ext power]
    let f = feature_index(dev, idx, 0x1004)?;
    if f != 0 {
        let r = request(dev, idx, f, 1, &[])?;
        let mut pct = r[0];
        if pct == 0 {
            pct = match r[1] {
                x if x & 0x08 != 0 => 100,
                x if x & 0x04 != 0 => 60,
                x if x & 0x02 != 0 => 20,
                x if x & 0x01 != 0 => 5,
                _ => 0,
            };
        }
        return Ok(Some((pct.min(100), matches!(r[2], 1 | 2 | 3))));
    }

    // 0x1000 Battery Level Status: fn 0 -> [level%, next level%, status]
    let f = feature_index(dev, idx, 0x1000)?;
    if f != 0 {
        let r = request(dev, idx, f, 0, &[])?;
        return Ok(Some((r[0].min(100), matches!(r[2], 1 | 2 | 3))));
    }

    // 0x1001 Battery Voltage: fn 0 -> [mV hi, mV lo, flags(bit7 = charging)]
    let f = feature_index(dev, idx, 0x1001)?;
    if f != 0 {
        let r = request(dev, idx, f, 0, &[])?;
        let mv = u16::from_be_bytes([r[0], r[1]]);
        return Ok(Some((volt_to_pct(mv), r[2] & 0x80 != 0)));
    }

    Ok(None)
}

/// IRoot.getFeature(featureId) -> feature index (0 = unsupported)
fn feature_index(dev: &HidDevice, idx: u8, feature_id: u16) -> Result<u8, HppErr> {
    let r = request(dev, idx, 0x00, 0, &feature_id.to_be_bytes())?;
    Ok(r[0])
}

/// Sends a long HID++ 2.0 request and waits for the matching reply. Returns the 16 param bytes.
fn request(dev: &HidDevice, idx: u8, feat: u8, func: u8, params: &[u8]) -> Result<[u8; 16], HppErr> {
    let fsw = (func << 4) | SW_ID;
    let mut out = [0u8; 20];
    out[0] = LONG;
    out[1] = idx;
    out[2] = feat;
    out[3] = fsw;
    out[4..4 + params.len()].copy_from_slice(params);

    drain(dev);
    dev.write(&out).map_err(|e| HppErr::Io(e.to_string()))?;

    let deadline = Instant::now() + TIMEOUT;
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(HppErr::Timeout);
        }
        let mut r = [0u8; 64];
        let n = dev
            .read_timeout(&mut r, left.as_millis().max(1) as i32)
            .map_err(|e| HppErr::Io(e.to_string()))?;
        if n < 5 || (r[0] != LONG && r[0] != SHORT) || r[1] != idx {
            continue;
        }
        // HID++ 1.0 error from receiver: [0x10, idx, 0x8f, feat, fsw, code, 0]
        if r[2] == 0x8f && r[3] == feat && r[4] == fsw {
            return Err(HppErr::NoDevice);
        }
        // HID++ 2.0 error: [0x11, idx, 0xff, feat, fsw, code, ...]
        if r[2] == 0xff && r[3] == feat && r[4] == fsw {
            return Err(HppErr::NoDevice);
        }
        if r[2] == feat && r[3] == fsw {
            let mut p = [0u8; 16];
            let len = (n - 4).min(16);
            p[..len].copy_from_slice(&r[4..4 + len]);
            return Ok(p);
        }
    }
}

/// Rough single-cell Li-ion curve.
fn volt_to_pct(mv: u16) -> u8 {
    const T: [(u16, u8); 11] = [
        (4186, 100), (4067, 90), (3989, 80), (3922, 70), (3859, 60), (3811, 50),
        (3778, 40), (3751, 30), (3717, 20), (3675, 10), (3500, 0),
    ];
    if mv >= T[0].0 {
        return 100;
    }
    for w in T.windows(2) {
        let (hv, hp) = w[0];
        let (lv, lp) = w[1];
        if mv >= lv {
            let f = (mv - lv) as f32 / (hv - lv) as f32;
            return (lp as f32 + f * (hp - lp) as f32).round() as u8;
        }
    }
    0
}
