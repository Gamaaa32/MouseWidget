//! Always-on desktop widget: a transparent, undecorated window pinned to the top-right corner of
//! the primary monitor, kept BELOW normal windows (it never covers games or apps).
//! The page reports its content size through `fit`, so the window is exactly as big as the
//! cards it shows. Clicking the tray icon hides/shows it.

use tauri::{AppHandle, LogicalSize, Manager, PhysicalPosition, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

const LABEL: &str = "widget";
/// Gap to the screen edges, logical px.
const MARGIN: f64 = 6.0;

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("index.html".into()))
        .title("MouseGlass")
        .inner_size(284.0, 1.0)
        .resizable(false)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_bottom(true)
        .skip_taskbar(true)
        .focused(false)
        .visible(false) // shown by `fit` once there is something to show
        .build()?;
    Ok(())
}

/// Called by the page after every render with its content size (logical px).
pub fn fit(win: &WebviewWindow, width: f64, height: f64) {
    if height < 1.0 {
        let _ = win.hide();
        return;
    }
    let _ = win.set_size(LogicalSize::new(width.max(1.0), height));
    place(win);
    if !USER_HIDDEN.load(std::sync::atomic::Ordering::Relaxed) {
        let _ = win.show();
    }
}

static USER_HIDDEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Tray click / second launch: hide or show the widget.
pub fn toggle(app: &AppHandle) {
    let Some(win) = app.get_webview_window(LABEL) else { return };
    let visible = win.is_visible().unwrap_or(false);
    USER_HIDDEN.store(visible, std::sync::atomic::Ordering::Relaxed);
    if visible {
        let _ = win.hide();
    } else {
        place(&win);
        let _ = win.show();
    }
}

/// Top-right corner of the primary monitor's work area (excludes the taskbar).
fn place(win: &WebviewWindow) {
    let Ok(Some(m)) = win.primary_monitor() else { return };
    let Ok(size) = win.outer_size() else { return };
    let area = m.work_area();
    let margin = (MARGIN * m.scale_factor()).round() as i32;
    let x = area.position.x + area.size.width as i32 - size.width as i32 - margin;
    let y = area.position.y + margin;
    let _ = win.set_position(PhysicalPosition::new(x, y));
}
