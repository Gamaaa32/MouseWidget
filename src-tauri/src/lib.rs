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
pub fn poll_all(api: &mut HidApi, cfg: &Config, cache: &mut Cache) -> Snapshot {
    let _ = api.refresh_devices();
    let mice = cfg
        .mice
        .iter()
        .filter(|m| m.enabled)
        .map(|m| {
            let r = hid::read(api, &m.driver);
            status_of(m, r, cache)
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
