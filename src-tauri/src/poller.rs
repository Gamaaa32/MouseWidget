//! Background polling thread + shared state.

use hidapi::HidApi;
use mouse_glass::config::{self, Config};
use mouse_glass::{Cache, Snapshot};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, SystemTime};
use tauri::{AppHandle, Emitter, Manager};

pub struct Shared {
    pub config_path: PathBuf,
    cache_path: PathBuf,
    config: Mutex<(Config, Option<SystemTime>)>,
    cache: Mutex<Cache>,
    api: Mutex<Option<HidApi>>,
    last: Mutex<Option<Snapshot>>,
    /// One entry per open settings panel.
    paused: Mutex<Vec<String>>,
}

impl Shared {
    pub fn init(app: &AppHandle) -> Result<Self, Box<dyn std::error::Error>> {
        let dir = app.path().app_config_dir()?;
        std::fs::create_dir_all(&dir)?;
        let config_path = std::env::var_os("MOUSEGLASS_CONFIG")
            .map(PathBuf::from)
            .unwrap_or_else(|| dir.join("mice.json"));
        if !config_path.exists() {
            std::fs::write(&config_path, config::DEFAULT_CONFIG)?;
        }
        let cache_path = dir.join("state.json");
        let (cfg, mtime) = load_config(&config_path);
        Ok(Self {
            cache: Mutex::new(mouse_glass::load_cache(&cache_path)),
            config: Mutex::new((cfg, mtime)),
            config_path,
            cache_path,
            api: Mutex::new(None),
            last: Mutex::new(None),
            paused: Mutex::new(Vec::new()),
        })
    }

    /// Cheap: returns the last poll (or cached values before the first poll finishes).
    pub fn snapshot(&self) -> Snapshot {
        if let Some(s) = self.last.lock().unwrap().clone() {
            return s;
        }
        let cfg = self.config.lock().unwrap().0.clone();
        let mut cache = self.cache.lock().unwrap().clone();
        Snapshot {
            mice: cfg
                .mice
                .iter()
                .filter(|m| m.enabled)
                .map(|m| {
                    let mut s = mouse_glass::status_of(m, mouse_glass::hid::Reading::Asleep, &mut cache);
                    s.state = "pending";
                    s
                })
                .collect(),
            updated_at: 0,
            low_battery_threshold: cfg.low_battery_threshold,
            poll_interval_secs: cfg.poll_interval_secs,
            ui_scale: cfg.ui_scale,
        }
    }

    /// Stop polling this mouse. Returns after a poll that is already running has finished.
    pub fn pause(&self, id: &str) {
        self.paused.lock().unwrap().push(id.to_string());
        drop(self.api.lock().unwrap());
    }

    pub fn resume(&self, id: &str) {
        let mut p = self.paused.lock().unwrap();
        if let Some(i) = p.iter().position(|x| x == id) {
            p.remove(i);
        }
    }

    pub fn panel_open(&self) -> bool {
        !self.paused.lock().unwrap().is_empty()
    }

    pub fn config(&self) -> Config {
        self.config.lock().unwrap().0.clone()
    }

    /// Replace mice.json with the config built into this version (old one kept as mice.json.bak).
    /// The next poll picks it up through reload_if_changed.
    pub fn reset_config(&self) -> std::io::Result<()> {
        if self.config_path.exists() {
            std::fs::copy(&self.config_path, self.config_path.with_extension("json.bak"))?;
        }
        std::fs::write(&self.config_path, config::DEFAULT_CONFIG)
    }

    /// Re-read mice.json when it changed on disk (no restart needed after editing).
    fn reload_if_changed(&self) {
        let cur = std::fs::metadata(&self.config_path).and_then(|m| m.modified()).ok();
        let mut g = self.config.lock().unwrap();
        if cur != g.1 {
            let (cfg, mtime) = load_config(&self.config_path);
            *g = (cfg, mtime);
        }
    }
}

fn load_config(path: &PathBuf) -> (Config, Option<SystemTime>) {
    let mtime = std::fs::metadata(path).and_then(|m| m.modified()).ok();
    let text = std::fs::read_to_string(path).unwrap_or_default();
    match config::parse(&text) {
        Ok(c) => (c, mtime),
        Err(e) => {
            eprintln!("mice.json invalid ({e}); using defaults");
            (config::parse(config::DEFAULT_CONFIG).expect("default config"), mtime)
        }
    }
}

/// Poll every mouse now (blocking), store, notify UI + tray.
pub fn poll_now(app: &AppHandle) -> Snapshot {
    let shared = app.state::<Shared>();
    shared.reload_if_changed();
    let cfg = shared.config();

    let snap = {
        // The api mutex also serialises concurrent polls (timer + refresh button).
        let mut api_guard = shared.api.lock().unwrap();
        if api_guard.is_none() {
            *api_guard = HidApi::new().ok();
        }
        let Some(api) = api_guard.as_mut() else {
            return shared.snapshot();
        };
        let mut cache = shared.cache.lock().unwrap();
        let paused = shared.paused.lock().unwrap().clone();
        let snap = mouse_glass::poll_all(api, &cfg, &mut cache, &paused);
        mouse_glass::save_cache(&shared.cache_path, &cache);
        snap
    };

    *shared.last.lock().unwrap() = Some(snap.clone());
    crate::tray::update_tooltip(app, &snap);
    let _ = app.emit("state-updated", &snap);
    snap
}

pub fn spawn(app: AppHandle) {
    std::thread::spawn(move || loop {
        poll_now(&app);
        let secs = app.state::<Shared>().config().poll_interval_secs.max(10);
        std::thread::sleep(Duration::from_secs(secs));
    });
}
