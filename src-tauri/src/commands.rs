//! Commands the pages call with `invoke`.

use serde::Serialize;
use tauri::menu::{CheckMenuItem, IsMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};

use crate::applog::{self, log_error};
use crate::holidays::{self, Holiday};
use crate::model::{self, Event, EventInput, Settings};
use crate::state::AppState;
use crate::occurrences::{self, Occurrence};
use crate::transfer::{self, Found, How};
use crate::{popups, window_manager};

type Result<T> = std::result::Result<T, String>;

#[tauri::command]
pub fn get_settings(state: State<AppState>) -> Settings {
    state.settings.lock().unwrap().clone()
}

#[tauri::command]
pub fn set_locked(app: AppHandle, locked: bool) {
    window_manager::set_locked(&app, locked);
}

/// The calendar's right-click menu: the tray menu (see `tray.rs`).
#[tauri::command]
pub fn show_calendar_menu(app: AppHandle, window: WebviewWindow) -> Result<()> {
    crate::tray::show_calendar_menu(&app, &window).map_err(|e| e.to_string())
}

/// Page errors (see `src/shared/errors.ts`) go to the log file.
#[tauri::command]
pub fn report_error(window: WebviewWindow, message: String) {
    applog::write(window.label(), &message);
}

// ---------------------------------------------------------------- events

/// What shows from `from` to `to` (inclusive, `YYYY-MM-DD`), by date and
/// time, each with the dates of that showing.
#[tauri::command]
pub fn list_events(state: State<AppState>, from: String, to: String) -> Vec<Occurrence> {
    occurrences::between(&state.events.lock().unwrap().events, &from, &to)
}

/// The public holidays from `from` to `to` (inclusive), by date.
#[tauri::command]
pub fn list_holidays(state: State<AppState>, from: String, to: String) -> Vec<Holiday> {
    let show = state.settings.lock().unwrap().holidays;
    holidays::between(&state.holidays.lock().unwrap(), show, &from, &to)
}

/// The calendar's page has loaded, or a new day has begun.
#[tauri::command]
pub fn day_started(app: AppHandle) {
    holidays::day_started(&app);
}

/// Every event once, in the order of the overview.
#[tauri::command]
pub fn list_all_events(state: State<AppState>) -> Vec<Event> {
    occurrences::overview(&state.events.lock().unwrap().events)
}

/// After saving, a toast in the middle of the calling window.
/// `async` so a first toast can build the popup window (see `create_note`).
#[tauri::command]
pub async fn save_event(
    app: AppHandle,
    window: WebviewWindow,
    state: State<'_, AppState>,
    event: EventInput,
) -> Result<Event> {
    let input = event.validated()?;
    let toast = if input.id.is_some() { "已儲存變更" } else { "已新增事件" };
    let now = model::now_iso();
    let saved = state.try_update(&state.events, |file| {
        if let Some(id) = &input.id {
            let existing = file.events.iter_mut().find(|e| &e.id == id).ok_or("找不到這個事件")?;
            existing.date = input.date;
            existing.end_date = input.end_date;
            existing.repeat = input.repeat;
            existing.time = input.time;
            existing.title = input.title;
            existing.note = input.note;
            existing.category = input.category;
            existing.updated_at = now;
            Ok::<Event, String>(existing.clone())
        } else {
            let created = Event {
                id: model::new_id(),
                date: input.date,
                end_date: input.end_date,
                repeat: input.repeat,
                time: input.time,
                title: input.title,
                note: input.note,
                category: input.category,
                notify: true,
                created_at: now.clone(),
                updated_at: now,
            };
            file.events.push(created.clone());
            Ok(created)
        }
    })?;
    let _ = app.emit("events-changed", ());
    show_toast(&app, &window, toast);
    Ok(saved)
}

/// After deleting, a toast in the middle of the calling window.
#[tauri::command]
pub async fn delete_event(app: AppHandle, window: WebviewWindow, state: State<'_, AppState>, id: String) -> Result<()> {
    let deleted = state.events.lock().unwrap().events.iter().any(|e| e.id == id);
    if deleted {
        state.try_update(&state.events, |file| {
            file.events.retain(|e| e.id != id);
            Ok(())
        })?;
    }
    let _ = app.emit("events-changed", ());
    if deleted {
        show_toast(&app, &window, "已刪除事件");
    }
    Ok(())
}

/// A toast is only a confirmation: if it cannot show, the change still
/// counts, so the error goes to the log only.
fn show_toast(app: &AppHandle, window: &WebviewWindow, text: &str) {
    if let Err(err) = popups::show_toast(app, window, text) {
        log_error!("cannot show the toast: {err}");
    }
}

/// Opens the editor on `date`, with event `id` in the form if given.
/// `async`: the first call builds the editor window (see `create_note`).
#[tauri::command]
pub async fn open_editor(app: AppHandle, date: String, id: Option<String>) -> Result<()> {
    if !model::is_date(&date) {
        return Err(format!("日期格式不正確：{date}"));
    }
    popups::open_editor(&app, date, id).map_err(|e| e.to_string())
}

/// What the editor should show, for its page once it has loaded.
#[tauri::command]
pub fn editor_target(app: AppHandle) -> Option<popups::EditorTarget> {
    popups::editor_target(&app)
}

/// The editor's page now shows `date`: it goes in the window's title.
#[tauri::command]
pub fn editor_shows(app: AppHandle, date: String) -> Result<()> {
    popups::editor_shows(&app, &date).map_err(|e| e.to_string())
}

/// `async`: the first call builds the popup window.
#[tauri::command]
pub async fn show_tooltip(app: AppHandle, date: String, cell: popups::CellRect) -> Result<()> {
    popups::show_tooltip(&app, &date, cell).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn tooltip_ready(app: AppHandle) -> Option<popups::PopupContent> {
    popups::tooltip_ready(&app)
}

#[tauri::command]
pub fn place_tooltip(app: AppHandle, seq: u64, width: f64, height: f64) -> Result<()> {
    popups::place_tooltip(&app, seq, width, height).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn hide_tooltip(app: AppHandle) {
    popups::hide_hover(&app);
}

/// The toast's page has faded it out.
#[tauri::command]
pub fn toast_done(app: AppHandle, seq: u64) {
    popups::toast_done(&app, seq);
}

// ---------------------------------------------------------------- export and import
// `async`: these wait for a dialog, work out a key or build windows, none of
// which the main thread may do.

/// False if the user went back from choosing a place.
#[tauri::command]
pub async fn export_data(app: AppHandle, window: WebviewWindow, password: String) -> Result<bool> {
    let saved = transfer::export(&app, &window, &password)?;
    if saved {
        show_toast(&app, &window, "已匯出");
    }
    Ok(saved)
}

/// The name of the file the user chose, or none.
#[tauri::command]
pub async fn choose_import(app: AppHandle, window: WebviewWindow) -> Result<Option<String>> {
    transfer::choose_import(&app, &window)
}

#[tauri::command]
pub async fn open_import(app: AppHandle, password: String) -> Result<Found> {
    transfer::open_import(&app, &password)
}

#[tauri::command]
pub async fn run_import(app: AppHandle, window: WebviewWindow, how: How) -> Result<()> {
    transfer::run_import(&app, how)?;
    // Not on a new note's window.
    let _ = window.set_focus();
    show_toast(&app, &window, "已匯入");
    Ok(())
}

/// The user went back from an import.
#[tauri::command]
pub fn forget_import(app: AppHandle) {
    transfer::forget_import(&app);
}

/// When the last import was (UTC), if it can be undone.
#[tauri::command]
pub async fn last_import(state: State<'_, AppState>) -> Result<Option<String>> {
    Ok(transfer::last_import(&state))
}

#[tauri::command]
pub async fn undo_import(app: AppHandle, window: WebviewWindow) -> Result<()> {
    transfer::undo_import(&app)?;
    let _ = window.set_focus();
    show_toast(&app, &window, "已復原");
    Ok(())
}

// ---------------------------------------------------------------- notes

#[derive(Serialize)]
pub struct NoteView {
    content: String,
    color: String,
}

#[tauri::command]
pub fn get_note(state: State<AppState>, id: String) -> Result<NoteView> {
    let notes = state.notes.lock().unwrap();
    let note = notes.notes.iter().find(|n| n.id == id).ok_or("找不到這張便條")?;
    Ok(NoteView { content: note.content.clone(), color: note.color.clone() })
}

#[tauri::command]
pub fn save_note_content(state: State<AppState>, id: String, content: String) -> Result<()> {
    if content.chars().count() > model::MAX_NOTE_CHARS {
        return Err("超過 100,000 字，新的內容沒有儲存".into());
    }
    state.try_update(&state.notes, |file| {
        let note = file.notes.iter_mut().find(|n| n.id == id).ok_or("找不到這張便條")?;
        if note.content != content {
            note.content = content;
            note.updated_at = model::now_iso();
        }
        Ok(())
    })
}

/// Opens a link of a note in the default browser (or mail app).
#[tauri::command]
pub fn open_link(app: AppHandle, url: String) -> Result<()> {
    use tauri_plugin_opener::OpenerExt;
    if !model::is_safe_link(&url) {
        return Err(format!("不開啟這種連結：{url}"));
    }
    app.opener().open_url(url, None::<&str>).map_err(|e| e.to_string())
}

/// Sets a note's paper colour (from the note menu).
fn set_note_color(app: &AppHandle, id: &str, color: &str) -> Result<()> {
    if !model::is_note_color(color) {
        return Err(format!("沒有這個紙色：{color}"));
    }
    let state = app.state::<AppState>();
    state.update(&state.notes, |file| {
        let note = file.notes.iter_mut().find(|n| n.id == id).ok_or("找不到這張便條")?;
        note.color = color.to_string();
        note.updated_at = model::now_iso();
        Ok::<(), String>(())
    })?;
    let _ = app.emit_to(window_manager::note_label(id), "note-color", color);
    Ok(())
}

/// `async` so the window is built off the main thread (a synchronous
/// command that builds a window deadlocks on Windows).
#[tauri::command]
pub async fn create_note(app: AppHandle) -> Result<()> {
    window_manager::create_note(&app).map_err(|e| e.to_string())
}

/// The note's right-click menu (native).
/// `in_link`: the caret or selection is in a link, so "remove link" is
/// offered.
#[tauri::command]
pub fn show_note_menu(app: AppHandle, window: WebviewWindow, id: String, in_link: bool) -> Result<()> {
    let color = {
        let state = app.state::<AppState>();
        let notes = state.notes.lock().unwrap();
        notes.notes.iter().find(|n| n.id == id).map(|n| n.color.clone()).unwrap_or_default()
    };
    let menu = (|| {
        let colors = model::NOTE_COLORS
            .iter()
            .zip(COLOR_NAMES)
            .map(|(c, name)| CheckMenuItem::with_id(&app, format!("note:color:{id}:{c}"), name, true, *c == color, None::<&str>))
            .collect::<tauri::Result<Vec<_>>>()?;
        let color_items: Vec<&dyn IsMenuItem<_>> = colors.iter().map(|c| c as &dyn IsMenuItem<_>).collect();
        let menu = Menu::with_items(
            &app,
            &[
                &MenuItem::with_id(&app, format!("note:bold:{id}"), "粗體", true, Some("CmdOrCtrl+B"))?,
                &MenuItem::with_id(&app, format!("note:link:{id}"), "設定連結…", true, Some("CmdOrCtrl+K"))?,
            ],
        )?;
        if in_link {
            menu.append(&MenuItem::with_id(&app, format!("note:unlink:{id}"), "移除連結", true, None::<&str>)?)?;
        }
        menu.append_items(&[
            &PredefinedMenuItem::separator(&app)?,
            &Submenu::with_items(&app, "紙張顏色", true, &color_items)?,
            &PredefinedMenuItem::separator(&app)?,
            &MenuItem::with_id(&app, "note:new", "新增便條", true, None::<&str>)?,
            &MenuItem::with_id(&app, format!("note:delete:{id}"), "刪除便條…", true, None::<&str>)?,
        ])?;
        Ok::<_, tauri::Error>(menu)
    })()
    .map_err(|e| e.to_string())?;
    window.popup_menu(&menu).map_err(|e| e.to_string())
}

/// Menu names of `model::NOTE_COLORS`, in the same order.
const COLOR_NAMES: [&str; 8] = ["黃", "綠", "粉紅", "紫", "藍", "橘", "灰", "深灰"];

/// Handles the items of the note menu (see `show_note_menu`).
pub fn on_note_menu(app: &AppHandle, id: &str) {
    // Formatting is done by the page, on its own selection.
    for command in ["bold", "link", "unlink"] {
        if let Some(note_id) = id.strip_prefix(&format!("note:{command}:")) {
            let _ = app.emit_to(window_manager::note_label(note_id), "note-command", command);
            return;
        }
    }
    if let Some((note_id, color)) = id.strip_prefix("note:color:").and_then(|rest| rest.split_once(':')) {
        if let Err(err) = set_note_color(app, note_id, color) {
            log_error!("{err}");
        }
        return;
    }
    if id == "note:new" {
        let app = app.clone();
        std::thread::spawn(move || {
            if let Err(err) = window_manager::create_note(&app) {
                log_error!("cannot create a note: {err}");
            }
        });
    } else if let Some(note_id) = id.strip_prefix("note:delete:") {
        confirm_delete_note(app, note_id.to_string());
    }
}

/// An empty note goes at once; one with text asks first.
fn confirm_delete_note(app: &AppHandle, id: String) {
    use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};

    let empty = {
        let state = app.state::<AppState>();
        let notes = state.notes.lock().unwrap();
        notes.notes.iter().find(|n| n.id == id).is_none_or(|n| n.content.trim().is_empty())
    };
    if empty {
        window_manager::delete_note(app, &id);
        return;
    }
    let handle = app.clone();
    app.dialog()
        .message("確定要刪除這張便條嗎？刪除後無法復原。")
        .title("刪除便條")
        .kind(MessageDialogKind::Warning)
        .buttons(MessageDialogButtons::OkCancelCustom("刪除".into(), "取消".into()))
        .show(move |confirmed| {
            if confirmed {
                window_manager::delete_note(&handle, &id);
            }
        });
}
