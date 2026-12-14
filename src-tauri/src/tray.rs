use std::time::Duration;

use tauri::menu::{CheckMenuItem, IsMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager, Wry};

use crate::state::AppState;
use crate::window_manager;

/// Opacity steps offered in the menu, in percent.
const OPACITY_STEPS: [u32; 6] = [100, 90, 80, 70, 60, 50];

/// Items whose check marks follow the settings.
struct TrayMenu {
    lock: CheckMenuItem<Wry>,
    calendar_opacity: Vec<(u32, CheckMenuItem<Wry>)>,
}

/// Menu bar (macOS) / notification area (Windows) icon and menu.
/// Menu clicks arrive in `on_menu_event`.
pub fn init(app: &AppHandle) -> tauri::Result<()> {
    let (locked, calendar_opacity) = {
        let state = app.state::<AppState>();
        let settings = state.settings.lock().unwrap();
        (settings.locked, settings.calendar.opacity)
    };
    let lock = CheckMenuItem::with_id(app, "tray:lock", "鎖定位置", true, locked, None::<&str>)?;
    let steps = OPACITY_STEPS
        .iter()
        .map(|&p| {
            let label = if p == 100 { "100%（不透明）".to_string() } else { format!("{p}%") };
            let checked = percent(calendar_opacity) == p;
            Ok((p, CheckMenuItem::with_id(app, format!("tray:cal-opacity:{p}"), label, true, checked, None::<&str>)?))
        })
        .collect::<tauri::Result<Vec<_>>>()?;
    let step_items: Vec<&dyn IsMenuItem<Wry>> = steps.iter().map(|(_, item)| item as &dyn IsMenuItem<Wry>).collect();
    let calendar_menu = Submenu::with_id_and_items(app, "tray:cal-opacity", "日曆背景不透明度", true, &step_items)?;
    let menu = Menu::with_items(
        app,
        &[
            &MenuItem::with_id(app, "tray:new-note", "新增便條", true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &lock,
            &calendar_menu,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "tray:quit", "結束 DeskPebble", true, None::<&str>)?,
        ],
    )?;
    app.manage(TrayMenu { lock, calendar_opacity: steps });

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
        other if other.starts_with("tray:cal-opacity:") => {
            if let Ok(p) = other["tray:cal-opacity:".len()..].parse::<u32>() {
                window_manager::set_calendar_opacity(app, f64::from(p) / 100.0);
            }
        }
        other if other.starts_with("note:") => crate::commands::on_note_menu(app, other),
        _ => {}
    }
}

pub fn show_locked(app: &AppHandle, locked: bool) {
    if let Some(menu) = app.try_state::<TrayMenu>() {
        let _ = menu.lock.set_checked(locked);
    }
}

/// Exactly one opacity step is checked: the current one.
pub fn show_calendar_opacity(app: &AppHandle, opacity: f64) {
    if let Some(menu) = app.try_state::<TrayMenu>() {
        for (p, item) in &menu.calendar_opacity {
            let _ = item.set_checked(*p == percent(opacity));
        }
    }
}

fn percent(opacity: f64) -> u32 {
    (opacity * 100.0).round() as u32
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
