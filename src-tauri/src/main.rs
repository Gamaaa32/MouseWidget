#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod bridge;
mod panel;
mod poller;
#[cfg(windows)]
mod rawinput;
mod tray;
mod widget;

use std::sync::atomic::{AtomicBool, Ordering};

use poller::Shared;
use tauri::{AppHandle, Manager, RunEvent, WebviewWindow};

#[tauri::command]
fn get_state(app: AppHandle) -> mouse_glass::Snapshot {
    app.state::<Shared>().snapshot()
}

#[tauri::command]
async fn refresh(app: AppHandle) -> Result<mouse_glass::Snapshot, String> {
    tauri::async_runtime::spawn_blocking(move || poller::poll_now(&app))
        .await
        .map_err(|e| e.to_string())
}

/// What mice.json already covers, so auto-detect (ui/detect.js) only looks at the rest.
#[tauri::command]
fn configured_ids(app: AppHandle) -> Vec<mouse_glass::config::Claim> {
    mouse_glass::config::claims(&app.state::<Shared>().config())
}

/// Widget click: open the mouse's own settings (web driver in the default browser, or an app).
#[tauri::command]
fn open_settings(app: AppHandle, id: String) -> Result<(), String> {
    let find = |cfg: &mouse_glass::config::Config| {
        cfg.mice.iter().find(|m| m.id == id).and_then(|m| m.settings.clone())
    };
    // mice.json from an older version has no "settings": fall back to the built-in default.
    // auto-detected mice (ui/detect.js) have no mice.json entry
    let auto = || id.starts_with("auto-").then(|| "https://control.openmouse.app/".to_string());
    let target = find(&app.state::<Shared>().config())
        .or_else(|| mouse_glass::config::parse(mouse_glass::config::DEFAULT_CONFIG).ok().as_ref().and_then(find))
        .or_else(auto)
        .ok_or_else(|| format!("no \"settings\" for {id}"))?;
    let lower = target.to_ascii_lowercase();
    let res = if lower.starts_with("https://") || lower.starts_with("http://") {
        // explorer hands URLs to the default browser
        std::process::Command::new("explorer").arg(&target).spawn()
    } else {
        std::process::Command::new(&target).spawn()
    };
    res.map(|_| ()).map_err(|e| format!("cannot open {target}: {e}"))
}

/// The page tells us its content size so the transparent window fits the cards exactly.
#[tauri::command]
fn fit_widget(window: WebviewWindow, width: f64, height: f64) {
    widget::fit(&window, width, height);
}

fn main() {
    tauri::Builder::default()
        // rawinput.rs owns the process's raw mouse input; Tauri must not register its own.
        .device_event_filter(tauri::DeviceEventFilter::Never)
        .manage(bridge::Bridge::default())
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            widget::toggle(app);
        }))
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .setup(|app| {
            let shared = Shared::init(app.handle())?;
            app.manage(shared);
            tray::build(app.handle())?;
            widget::create(app.handle())?;
            poller::spawn(app.handle().clone());

            // Picked up a different mouse -> read all mice now instead of waiting for the timer.
            #[cfg(windows)]
            {
                static BUSY: AtomicBool = AtomicBool::new(false);
                let handle = app.handle().clone();
                rawinput::spawn(move || {
                    if BUSY.swap(true, Ordering::AcqRel) {
                        return; // a switch-triggered poll is already running
                    }
                    let h = handle.clone();
                    std::thread::spawn(move || {
                        poller::poll_now(&h);
                        BUSY.store(false, Ordering::Release);
                    });
                });
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_state, refresh, fit_widget, open_settings, configured_ids,
            panel::open_panel, panel::close_panel, panel::panel_open, panel::panel_devices,
            bridge::hid_list, bridge::hid_open, bridge::hid_close, bridge::hid_send, bridge::hid_get_feature
        ])
        .build(tauri::generate_context!())
        .expect("error while building MouseGlass")
        .run(|_app, event| {
            // Hiding the widget must not quit the app; only "Keluar" in the tray menu does.
            if let RunEvent::ExitRequested { api, code, .. } = event {
                if code.is_none() {
                    api.prevent_exit();
                }
            }
        });
}
