use std::time::Duration;

use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager, Wry};

use crate::state::AppState;
use crate::window_manager;

/// Keeps the "lock" item so its check mark can follow the lock state.
struct TrayMenu {
    lock: CheckMenuItem<Wry>,
}

/// Menu bar (macOS) / notification area (Windows) icon and menu.
/// Menu clicks arrive in `on_menu_event`.
pub fn init(app: &AppHandle) -> tauri::Result<()> {
    let locked = app.state::<AppState>().settings.lock().unwrap().locked;
    let lock = CheckMenuItem::with_id(app, "tray:lock", "鎖定位置", true, locked, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[
            &MenuItem::with_id(app, "tray:new-note", "新增便條", true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &lock,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "tray:quit", "結束 DeskPebble", true, None::<&str>)?,
        ],
    )?;
    app.manage(TrayMenu { lock });

    let mut builder =
        TrayIconBuilder::with_id("main").tooltip("DeskPebble").menu(&menu).show_menu_on_left_click(true);
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}

/// Every menu click (tray and note menus) comes here.
pub fn on_menu_event(app: &AppHandle, id: &str) {
    match id {
        "tray:new-note" => {
            let app = app.clone();
            // Off the event loop: building a window waits for the main thread.
            std::thread::spawn(move || {
                if let Err(err) = window_manager::create_note(&app) {
                    eprintln!("DeskPebble: cannot create a note: {err}");
                }
            });
        }
        "tray:lock" => {
            let locked = app.state::<AppState>().settings.lock().unwrap().locked;
            window_manager::set_locked(app, !locked);
        }
        "tray:quit" => quit(app),
        other if other.starts_with("note:") => crate::commands::on_note_menu(app, other),
        _ => {}
    }
}

pub fn show_locked(app: &AppHandle, locked: bool) {
    if let Some(menu) = app.try_state::<TrayMenu>() {
        let _ = menu.lock.set_checked(locked);
    }
}

/// Asks the notes to save what was typed in the last half second, gives
/// them up to 0.3 s, then quits.
fn quit(app: &AppHandle) {
    let _ = app.emit("flush", ());
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        app.exit(0);
    });
}
