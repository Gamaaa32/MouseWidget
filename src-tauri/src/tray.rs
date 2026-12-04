use mouse_glass::Snapshot;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};
use tauri_plugin_autostart::ManagerExt;

const TRAY_ID: &str = "main";

pub fn build(app: &AppHandle) -> tauri::Result<()> {
    let autostart_on = app.autolaunch().is_enabled().unwrap_or(false);

    let refresh = MenuItem::with_id(app, "refresh", "Refresh now", true, None::<&str>)?;
    let config = MenuItem::with_id(app, "config", "Open mice.json", true, None::<&str>)?;
    let reset = MenuItem::with_id(app, "reset", "Reset config to default", true, None::<&str>)?;
    let auto = CheckMenuItem::with_id(app, "autostart", "Start with Windows", true, autostart_on, None::<&str>)?;
    let sep = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&refresh, &config, &reset, &auto, &sep, &quit])?;

    let auto_item = auto.clone();
    let icon = app
        .default_window_icon()
        .cloned()
        .expect("bundle icon missing (src-tauri/icons)");

    TrayIconBuilder::with_id(TRAY_ID)
        .icon(icon)
        .tooltip("MouseGlass")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(move |app, e| match e.id().as_ref() {
            "refresh" => {
                let a = app.clone();
                std::thread::spawn(move || {
                    crate::poller::poll_now(&a);
                });
            }
            "config" => open_config(app),
            "reset" => {
                if let Err(e) = app.state::<crate::poller::Shared>().reset_config() {
                    eprintln!("reset config: {e}");
                }
                let a = app.clone();
                std::thread::spawn(move || {
                    crate::poller::poll_now(&a);
                });
            }
            "autostart" => {
                let al = app.autolaunch();
                let on = al.is_enabled().unwrap_or(false);
                let _ = if on { al.disable() } else { al.enable() };
                let _ = auto_item.set_checked(al.is_enabled().unwrap_or(!on));
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, ev| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = ev
            {
                crate::widget::toggle(tray.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}

pub fn open_config(app: &AppHandle) {
    let path = app.state::<crate::poller::Shared>().config_path.clone();
    let _ = std::process::Command::new("explorer")
        .arg(format!("/select,{}", path.display()))
        .spawn();
}

/// Windows tray tooltips are capped at ~127 chars, so keep it to a summary.
pub fn update_tooltip(app: &AppHandle, snap: &Snapshot) {
    let Some(tray) = app.tray_by_id(TRAY_ID) else { return };
    let online = snap.mice.iter().filter(|m| m.state == "online").count();
    let lowest = snap
        .mice
        .iter()
        .filter(|m| m.state == "online" && !m.charging)
        .filter_map(|m| m.battery.map(|b| (b, m.name.as_str())))
        .min_by_key(|(b, _)| *b);
    let mut text = format!("MouseGlass · {online}/{} connected", snap.mice.len());
    if let Some((b, name)) = lowest {
        text.push_str(&format!("\nLowest: {name} {b}%"));
    }
    text.truncate(120);
    let _ = tray.set_tooltip(Some(text));
}
