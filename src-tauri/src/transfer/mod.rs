//! Export and import ("匯出與匯入"): backup and restore, and moving data to
//! another device. The export file is encrypted (`sealed.rs`); what it holds
//! and what an import accepts is in `snapshot.rs`.
//!
//! An import either merges (adds what is missing here, and takes what was
//! changed later) or replaces everything. Before it, the data of now is kept
//! in `before-import.json`, for "復原上次匯入"; that works once.

mod sealed;
mod snapshot;

use std::fs;
use std::path::Path;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};
use tauri_plugin_dialog::DialogExt;

use crate::applog::log_error;
use crate::model;
use crate::state::{AppState, Everything};
use crate::store::write_synced;
use crate::tray::Opacity;
use crate::{popups, tray, window_manager};
pub use snapshot::FoundNote;
use snapshot::{Changes, Flaw, Refused, Snapshot};

const BEFORE_IMPORT: &str = "before-import.json";
const EXTENSION: &str = "dpbackup";
const FILE_KIND: &str = "DeskPebble 匯出檔";
const MIN_PASSWORD_CHARS: usize = 12;

const NOT_AN_EXPORT: &str = "這不是 DeskPebble 的匯出檔案。";
const CANNOT_OPEN: &str = "無法開啟這個檔案。可能是密碼不正確，或是檔案已經損壞。";
const NEWER: &str = "這個檔案來自較新版本的 DeskPebble，請先更新這裡的 DeskPebble。";

/// The import under way in the "匯出與匯入" window; forgotten when it closes.
#[derive(Default)]
pub struct Pending(Mutex<Import>);

#[derive(Default)]
struct Import {
    /// The chosen file, still encrypted.
    file: Vec<u8>,
    /// What it holds, once the password was right.
    found: Option<Snapshot>,
}

pub fn forget_import(app: &AppHandle) {
    *app.state::<Pending>().0.lock().unwrap() = Import::default();
}

// ---------------------------------------------------------------- export

/// Encrypts everything and saves it where the user chooses; false if they
/// went back. Never call it on the main thread: it waits for the dialog.
pub fn export(app: &AppHandle, window: &WebviewWindow, password: &str) -> Result<bool, String> {
    if password.chars().count() < MIN_PASSWORD_CHARS {
        return Err(format!("密碼至少要 {MIN_PASSWORD_CHARS} 個字"));
    }
    window_manager::flush_notes(app);
    let file = export_file(&app.state::<AppState>().everything(), password)?;
    let name = format!("deskpebble-{}.{EXTENSION}", model::today_in_taiwan().replace('-', ""));
    let dialog = app.dialog().file().set_parent(window).set_title("匯出資料").set_file_name(name);
    let Some(path) = dialog.add_filter(FILE_KIND, &[EXTENSION]).blocking_save_file() else { return Ok(false) };
    let path = path.into_path().map_err(|e| e.to_string())?;
    write_checked(&path, &file).map_err(|err| {
        log_error!("cannot write an export: {err}");
        format!("匯出沒有完成，請再匯出一次。（{err}）")
    })?;
    Ok(true)
}

fn export_file(data: &Everything, password: &str) -> Result<Vec<u8>, String> {
    snapshot::check(&data.events.events, data.notes.notes.iter()).map_err(|Flaw { item, why }| {
        if item.is_empty() { format!("{why}，所以沒有匯出。") } else { format!("{item}的{why}，所以沒有匯出。請先修改或刪除它。") }
    })?;
    let plain = snapshot::encode(data, None).map_err(|e| e.to_string())?;
    if plain.len() > sealed::MAX_PLAIN_BYTES {
        return Err("資料太多，超過匯出檔案的上限 20 MB，所以沒有匯出。".into());
    }
    sealed::seal(&plain, password).map_err(|err| {
        log_error!("cannot encrypt an export: {err}");
        format!("無法加密，所以沒有匯出。（{err}）")
    })
}

/// Straight to the file the user chose, not through a temporary one beside
/// it: macOS lets the app write only what was chosen. Half a file must not
/// look like a backup, so it is deleted.
fn write_checked(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let written = write_synced(path, bytes).and_then(|()| fs::read(path)).and_then(|back| {
        if back == bytes { Ok(()) } else { Err(std::io::Error::other("the file is not what was written")) }
    });
    written.inspect_err(|_| {
        let _ = fs::remove_file(path);
    })
}

// ---------------------------------------------------------------- import

/// Lets the user choose a file; its name, or none if they went back.
/// Never call it on the main thread: it waits for the dialog.
pub fn choose_import(app: &AppHandle, window: &WebviewWindow) -> Result<Option<String>, String> {
    let dialog = app.dialog().file().set_parent(window).set_title("匯入資料").add_filter(FILE_KIND, &[EXTENSION]);
    #[cfg(windows)]
    let dialog = dialog.add_filter("所有檔案", &["*"]);
    let Some(path) = dialog.blocking_pick_file() else { return Ok(None) };
    let path = path.into_path().map_err(|e| e.to_string())?;
    let file = read_export(&path)?;
    *app.state::<Pending>().0.lock().unwrap() = Import { file, found: None };
    Ok(Some(path.file_name().unwrap_or_default().to_string_lossy().into_owned()))
}

fn read_export(path: &Path) -> Result<Vec<u8>, String> {
    let cannot_read = |err: std::io::Error| format!("無法讀取這個檔案。（{err}）");
    if fs::metadata(path).map_err(cannot_read)?.len() > sealed::MAX_FILE_BYTES as u64 {
        return Err(NOT_AN_EXPORT.into());
    }
    let file = fs::read(path).map_err(cannot_read)?;
    if sealed::may_be_export(&file) { Ok(file) } else { Err(NOT_AN_EXPORT.into()) }
}

/// What the chosen file holds, for the user to decide.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Found {
    events: usize,
    notes: usize,
    events_here: usize,
    notes_here: usize,
    /// What merging would change; none when there would be too much then.
    merge: Option<Changes>,
}

pub fn open_import(app: &AppHandle, password: &str) -> Result<Found, String> {
    let pending = app.state::<Pending>();
    let mut import = pending.0.lock().unwrap();
    import.found = None;
    let plain = sealed::open(&import.file, password).ok_or(CANNOT_OPEN)?;
    let snapshot = read_snapshot(&plain)?;
    let mut here = app.state::<AppState>().everything();
    let found = Found {
        events: snapshot.events.len(),
        notes: snapshot.notes.len(),
        events_here: here.events.events.len(),
        notes_here: here.notes.notes.len(),
        merge: snapshot::merge(&mut here, &snapshot).ok(),
    };
    import.found = Some(snapshot);
    Ok(found)
}

fn read_snapshot(plain: &[u8]) -> Result<Snapshot, String> {
    snapshot::read(plain).map_err(|refused| match refused {
        Refused::Newer => NEWER.into(),
        Refused::Damaged(why) => {
            log_error!("cannot read an export: {why}");
            CANNOT_OPEN.into()
        }
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum How {
    Merge,
    Replace,
}

/// Imports the opened file. Never call it on the main thread: it builds the
/// windows of new notes.
pub fn run_import(app: &AppHandle, how: How) -> Result<(), String> {
    ready_to_change(app)?;
    let state = app.state::<AppState>();
    let mut found = app.state::<Pending>().0.lock().unwrap().found.take().ok_or("請重新選擇檔案")?;
    place_new_notes(app, &state.everything(), &mut found, how);
    let result = import(&state, &found, how);
    match result {
        Ok((before, after)) => {
            forget_import(app);
            show_changes(app, &before, &after);
            Ok(())
        }
        Err(err) => {
            // Still there for another try.
            app.state::<Pending>().0.lock().unwrap().found = Some(found);
            Err(err)
        }
    }
}

/// An open form would be saved over what is imported, or be lost; and what
/// was just typed in a note must be in the data.
fn ready_to_change(app: &AppHandle) -> Result<(), String> {
    if app.get_webview_window(popups::EDITOR).is_some() {
        return Err("請先關閉事件的編輯視窗，再按一次。".into());
    }
    window_manager::flush_notes(app);
    Ok(())
}

/// Changes the data and keeps the data of now. Returns both.
fn import(state: &AppState, found: &Snapshot, how: How) -> Result<(Everything, Everything), String> {
    let earlier = state.store.read_bytes(BEFORE_IMPORT);
    let mut kept = false;
    let result = state.change_everything(|data| {
        let before = data.clone();
        match how {
            How::Merge => {
                let changes = snapshot::merge(data, found).map_err(|flaw| format!("合併後{}", flaw.why))?;
                if changes.none() {
                    // An undo must stay what it was.
                    return Ok((before.clone(), before));
                }
            }
            How::Replace => snapshot::replace(data, found),
        }
        let copy = snapshot::encode(&before, Some(&model::now_iso())).map_err(|e| e.to_string())?;
        kept = true;
        state.store.write_bytes(BEFORE_IMPORT, &copy).map_err(|err| {
            log_error!("cannot keep the data from before an import: {err}");
            format!("無法保留匯入前的資料，所以沒有匯入。請確認磁碟空間足夠。（{err}）")
        })?;
        Ok((before, data.clone()))
    });
    if result.is_err() && kept {
        // Nothing was imported: there is nothing of it to undo.
        let put_back = match earlier {
            Ok(Some(bytes)) => state.store.write_bytes(BEFORE_IMPORT, &bytes),
            _ => state.store.delete(BEFORE_IMPORT),
        };
        if let Err(err) = put_back {
            log_error!("cannot put back {BEFORE_IMPORT}: {err}");
        }
    }
    result
}

// ---------------------------------------------------------------- undo

/// When the last import was, if it can be undone.
pub fn last_import(state: &AppState) -> Option<String> {
    #[derive(Deserialize)]
    struct Copy {
        at: String,
    }
    let bytes = state.store.read_bytes(BEFORE_IMPORT).ok()??;
    serde_json::from_slice::<Copy>(&bytes).ok().map(|copy| copy.at)
}

/// Brings back the data from before the last import, once. Never call it on
/// the main thread: it builds the windows of notes that come back.
pub fn undo_import(app: &AppHandle) -> Result<(), String> {
    ready_to_change(app)?;
    let state = app.state::<AppState>();
    let mut found = read_before_import(&state)?;
    place_new_notes(app, &state.everything(), &mut found, How::Replace);
    let (before, after) = undo(&state, &found)?;
    show_changes(app, &before, &after);
    Ok(())
}

fn read_before_import(state: &AppState) -> Result<Snapshot, String> {
    let unreadable = |why: String| {
        log_error!("cannot read {BEFORE_IMPORT}: {why}");
        "上次匯入之前的資料無法讀取，所以沒有復原。".to_string()
    };
    let bytes = state.store.read_bytes(BEFORE_IMPORT).map_err(|e| unreadable(e.to_string()))?;
    snapshot::read_own(&bytes.ok_or_else(|| unreadable("no such file".into()))?).map_err(|e| unreadable(format!("{e:?}")))
}

fn undo(state: &AppState, found: &Snapshot) -> Result<(Everything, Everything), String> {
    let result = state.change_everything(|data| {
        let before = data.clone();
        snapshot::replace(data, found);
        Ok((before, data.clone()))
    })?;
    if let Err(err) = state.store.delete(BEFORE_IMPORT) {
        log_error!("cannot delete {BEFORE_IMPORT}: {err}");
    }
    Ok(result)
}

// ---------------------------------------------------------------- windows

/// Finds a place for the notes that are not here yet. Before the data is
/// changed: asking for the screens waits for the main thread, which may be
/// waiting for the data.
fn place_new_notes(app: &AppHandle, here: &Everything, found: &mut Snapshot, how: How) {
    let stays = |id: &str| how == How::Merge || found.notes.iter().any(|f| f.note.id == id);
    let staying: Vec<_> = here.notes.notes.iter().filter(|n| stays(&n.id)).cloned().collect();
    window_manager::place_notes(app, &staying, &mut found.notes);
}

/// Shows the new data in every window and menu.
fn show_changes(app: &AppHandle, before: &Everything, after: &Everything) {
    let (old, new) = (&before.settings, &after.settings);
    if old.calendar.opacity != new.calendar.opacity {
        window_manager::show_opacity(app, Opacity::Calendar, new.calendar.opacity);
    }
    if old.note_opacity != new.note_opacity {
        window_manager::show_opacity(app, Opacity::Notes, new.note_opacity);
    }
    if old.holidays != new.holidays {
        tray::show_holidays(app, new.holidays);
    }
    let _ = app.emit("events-changed", ());
    window_manager::show_notes(app, &before.notes.notes, &after.notes.notes);
}

#[cfg(test)]
mod tests {
    use super::snapshot::tests::{data, event, note, NEW, OLD};
    use super::*;
    use std::path::PathBuf;

    const PASSWORD: &str = "a long enough password";

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("deskpebble-transfer-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    fn state(dir: &Path, now: Everything) -> AppState {
        let state = AppState::load(dir).unwrap();
        let set = state.change_everything(|data| {
            *data = now;
            Ok(())
        });
        set.unwrap();
        state
    }

    fn found(there: &Everything) -> Snapshot {
        snapshot::read(&snapshot::encode(there, None).unwrap()).unwrap()
    }

    fn titles(state: &AppState) -> Vec<String> {
        state.events.lock().unwrap().events.iter().map(|e| e.title.clone()).collect()
    }

    #[test]
    fn an_export_opens_and_a_damaged_item_is_named() {
        let there = data(vec![event("a", "看牙醫", OLD)], vec![note("n", "字", OLD)]);
        let file = export_file(&there, PASSWORD).unwrap();
        assert!(!file.windows(3).any(|w| w == "看".as_bytes()), "nothing readable in the file");
        let plain = sealed::open(&file, PASSWORD).unwrap();
        assert_eq!(read_snapshot(&plain).unwrap(), found(&there));

        let mut odd = there.clone();
        odd.events.events[0].date = "2026-02-30".into();
        assert_eq!(export_file(&odd, PASSWORD).unwrap_err(), "事件「看牙醫」的日期不正確，所以沒有匯出。請先修改或刪除它。");
    }

    #[test]
    fn import_and_undo() {
        let dir = folder("undo");
        let mut now = data(vec![event("a", "mine", OLD)], vec![note("n", "mine", OLD)]);
        now.settings.note_opacity = 0.7;
        let state = state(&dir, now.clone());
        assert_eq!(last_import(&state), None);

        let there = found(&data(vec![event("b", "theirs", OLD)], vec![]));
        let (before, after) = import(&state, &there, How::Replace).unwrap();
        assert_eq!((before.events.events.len(), after.events.events.len()), (1, 1));
        assert_eq!(titles(&state), ["theirs"]);
        assert!(last_import(&state).is_some());
        // It is on disk too.
        assert_eq!(titles(&AppState::load(&dir).unwrap()), ["theirs"]);

        // A merge that changes nothing keeps what can be undone.
        import(&state, &there, How::Merge).unwrap();
        undo(&state, &read_before_import(&state).unwrap()).unwrap();
        let back = state.everything();
        assert_eq!((&back.events, &back.notes, &back.settings), (&now.events, &now.notes, &now.settings));
        assert_eq!(last_import(&state), None, "once");
        assert!(read_before_import(&state).is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_import_that_cannot_be_written_changes_nothing() {
        let dir = folder("failure");
        let state = state(&dir, data(vec![event("a", "mine", OLD)], vec![]));
        let there = |title: &str| found(&data(vec![event("a", title, NEW)], vec![]));
        import(&state, &there("first"), How::Merge).unwrap();
        let first = last_import(&state);

        // The events could be written, the settings not.
        fs::create_dir(dir.join("settings.json.tmp")).unwrap();
        assert!(import(&state, &there("second"), How::Replace).is_err());
        assert_eq!(titles(&state), ["first"]);
        assert_eq!(titles(&AppState::load(&dir).unwrap()), ["first"]);
        assert_eq!(last_import(&state), first);
        assert!(undo(&state, &read_before_import(&state).unwrap()).is_err());
        fs::remove_dir(dir.join("settings.json.tmp")).unwrap();
        undo(&state, &read_before_import(&state).unwrap()).unwrap();
        assert_eq!(titles(&state), ["mine"], "still the undo of the first import");

        // The copy itself cannot be written: no import without an undo.
        fs::create_dir(dir.join("before-import.json.tmp")).unwrap();
        assert!(import(&state, &there("third"), How::Merge).is_err());
        assert_eq!((titles(&state), last_import(&state)), (vec!["mine".to_string()], None));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_odd_value_from_a_hand_edited_file_can_be_undone_too() {
        let dir = folder("odd");
        let mut odd = event("a", "odd", OLD);
        odd.category = Some("birthday".into());
        let state = state(&dir, data(vec![odd], vec![]));
        import(&state, &found(&data(vec![], vec![])), How::Replace).unwrap();
        assert!(titles(&state).is_empty());
        undo(&state, &read_before_import(&state).unwrap()).unwrap();
        assert_eq!(state.events.lock().unwrap().events[0].category.as_deref(), Some("birthday"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn only_an_export_is_read() {
        let dir = folder("files");
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("a.dpbackup");
        assert!(read_export(&path).unwrap_err().starts_with("無法讀取"));
        fs::write(&path, "just text").unwrap();
        assert_eq!(read_export(&path).unwrap_err(), NOT_AN_EXPORT);
        fs::File::create(&path).unwrap().set_len(sealed::MAX_FILE_BYTES as u64 + 1).unwrap();
        assert_eq!(read_export(&path).unwrap_err(), NOT_AN_EXPORT);
        write_checked(&path, &[b"DPB1".as_slice(), &[0; 60]].concat()).unwrap();
        assert_eq!(read_export(&path).unwrap().len(), 64);
        let _ = fs::remove_dir_all(&dir);
    }
}
