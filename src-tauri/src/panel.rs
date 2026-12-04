//! Settings panel: a short-lived window left of the widget. While it exists its mouse is not
//! polled; both are undone in the destroy event, so a dying page cannot leave polling paused.

use crate::bridge::Bridge;
use crate::poller::Shared;
use hidapi::HidApi;
use mouse_glass::config::DriverConfig;
use mouse_glass::hid::group::{group_key, is_blocked};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager, PhysicalPosition, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};

const WIDTH: f64 = 300.0;
const HEIGHT: f64 = 460.0;

#[tauri::command(async)]
pub fn open_panel(app: AppHandle, id: String) -> Result<(), String> {
    if !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return Err("unsupported mouse id".into());
    }
    for (label, w) in app.webview_windows() {
        if label.starts_with("panel-") {
            let _ = w.destroy();
        }
    }
    static N: AtomicU32 = AtomicU32::new(0);
    let label = format!("panel-{}", N.fetch_add(1, Ordering::Relaxed));
    app.state::<Shared>().pause(&id);
    let url = WebviewUrl::App(format!("panel/index.html?id={id}").into());
    let win = WebviewWindowBuilder::new(&app, label, url)
        .title("MouseGlass settings")
        .inner_size(WIDTH, HEIGHT)
        .resizable(false)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .visible(false)
        .build()
        .map_err(|e| {
            app.state::<Shared>().resume(&id);
            e.to_string()
        })?;
    place(&app, &win);
    let opened = Instant::now();
    let (handle, w) = (app.clone(), win.clone());
    win.on_window_event(move |e| match e {
        // Windows bounces focus right after show
        WindowEvent::Focused(false) if opened.elapsed() > Duration::from_millis(300) => {
            let _ = w.destroy();
        }
        WindowEvent::Destroyed => {
            handle.state::<Bridge>().close_all();
            handle.state::<Shared>().resume(&id);
        }
        _ => {}
    });
    let _ = win.show();
    let _ = win.set_focus();
    Ok(())
}

/// Left of the widget, kept inside the work area.
fn place(app: &AppHandle, win: &WebviewWindow) {
    let Some(widget) = app.get_webview_window("widget") else { return };
    let (Ok(at), Ok(size), Ok(Some(m))) = (widget.outer_position(), win.outer_size(), widget.primary_monitor()) else {
        return;
    };
    let area = m.work_area();
    let x = (at.x - size.width as i32).max(area.position.x);
    let _ = win.set_position(PhysicalPosition::new(x, at.y));
}

#[tauri::command]
pub fn close_panel(window: WebviewWindow) {
    let _ = window.destroy();
}

#[tauri::command]
pub fn panel_open(app: AppHandle) -> bool {
    app.state::<Shared>().panel_open()
}

/// HID group keys (see hid_list) that belong to this mouse.
#[tauri::command(async)]
pub fn panel_devices(app: AppHandle, id: String) -> Result<Vec<String>, String> {
    let api = HidApi::new().map_err(|e| e.to_string())?;
    let keys = |vid: u16, pids: &[u16], serial: Option<&str>| -> Vec<String> {
        api.device_list()
            .filter(|d| d.vendor_id() == vid && (pids.is_empty() || pids.contains(&d.product_id())))
            .filter(|d| !is_blocked(d.vendor_id(), d.product_id()))
            .filter(|d| serial.map_or(true, |s| d.serial_number() == Some(s)))
            .map(|d| group_key(&d.path().to_string_lossy()))
            .collect()
    };
    // auto-detected mice: "auto-<vid>-<pid>" in decimal (ui/detect.js)
    if let Some((v, p)) = id.strip_prefix("auto-").and_then(|r| r.split_once('-')) {
        let (v, p) = (v.parse().map_err(|_| "bad id")?, p.parse().map_err(|_| "bad id")?);
        return Ok(keys(v, &[p], None));
    }
    let cfg = app.state::<Shared>().config();
    let m = cfg.mice.iter().find(|m| m.id == id).ok_or("unknown mouse")?;
    Ok(match &m.driver {
        DriverConfig::Logitech(c) => keys(0x046d, c.pid.as_slice(), None),
        DriverConfig::Generic(g) if g.identify.is_some() => mouse_glass::hid::generic::identified_paths(&api, g)
            .iter()
            .map(|p| group_key(p))
            .collect(),
        DriverConfig::Generic(g) => keys(g.vid, &g.pid, g.serial.as_deref()),
        DriverConfig::Unconfigured => Vec::new(),
    })
}
