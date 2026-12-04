//! Core (no Tauri): config, HID drivers, last-known cache. Shared by the app and `hidlist`.

pub mod config;
pub mod hid;

use config::{Config, MouseConfig};
use hid::Reading;
use hidapi::HidApi;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// Last known value per mouse id, persisted to state.json.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Cached {
    pub battery: Option<u8>,
    pub charging: bool,
    /// unix seconds of the last successful reading
    pub last_seen: Option<u64>,
}

pub type Cache = HashMap<String, Cached>;

#[derive(Debug, Clone, Serialize)]
pub struct MouseStatus {
    pub id: String,
    pub name: String,
    pub brand: String,
    /// Fresh if state == "online", otherwise last known.
    pub battery: Option<u8>,
    pub charging: bool,
    /// online | asleep | absent | unconfigured | error
    pub state: &'static str,
    pub last_seen: Option<u64>,
    pub detail: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Snapshot {
    pub mice: Vec<MouseStatus>,
    pub updated_at: u64,
    pub low_battery_threshold: u8,
    pub poll_interval_secs: u64,
    pub ui_scale: f64,
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn load_cache(path: &Path) -> Cache {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_cache(path: &Path, cache: &Cache) {
    if let Ok(s) = serde_json::to_string_pretty(cache) {
        let _ = std::fs::write(path, s);
    }
}

pub fn status_of(m: &MouseConfig, r: Reading, cache: &mut Cache) -> MouseStatus {
    let c = cache.entry(m.id.clone()).or_default();
    let (state, detail) = match r {
        Reading::Ok { battery, charging } => {
            c.battery = Some(battery);
            c.charging = charging;
            c.last_seen = Some(now());
            ("online", None)
        }
        Reading::Asleep => ("asleep", None),
        Reading::Absent => ("absent", None),
        Reading::Unconfigured => ("unconfigured", None),
        Reading::Error(e) => ("error", Some(e)),
    };
    MouseStatus {
        id: m.id.clone(),
        name: m.name.clone(),
        brand: m.brand.clone(),
        battery: c.battery,
        charging: state == "online" && c.charging,
        state,
        last_seen: c.last_seen,
        detail,
    }
}

/// Polls every enabled mouse once. Blocking; call from a background thread.
/// Mice in `paused` (settings panel open) are not touched, so replies don't get mixed up.
pub fn poll_all(api: &mut HidApi, cfg: &Config, cache: &mut Cache, paused: &[String]) -> Snapshot {
    let _ = api.refresh_devices();
    poll_with(cfg, cache, paused, |m| hid::read(api, &m.driver))
}

fn poll_with(cfg: &Config, cache: &mut Cache, paused: &[String], read: impl Fn(&MouseConfig) -> Reading) -> Snapshot {
    let mice = cfg
        .mice
        .iter()
        .filter(|m| m.enabled)
        .map(|m| {
            if paused.contains(&m.id) {
                paused_status(m, cache)
            } else {
                status_of(m, read(m), cache)
            }
        })
        .collect();
    Snapshot {
        mice,
        updated_at: now(),
        low_battery_threshold: cfg.low_battery_threshold,
        poll_interval_secs: cfg.poll_interval_secs,
        ui_scale: cfg.ui_scale,
    }
}

/// Last known value, kept "online" so its card stays on the widget.
fn paused_status(m: &MouseConfig, cache: &mut Cache) -> MouseStatus {
    let mut s = status_of(m, Reading::Asleep, cache);
    if s.battery.is_some() {
        s.state = "online";
        s.charging = cache[&m.id].charging;
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paused_mouse_is_not_read_and_keeps_cached_value() {
        let cfg = config::parse(config::DEFAULT_CONFIG).unwrap();
        let id = cfg.mice.iter().find(|m| m.enabled).unwrap().id.clone();
        let mut cache = Cache::new();
        cache.insert(id.clone(), Cached { battery: Some(55), charging: false, last_seen: Some(1) });
        let fresh = |_: &MouseConfig| Reading::Ok { battery: 90, charging: false };
        let of = |s: Snapshot| s.mice.into_iter().find(|m| m.id == id).map(|m| (m.battery, m.state)).unwrap();
        assert_eq!(of(poll_with(&cfg, &mut cache, &[id.clone()], fresh)), (Some(55), "online"));
        assert_eq!(of(poll_with(&cfg, &mut cache, &[], fresh)), (Some(90), "online"));
    }
}
