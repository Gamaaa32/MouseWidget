//! Config-driven driver for web-driver mice (G-Wolves, WLmouse, ATK, CRDRAKO, ...).
//! One request -> one reply; byte positions come from mice.json.

use super::{drain, Reading};
use crate::config::{GenericConfig, Identify, ReportKind, Request, Response};
use hidapi::{HidApi, HidDevice};
use std::thread::sleep;
use std::time::{Duration, Instant};

pub fn read(api: &HidApi, c: &GenericConfig) -> Reading {
    let candidates: Vec<_> = api
        .device_list()
        .filter(|d| {
            d.vendor_id() == c.vid
                && c.pid.contains(&d.product_id())
                && c.usage_page.map_or(true, |u| d.usage_page() == u)
                && c.usage.map_or(true, |u| d.usage() == u)
                && c.interface.map_or(true, |i| d.interface_number() == i)
                && c.serial.as_deref().map_or(true, |s| d.serial_number() == Some(s))
        })
        .collect();

    if candidates.is_empty() {
        return Reading::Absent;
    }

    let mut answered_offline = false;
    let mut not_ours = 0;
    let n_candidates = candidates.len();
    let mut last_err: Option<String> = None;
    for info in candidates {
        let dev = match info.open_device(api) {
            Ok(d) => d,
            Err(e) => {
                last_err = Some(e.to_string());
                continue;
            }
        };
        if let Some(id) = &c.identify {
            match identify(&dev, c, id) {
                Ok(Some(true)) => {}
                Ok(Some(false)) => {
                    not_ours += 1;
                    continue;
                }
                Ok(None) => {
                    answered_offline = true; // dongle silent: can't tell, treat like asleep
                    continue;
                }
                Err(e) => {
                    last_err = Some(e);
                    continue;
                }
            }
        }
        match query(&dev, c) {
            Ok(Some((battery, charging))) => return Reading::Ok { battery, charging },
            Ok(None) => answered_offline = true,
            Err(e) => last_err = Some(e),
        }
    }

    if answered_offline {
        Reading::Asleep
    } else if not_ours == n_candidates {
        // Every matching dongle answered and belongs to a different mouse.
        Reading::Absent
    } else {
        Reading::Error(last_err.unwrap_or_else(|| "no response".into()))
    }
}

/// Paths of the dongles that answer `identify` as this mouse (settings panel).
pub fn identified_paths(api: &HidApi, c: &GenericConfig) -> Vec<String> {
    let Some(id) = &c.identify else { return Vec::new() };
    api.device_list()
        .filter(|d| {
            d.vendor_id() == c.vid
                && c.pid.contains(&d.product_id())
                && c.usage_page.map_or(true, |u| d.usage_page() == u)
                && c.usage.map_or(true, |u| d.usage() == u)
        })
        .filter(|d| d.open_device(api).is_ok_and(|dev| identify(&dev, c, id) == Ok(Some(true))))
        .map(|d| d.path().to_string_lossy().into_owned())
        .collect()
}

fn send(dev: &HidDevice, r: &Request) -> Result<(), String> {
    let mut buf = Vec::with_capacity(65);
    buf.push(r.report_id);
    buf.extend_from_slice(&r.bytes);
    if let Some(n) = r.pad_to {
        buf.resize(n + 1, 0);
    }
    let res = match r.kind {
        ReportKind::Feature => dev.send_feature_report(&buf),
        _ => dev.write(&buf).map(|_| ()),
    };
    res.map_err(|e| format!("send failed: {e}"))?;
    if r.delay_ms > 0 {
        sleep(Duration::from_millis(r.delay_ms));
    }
    Ok(())
}

/// Ok(Some(true)) = this dongle is ours, Ok(Some(false)) = another mouse's, Ok(None) = no reply.
fn identify(dev: &HidDevice, c: &GenericConfig, id: &Identify) -> Result<Option<bool>, String> {
    drain(dev);
    send(dev, &id.request)?;
    let reply = read_reply(dev, &c.response, c.timeout_ms, |d| {
        id.matches.iter().all(|m| m.test(d) == Some(true))
    })?;
    Ok(reply.map(|d| id.expect.iter().all(|m| m.test(&d) == Some(true))))
}

/// Ok(Some) = battery reading, Ok(None) = dongle says mouse offline / no reply in time.
fn query(dev: &HidDevice, c: &GenericConfig) -> Result<Option<(u8, bool)>, String> {
    drain(dev);
    for p in &c.pre {
        send(dev, p)?;
    }
    send(dev, &c.request)?;
    let reply = read_reply(dev, &c.response, c.timeout_ms, |d| parse(d, &c.response).is_some())?;
    Ok(reply.and_then(|d| parse(&d, &c.response).flatten()))
}

/// Reads reports the way `resp` describes until one satisfies `want` or the timeout runs out.
/// Returns the report data without the report id.
fn read_reply(
    dev: &HidDevice,
    resp: &Response,
    timeout_ms: u64,
    want: impl Fn(&[u8]) -> bool,
) -> Result<Option<Vec<u8>>, String> {
    let deadline = Instant::now() + Duration::from_millis(timeout_ms);

    if resp.kind == ReportKind::Feature {
        loop {
            let mut buf = vec![0u8; resp.length.unwrap_or(64) + 1];
            buf[0] = resp.report_id;
            let n = dev
                .get_feature_report(&mut buf)
                .map_err(|e| format!("get feature failed: {e}"))?;
            // hidapi puts the report id in buf[0]; data starts at 1
            if n > 1 && want(&buf[1..n]) {
                return Ok(Some(buf[1..n].to_vec()));
            }
            if Instant::now() >= deadline {
                return Ok(None);
            }
            sleep(Duration::from_millis(25));
        }
    }

    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Ok(None);
        }
        let mut buf = [0u8; 128];
        let n = dev
            .read_timeout(&mut buf, left.as_millis().max(1) as i32)
            .map_err(|e| format!("read failed: {e}"))?;
        if n == 0 {
            continue;
        }
        // Windows hidapi: numbered reports keep the id in byte 0, report id 0 is stripped.
        let data = if resp.report_id != 0 {
            if buf[0] != resp.report_id {
                continue;
            }
            &buf[1..n]
        } else {
            &buf[..n]
        };
        if want(data) {
            return Ok(Some(data.to_vec()));
        }
    }
}

/// None = not our reply. Some(None) = reply says offline. Some(Some) = reading.
pub fn parse(data: &[u8], r: &Response) -> Option<Option<(u8, bool)>> {
    for m in &r.matches {
        if m.test(data) != Some(true) {
            return None;
        }
    }
    if !r.offline.is_empty() && r.offline.iter().all(|m| m.test(data) == Some(true)) {
        return Some(None);
    }
    let raw = (*data.get(r.battery.offset)? & r.battery.mask) as u32;
    let max = r.battery.max.max(1) as u32;
    let pct = ((raw * 100 + max / 2) / max).min(100) as u8;
    let charging = r
        .charging
        .as_ref()
        .and_then(|m| m.test(data))
        .unwrap_or(false);
    Some(Some((pct, charging)))
}

#[cfg(test)]
mod tests {
    use super::parse;
    use crate::config;

    #[test]
    fn example_config_parses_reply() {
        let cfg = config::parse(config::DEFAULT_CONFIG).unwrap();
        let ex = cfg.mice.iter().find(|m| m.id == "_example-generic").unwrap();
        let config::DriverConfig::Generic(g) = &ex.driver else { panic!() };
        // data (no report id): [cmd=04, online=00, .., .., .., battery=0x40, charging=01]
        let reply = [0x04, 0x00, 0, 0, 0, 0x40, 0x01];
        assert_eq!(parse(&reply, &g.response), Some(Some((64, true))));
        let offline = [0x04, 0x01, 0, 0, 0, 0x00, 0x00];
        assert_eq!(parse(&offline, &g.response), Some(None));
        let other = [0x05, 0x00, 0, 0, 0, 0x40, 0x01];
        assert_eq!(parse(&other, &g.response), None);
    }

    /// Real replies captured from G-Wolves HTX / WLmouse Beast G (sniffs/gwolves-wlmouse.md).
    #[test]
    fn gwolves_wlmouse_replies() {
        let cfg = config::parse(config::DEFAULT_CONFIG).unwrap();
        for id in ["gwolves-1", "wlmouse-1"] {
            let m = cfg.mice.iter().find(|m| m.id == id).unwrap();
            let config::DriverConfig::Generic(g) = &m.driver else { panic!("{id} not generic") };
            let r = &g.response;
            assert_eq!(parse(&[0xa1, 0, 2, 2, 0, 0x83, 0x00, 0x46], r), Some(Some((70, false))));
            assert_eq!(parse(&[0xa1, 0, 2, 2, 0, 0x83, 0x01, 0x4c], r), Some(Some((76, true))));
            assert_eq!(parse(&[0xa0, 0, 2, 2, 0, 0x83], r), Some(None)); // mouse off
            assert_eq!(parse(&[0xa1, 0, 2, 6, 0, 0x81, 0, 0, 9, 4], r), None); // other command
        }
    }
}
