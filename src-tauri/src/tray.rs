use std::sync::atomic::{AtomicBool, Ordering};

use tauri::menu::{CheckMenuItem, IsMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager, WebviewWindow, Wry};

use tauri_plugin_autostart::ManagerExt;

use crate::applog::log_error;
use crate::model::HolidaySettings;
use crate::state::AppState;
use crate::{desktop, holidays, model, popups, window_manager};

/// Opacity steps offered in the menu, in percent.
const OPACITY_STEPS: [u32; 6] = [100, 90, 80, 70, 60, 50];

/// Which background an opacity submenu sets.
#[derive(Clone, Copy, PartialEq)]
pub enum Opacity {
    Calendar,
    Notes,
}

impl Opacity {
    fn id_prefix(self) -> &'static str {
        match self {
            Opacity::Calendar => "tray:cal-opacity:",
            Opacity::Notes => "tray:note-opacity:",
        }
    }
}

type Steps = Vec<(u32, CheckMenuItem<Wry>)>;

/// Items whose check marks or text follow the app's state.
struct TrayMenu {
    lock: CheckMenuItem<Wry>,
    hidden: MenuItem<Wry>,
    autostart: CheckMenuItem<Wry>,
    calendar_opacity: Steps,
    note_opacity: Steps,
    holidays: HolidayItems,
}

struct HolidayItems {
    taiwan: CheckMenuItem<Wry>,
    japan: CheckMenuItem<Wry>,
    update: MenuItem<Wry>,
}

/// "日曆背景不透明度 ▸ 100%（不透明） 90% … 50%"
fn opacity_menu(app: &AppHandle, which: Opacity, label: &str, current: f64) -> tauri::Result<(Submenu<Wry>, Steps)> {
    let steps = OPACITY_STEPS
        .iter()
        .map(|&p| {
            let text = if p == 100 { "100%（不透明）".to_string() } else { format!("{p}%") };
            let id = format!("{}{p}", which.id_prefix());
            Ok((p, CheckMenuItem::with_id(app, id, text, true, percent(current) == p, None::<&str>)?))
        })
        .collect::<tauri::Result<Steps>>()?;
    let items: Vec<&dyn IsMenuItem<Wry>> = steps.iter().map(|(_, item)| item as &dyn IsMenuItem<Wry>).collect();
    let menu = Submenu::with_items(app, label, true, &items)?;
    Ok((menu, steps))
}

/// "國定假日 ▸ ✓ 台灣  ✓ 日本 ── 立即更新"
fn holiday_menu(app: &AppHandle, show: HolidaySettings) -> tauri::Result<(Submenu<Wry>, HolidayItems)> {
    let (text, enabled) = update_text();
    let items = HolidayItems {
        taiwan: CheckMenuItem::with_id(app, "tray:holidays:taiwan", "台灣", true, show.taiwan, None::<&str>)?,
        japan: CheckMenuItem::with_id(app, "tray:holidays:japan", "日本", true, show.japan, None::<&str>)?,
        update: MenuItem::with_id(app, "tray:holidays:update", text, enabled, None::<&str>)?,
    };
    let menu = Submenu::with_items(
        app,
        "國定假日",
        true,
        &[&items.taiwan, &items.japan, &PredefinedMenuItem::separator(app)?, &items.update],
    )?;
    Ok((menu, items))
}

/// Text of the update item, and whether it can be chosen: not while an
/// update runs.
fn update_text() -> (&'static str, bool) {
    if holidays::is_updating() { ("更新中…", false) } else { ("立即更新", true) }
}

/// Menu bar (macOS) / notification area (Windows) icon and menu.
/// Menu clicks arrive in `on_menu_event`.
pub fn init(app: &AppHandle) -> tauri::Result<()> {
    let (menu, items) = build_menu(app, true)?;
    app.manage(items);

    let mut builder =
        TrayIconBuilder::with_id("main").tooltip("DeskPebble").menu(&menu).show_menu_on_left_click(true);
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}

/// Right-clicking the calendar shows the same menu, without "About". It is
/// built anew each time, so its check marks show the current state; its
/// items have the tray's ids, so a click does exactly what the tray item does.
pub fn show_calendar_menu(app: &AppHandle, calendar: &WebviewWindow) -> tauri::Result<()> {
    let (menu, _) = build_menu(app, false)?;
    calendar.popup_menu(&menu)
}

/// The tray menu, with its items set from the current state. Only the tray
/// icon's own menu has "About".
fn build_menu(app: &AppHandle, with_about: bool) -> tauri::Result<(Menu<Wry>, TrayMenu)> {
    let (locked, calendar_opacity, note_opacity, show_holidays) = {
        let state = app.state::<AppState>();
        let settings = state.settings.lock().unwrap();
        (settings.locked, settings.calendar.opacity, settings.note_opacity, settings.holidays)
    };
    let lock = CheckMenuItem::with_id(app, "tray:lock", "鎖定位置", true, locked, None::<&str>)?;
    let hidden_text = if window_manager::is_hidden() { "顯示全部" } else { "隱藏全部" };
    let hidden = MenuItem::with_id(app, "tray:hidden", hidden_text, true, None::<&str>)?;
    let autostart_on = app.autolaunch().is_enabled().unwrap_or(false);
    let autostart = CheckMenuItem::with_id(app, "tray:autostart", "開機時啟動", true, autostart_on, None::<&str>)?;
    let (calendar_menu, calendar_steps) = opacity_menu(app, Opacity::Calendar, "日曆背景不透明度", calendar_opacity)?;
    let (note_menu, note_steps) = opacity_menu(app, Opacity::Notes, "便條背景不透明度", note_opacity)?;
    let (holiday_menu, holiday_items) = holiday_menu(app, show_holidays)?;
    let menu = Menu::with_items(
        app,
        &[
            &MenuItem::with_id(app, "tray:new-note", "新增便條", true, None::<&str>)?,
            &MenuItem::with_id(app, "tray:overview", "事件總覽…", true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &lock,
            &hidden,
            &calendar_menu,
            &note_menu,
            &holiday_menu,
            &PredefinedMenuItem::separator(app)?,
        ],
    )?;
    menu.append(&MenuItem::with_id(app, "tray:transfer", "匯出與匯入…", true, None::<&str>)?)?;
    if with_about {
        menu.append(&MenuItem::with_id(app, "tray:about", "About", true, None::<&str>)?)?;
    }
    menu.append_items(&[
        &autostart,
        &MenuItem::with_id(app, "tray:quit", "結束 DeskPebble", true, None::<&str>)?,
    ])?;
    let items = TrayMenu {
        lock,
        hidden,
        autostart,
        calendar_opacity: calendar_steps,
        note_opacity: note_steps,
        holidays: holiday_items,
    };
    Ok((menu, items))
}

/// macOS: the app's own menu. It never shows (no Dock icon, no menu bar),
/// but its shortcuts work in every window. Tauri's default one would quit
/// without saving the last half second of typing (Cmd+Q) and hide the
/// windows without the tray menu knowing (Cmd+H).
#[cfg(target_os = "macos")]
pub fn app_menu(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    Menu::with_items(
        app,
        &[
            &Submenu::with_items(
                app,
                "DeskPebble",
                true,
                &[&MenuItem::with_id(app, "tray:quit", "結束 DeskPebble", true, Some("CmdOrCtrl+Q"))?],
            )?,
            &Submenu::with_items(
                app,
                "編輯",
                true,
                &[
                    &PredefinedMenuItem::undo(app, None)?,
                    &PredefinedMenuItem::redo(app, None)?,
                    &PredefinedMenuItem::separator(app)?,
                    &PredefinedMenuItem::cut(app, None)?,
                    &PredefinedMenuItem::copy(app, None)?,
                    &PredefinedMenuItem::paste(app, None)?,
                    &PredefinedMenuItem::select_all(app, None)?,
                ],
            )?,
            &Submenu::with_items(app, "視窗", true, &[&PredefinedMenuItem::close_window(app, None)?])?,
        ],
    )
}

/// Every menu click (tray and note menus) comes here.
pub fn on_menu_event(app: &AppHandle, id: &str) {
    match id {
        "tray:new-note" => {
            let app = app.clone();
            // Off the event loop: building a window waits for the main thread.
            std::thread::spawn(move || {
                if let Err(err) = window_manager::create_note(&app) {
                    log_error!("cannot create a note: {err}");
                }
            });
        }
        "tray:overview" => {
            let app = app.clone();
            std::thread::spawn(move || {
                if let Err(err) = popups::open_overview(&app) {
                    log_error!("cannot open the event overview: {err}");
                }
            });
        }
        "tray:transfer" => {
            let app = app.clone();
            std::thread::spawn(move || {
                if let Err(err) = popups::open_transfer(&app) {
                    log_error!("cannot open export and import: {err}");
                }
            });
        }
        "tray:lock" => {
            let locked = app.state::<AppState>().settings.lock().unwrap().locked;
            window_manager::set_locked(app, !locked);
        }
        "tray:hidden" => window_manager::set_hidden(app, !window_manager::is_hidden()),
        "tray:holidays:taiwan" => switch_holidays(app, |show| show.taiwan = !show.taiwan),
        "tray:holidays:japan" => switch_holidays(app, |show| show.japan = !show.japan),
        "tray:holidays:update" => holidays::update(app, holidays::Why::UserAsked),
        "tray:about" => show_about(app),
        "tray:autostart" => toggle_autostart(app),
        "tray:quit" => quit(app),
        other if other.starts_with("tray:") => {
            for which in [Opacity::Calendar, Opacity::Notes] {
                if let Some(Ok(p)) = other.strip_prefix(which.id_prefix()).map(str::parse::<u32>) {
                    window_manager::set_opacity(app, which, f64::from(p) / 100.0);
                }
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

/// The item reads "隱藏全部" while the windows show, "顯示全部" while hidden.
pub fn show_hidden(app: &AppHandle, hidden: bool) {
    if let Some(menu) = app.try_state::<TrayMenu>() {
        let _ = menu.hidden.set_text(if hidden { "顯示全部" } else { "隱藏全部" });
    }
}

/// Shows or hides the holidays of a country.
fn switch_holidays(app: &AppHandle, change: impl FnOnce(&mut HolidaySettings)) {
    let state = app.state::<AppState>();
    let show = state.update(&state.settings, |settings| {
        change(&mut settings.holidays);
        settings.holidays
    });
    show_holidays(app, show);
}

/// Shows the holidays of the countries that the settings have switched on.
pub fn show_holidays(app: &AppHandle, show: HolidaySettings) {
    if let Some(menu) = app.try_state::<TrayMenu>() {
        let _ = menu.holidays.taiwan.set_checked(show.taiwan);
        let _ = menu.holidays.japan.set_checked(show.japan);
    }
    let _ = app.emit("holidays-changed", ());
}

/// The update item reads "更新中…" and cannot be chosen while an update runs.
pub fn show_holiday_update(app: &AppHandle) {
    if let Some(menu) = app.try_state::<TrayMenu>() {
        let (text, enabled) = update_text();
        let _ = menu.holidays.update.set_text(text);
        let _ = menu.holidays.update.set_enabled(enabled);
    }
}

/// "About": the app's icon, name, version and build date, in a system dialog.
/// While it is open, choosing "About" again does nothing.
fn show_about(app: &AppHandle) {
    static OPEN: AtomicBool = AtomicBool::new(false);
    if OPEN.swap(true, Ordering::Relaxed) {
        return;
    }
    let app = app.clone();
    // Off the event loop: the dialog waits until it is closed.
    std::thread::spawn(move || {
        let info = app.package_info();
        let message = format!("版本：{}\n編譯日期：{}", info.version, model::build_date());
        desktop::show_info(&app, &info.name, &message);
        OPEN.store(false, Ordering::Relaxed);
    });
}

/// Start at login: a Launch Agent on macOS, the Run registry key on
/// Windows. It starts the copy of DeskPebble that turned it on.
fn toggle_autostart(app: &AppHandle) {
    let launcher = app.autolaunch();
    let on = launcher.is_enabled().unwrap_or(false);
    if let Err(err) = if on { launcher.disable() } else { launcher.enable() } {
        log_error!("cannot change start at login: {err}");
    }
    if let Some(menu) = app.try_state::<TrayMenu>() {
        let _ = menu.autostart.set_checked(launcher.is_enabled().unwrap_or(false));
    }
}

/// Exactly one opacity step is checked: the current one.
pub fn show_opacity(app: &AppHandle, which: Opacity, opacity: f64) {
    if let Some(menu) = app.try_state::<TrayMenu>() {
        let steps = if which == Opacity::Calendar { &menu.calendar_opacity } else { &menu.note_opacity };
        for (p, item) in steps {
            let _ = item.set_checked(*p == percent(opacity));
        }
    }
}

fn percent(opacity: f64) -> u32 {
    (opacity * 100.0).round() as u32
}

/// Lets the notes save, then quits.
pub fn quit(app: &AppHandle) {
    window_manager::set_quitting();
    let app = app.clone();
    std::thread::spawn(move || {
        window_manager::flush_notes(&app);
        app.exit(0);
    });
}
