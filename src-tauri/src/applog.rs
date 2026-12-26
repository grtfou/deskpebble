//! The log file, `deskpebble.log` in the app's log folder
//! (macOS: ~/Library/Logs/com.deskpebble.desktop/,
//! Windows: %LOCALAPPDATA%\com.deskpebble.desktop\logs\).
//! Page errors (`report_error`) and the app's own errors both go there:
//! release builds have no console, so anything only printed is lost.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

static FILE: OnceLock<PathBuf> = OnceLock::new();
/// One line at a time, from any thread.
static WRITING: Mutex<()> = Mutex::new(());

/// Past this size the log starts over, so it never grows without bound.
const MAX_BYTES: u64 = 256 * 1024;

/// Called once at startup. Before this (and in tests) messages are only
/// printed.
pub fn init(dir: PathBuf) {
    let _ = fs::create_dir_all(&dir);
    let _ = FILE.set(dir.join("deskpebble.log"));
}

/// Where the log file is, to show the user.
pub fn path_text() -> String {
    FILE.get().map(|path| path.display().to_string()).unwrap_or_else(|| "deskpebble.log".into())
}

/// One line: time, where it came from (a window label, or "app"), message.
pub fn write(source: &str, message: &str) {
    eprintln!("DeskPebble [{source}] {message}");
    let Some(path) = FILE.get() else { return };
    let _one_at_a_time = WRITING.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let append = fs::metadata(path).map(|m| m.len() < MAX_BYTES).unwrap_or(false);
    let file = OpenOptions::new().create(true).write(true).append(append).truncate(!append).open(path);
    if let Ok(mut file) = file {
        let _ = writeln!(file, "{} [{source}] {message}", crate::model::now_iso());
    }
}

/// An error of the app itself, `format!`-style: `log_error!("cannot save {file}: {err}")`.
macro_rules! log_error {
    ($($arg:tt)*) => {
        $crate::applog::write("app", &format!($($arg)*))
    };
}
pub(crate) use log_error;
