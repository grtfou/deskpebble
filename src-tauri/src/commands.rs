//! Commands the pages call with `invoke`.

use serde::Serialize;
use tauri::menu::{CheckMenuItem, IsMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};

use crate::model::{self, Event, EventInput, Settings};
use crate::state::AppState;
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

/// Page errors (see `src/shared/errors.ts`) go to a small log file.
#[tauri::command]
pub fn report_error(app: AppHandle, window: WebviewWindow, message: String) {
    use std::io::Write;
    let Ok(dir) = app.path().app_log_dir() else { return };
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("deskpebble.log");
    // Start over past 256 KB, so the log never grows without bound.
    let append = std::fs::metadata(&path).map(|m| m.len() < 256 * 1024).unwrap_or(false);
    let file = std::fs::OpenOptions::new().create(true).write(true).append(append).truncate(!append).open(&path);
    if let Ok(mut file) = file {
        let _ = writeln!(file, "{} [{}] {}", model::now_iso(), window.label(), message);
    }
}

// ---------------------------------------------------------------- events

/// Events from `from` to `to` (inclusive, `YYYY-MM-DD`), by date and time.
#[tauri::command]
pub fn list_events(state: State<AppState>, from: String, to: String) -> Vec<Event> {
    let mut list: Vec<Event> = state
        .events
        .lock()
        .unwrap()
        .events
        .iter()
        .filter(|e| e.date.as_str() >= from.as_str() && e.date.as_str() <= to.as_str())
        .cloned()
        .collect();
    // All-day events (no time) first, then by time.
    list.sort_by(|a, b| (&a.date, &a.time).cmp(&(&b.date, &b.time)));
    list
}

#[tauri::command]
pub fn save_event(app: AppHandle, state: State<AppState>, event: EventInput) -> Result<Event> {
    let input = event.validated()?;
    let now = model::now_iso();
    let saved = state.update(&state.events, |file| {
        if let Some(id) = &input.id {
            let existing = file.events.iter_mut().find(|e| &e.id == id).ok_or("找不到這個事件")?;
            existing.date = input.date;
            existing.time = input.time;
            existing.title = input.title;
            existing.note = input.note;
            existing.updated_at = now;
            Ok::<Event, String>(existing.clone())
        } else {
            let created = Event {
                id: model::new_id(),
                date: input.date,
                time: input.time,
                title: input.title,
                note: input.note,
                created_at: now.clone(),
                updated_at: now,
            };
            file.events.push(created.clone());
            Ok(created)
        }
    })?;
    let _ = app.emit("events-changed", ());
    Ok(saved)
}

#[tauri::command]
pub fn delete_event(app: AppHandle, state: State<AppState>, id: String) {
    state.update(&state.events, |file| file.events.retain(|e| e.id != id));
    let _ = app.emit("events-changed", ());
}

/// `async`: the first call builds the editor window (see `create_note`).
#[tauri::command]
pub async fn open_editor(app: AppHandle, date: String) -> Result<()> {
    if !model::is_date(&date) {
        return Err(format!("日期格式不正確：{date}"));
    }
    popups::open_editor(&app, &date).map_err(|e| e.to_string())
}

/// `async`: the first call builds the popup window.
#[tauri::command]
pub async fn show_tooltip(app: AppHandle, date: String, cell: popups::CellRect) -> Result<()> {
    popups::show_tooltip(&app, &date, cell).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn tooltip_ready(app: AppHandle) -> Option<popups::TooltipContent> {
    popups::tooltip_ready(&app)
}

#[tauri::command]
pub fn place_tooltip(app: AppHandle, seq: u64, width: f64, height: f64) -> Result<()> {
    popups::place_tooltip(&app, seq, width, height).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn hide_tooltip(app: AppHandle) {
    popups::hide_tooltip(&app);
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
        return Err(format!("便條最多 {} 個字", model::MAX_NOTE_CHARS));
    }
    state.update(&state.notes, |file| {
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
            eprintln!("DeskPebble: {err}");
        }
        return;
    }
    if id == "note:new" {
        let app = app.clone();
        std::thread::spawn(move || {
            if let Err(err) = window_manager::create_note(&app) {
                eprintln!("DeskPebble: cannot create a note: {err}");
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
