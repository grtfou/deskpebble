//! JSON files in the app data folder.
//!
//! - Writes go to `<file>.tmp`, are flushed to disk, then renamed over the
//!   file, so a crash never leaves a half-written file.
//! - Before the first write of each run, the file is copied to `<file>.bak`
//!   (if that fails, the write still happens: the data matters more).
//! - A file that cannot be read is renamed to `<file>.broken-<time>` (never
//!   deleted) and the `.bak` copy is used instead.
//! - Every file carries `schemaVersion`; older files are upgraded one
//!   version at a time by `Document::upgrade`.

use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;

use crate::applog::log_error;

/// A data file with a fixed name and format version.
pub trait Document: Serialize + DeserializeOwned + Default {
    const FILE: &'static str;
    const VERSION: u32;

    /// Converts the JSON of version `from` into version `from + 1`.
    fn upgrade(from: u32, _value: Value) -> Result<Value, String> {
        Err(format!("no upgrade from version {from}"))
    }
}

/// How `Store::load` got its data.
#[derive(Debug, PartialEq)]
pub enum Loaded {
    /// The file was read normally.
    File,
    /// There was no file yet: defaults.
    New,
    /// The file was unreadable; it was kept at `broken` and the `.bak` copy
    /// was used.
    FromBackup { broken: PathBuf },
    /// The file and its `.bak` copy were both unreadable: defaults.
    Reset { broken: PathBuf },
}

pub struct Store {
    dir: PathBuf,
    backed_up: Mutex<HashSet<&'static str>>,
}

impl Store {
    pub fn open(dir: impl Into<PathBuf>) -> io::Result<Self> {
        let dir = dir.into();
        fs::create_dir_all(&dir)?;
        Ok(Self { dir, backed_up: Mutex::new(HashSet::new()) })
    }

    fn path(&self, file: &str, suffix: &str) -> PathBuf {
        self.dir.join(format!("{file}{suffix}"))
    }

    pub fn load<T: Document>(&self) -> (T, Loaded) {
        let main = self.path(T::FILE, "");
        match read::<T>(&main) {
            Ok(Some(doc)) => return (doc, Loaded::File),
            Ok(None) => return (T::default(), Loaded::New),
            Err(err) => log_error!("cannot read {}: {err}", main.display()),
        }

        let broken = self.path(T::FILE, &format!(".broken-{}", crate::model::now_compact()));
        let kept = fs::rename(&main, &broken).or_else(|_| fs::copy(&main, &broken).map(|_| ()));
        if let Err(err) = &kept {
            log_error!("cannot keep {}: {err}", main.display());
        }
        match read::<T>(&self.path(T::FILE, ".bak")) {
            Ok(Some(doc)) => {
                // Put the recovered data back in place right away, so the
                // next run reads it even if nothing changes in this one.
                // Not over a file that could not be kept: it may be fine, and
                // only locked. The first save copies it to `.bak`.
                if kept.is_ok() {
                    if let Err(err) = self.write(T::FILE, &doc) {
                        log_error!("cannot restore {}: {err}", main.display());
                    }
                }
                (doc, Loaded::FromBackup { broken })
            }
            _ => (T::default(), Loaded::Reset { broken }),
        }
    }

    pub fn save<T: Document>(&self, doc: &T) -> io::Result<()> {
        let main = self.path(T::FILE, "");
        {
            let mut backed_up = self.backed_up.lock().unwrap();
            if !backed_up.contains(T::FILE) {
                if main.exists() {
                    if let Err(err) = fs::copy(&main, self.path(T::FILE, ".bak")) {
                        log_error!("cannot back up {}: {err}", main.display());
                    }
                }
                backed_up.insert(T::FILE);
            }
        }
        self.write(T::FILE, doc)
    }

    fn write<T: Document>(&self, file: &str, doc: &T) -> io::Result<()> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Versioned<'a, T> {
            schema_version: u32,
            #[serde(flatten)]
            doc: &'a T,
        }
        let mut bytes = serde_json::to_vec_pretty(&Versioned { schema_version: T::VERSION, doc })?;
        bytes.push(b'\n');

        let tmp = self.path(file, ".tmp");
        let mut out = File::create(&tmp)?;
        out.write_all(&bytes)?;
        out.sync_all()?;
        drop(out);
        rename_retrying(&tmp, &self.path(file, ""))?;
        // Make the rename itself durable (Unix; Windows cannot open folders).
        #[cfg(unix)]
        if let Ok(dir) = File::open(&self.dir) {
            let _ = dir.sync_all();
        }
        Ok(())
    }
}

/// `fs::rename`, tried again for up to 0.2 s: on Windows a virus scanner or
/// the search indexer may hold the file open for a moment.
fn rename_retrying(from: &Path, to: &Path) -> io::Result<()> {
    let mut retries = 4;
    loop {
        match fs::rename(from, to) {
            Err(_) if retries > 0 => {
                retries -= 1;
                std::thread::sleep(Duration::from_millis(50));
            }
            result => return result,
        }
    }
}

/// The file's text, tried again for up to 0.2 s when it cannot be read just
/// now (see `rename_retrying`): a good file must not be taken as broken.
fn read_retrying(path: &Path) -> io::Result<String> {
    let mut retries = 4;
    loop {
        match fs::read_to_string(path) {
            Err(err) if retries > 0 && !matches!(err.kind(), io::ErrorKind::NotFound | io::ErrorKind::InvalidData) => {
                retries -= 1;
                std::thread::sleep(Duration::from_millis(50));
            }
            result => return result,
        }
    }
}

/// `Ok(None)` when the file does not exist.
fn read<T: Document>(path: &Path) -> Result<Option<T>, String> {
    let text = match read_retrying(path) {
        Ok(text) => text,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(err.to_string()),
    };
    let mut value: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    if !value.is_object() {
        return Err("not a JSON object".into());
    }
    // A file without a version is taken as the first format.
    let mut version = value.get("schemaVersion").and_then(Value::as_u64).unwrap_or(1) as u32;
    if version > T::VERSION {
        return Err(format!("written by a newer DeskPebble (format {version})"));
    }
    while version < T::VERSION {
        value = T::upgrade(version, value)?;
        version += 1;
    }
    if let Some(map) = value.as_object_mut() {
        map.remove("schemaVersion");
    }
    serde_json::from_value(value).map(Some).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;
    use std::sync::atomic::{AtomicU32, Ordering};

    #[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
    struct Doc {
        #[serde(default)]
        items: Vec<String>,
    }

    impl Document for Doc {
        const FILE: &'static str = "doc.json";
        const VERSION: u32 = 1;
    }

    /// Version 2 renamed `names` to `items`.
    #[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
    struct DocV2 {
        items: Vec<String>,
    }

    impl Document for DocV2 {
        const FILE: &'static str = "doc.json";
        const VERSION: u32 = 2;

        fn upgrade(from: u32, mut value: Value) -> Result<Value, String> {
            match from {
                1 => {
                    let map = value.as_object_mut().ok_or("not an object")?;
                    let names = map.remove("names").unwrap_or(Value::Array(vec![]));
                    map.insert("items".into(), names);
                    Ok(value)
                }
                _ => Err(format!("no upgrade from version {from}")),
            }
        }
    }

    fn temp_dir() -> PathBuf {
        static N: AtomicU32 = AtomicU32::new(0);
        let dir = std::env::temp_dir().join(format!(
            "deskpebble-store-test-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    fn doc(items: &[&str]) -> Doc {
        Doc { items: items.iter().map(|s| s.to_string()).collect() }
    }

    fn files(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> =
            fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
        names.sort();
        names
    }

    #[test]
    fn missing_file_gives_defaults() {
        let store = Store::open(temp_dir()).unwrap();
        let (d, how) = store.load::<Doc>();
        assert_eq!(d, Doc::default());
        assert_eq!(how, Loaded::New);
    }

    #[test]
    fn save_then_load_round_trips_with_version() {
        let dir = temp_dir();
        let store = Store::open(&dir).unwrap();
        store.save(&doc(&["a", "中文"])).unwrap();
        let text = fs::read_to_string(dir.join("doc.json")).unwrap();
        assert!(text.contains("\"schemaVersion\": 1"), "{text}");
        assert_eq!(Store::open(&dir).unwrap().load::<Doc>(), (doc(&["a", "中文"]), Loaded::File));
        assert_eq!(files(&dir), ["doc.json"], "no .tmp left, no .bak for a new file");
    }

    #[test]
    fn backup_is_taken_once_per_run() {
        let dir = temp_dir();
        Store::open(&dir).unwrap().save(&doc(&["run1"])).unwrap();

        let store = Store::open(&dir).unwrap();
        store.save(&doc(&["run2-a"])).unwrap();
        store.save(&doc(&["run2-b"])).unwrap();
        let bak = fs::read_to_string(dir.join("doc.json.bak")).unwrap();
        assert!(bak.contains("run1"), "the backup holds the file as it was at startup: {bak}");
    }

    #[test]
    fn a_failed_backup_does_not_stop_saving() {
        let dir = temp_dir();
        Store::open(&dir).unwrap().save(&doc(&["run1"])).unwrap();
        // Something in the way of the backup copy.
        fs::create_dir(dir.join("doc.json.bak")).unwrap();

        let store = Store::open(&dir).unwrap();
        store.save(&doc(&["run2"])).unwrap();
        assert_eq!(store.load::<Doc>().0, doc(&["run2"]));
    }

    #[test]
    fn broken_file_is_kept_and_backup_is_used() {
        let dir = temp_dir();
        Store::open(&dir).unwrap().save(&doc(&["good"])).unwrap();
        Store::open(&dir).unwrap().save(&doc(&["newer"])).unwrap(); // makes .bak = good
        fs::write(dir.join("doc.json"), "{ \"items\": [ broken").unwrap();

        let store = Store::open(&dir).unwrap();
        let (d, how) = store.load::<Doc>();
        assert_eq!(d, doc(&["good"]));
        let Loaded::FromBackup { broken } = how else { panic!("{how:?}") };
        assert_eq!(fs::read_to_string(&broken).unwrap(), "{ \"items\": [ broken");
        // The recovered data is back in place for the next run.
        assert_eq!(Store::open(&dir).unwrap().load::<Doc>().0, doc(&["good"]));
    }

    #[test]
    fn broken_file_without_backup_resets() {
        let dir = temp_dir();
        let store = Store::open(&dir).unwrap();
        fs::write(dir.join("doc.json"), "[]").unwrap();
        let (d, how) = store.load::<Doc>();
        assert_eq!(d, Doc::default());
        assert!(matches!(how, Loaded::Reset { ref broken } if broken.exists()), "{how:?}");
    }

    #[test]
    fn newer_format_is_not_overwritten() {
        let dir = temp_dir();
        let store = Store::open(&dir).unwrap();
        fs::write(dir.join("doc.json"), r#"{"schemaVersion": 9, "items": ["future"]}"#).unwrap();
        let (_, how) = store.load::<Doc>();
        let Loaded::Reset { broken } = how else { panic!("{how:?}") };
        assert!(fs::read_to_string(broken).unwrap().contains("future"));
    }

    #[test]
    fn old_format_is_upgraded() {
        let dir = temp_dir();
        let store = Store::open(&dir).unwrap();
        fs::write(dir.join("doc.json"), r#"{"schemaVersion": 1, "names": ["x"]}"#).unwrap();
        let (d, how) = store.load::<DocV2>();
        assert_eq!(how, Loaded::File);
        assert_eq!(d.items, ["x"]);
        store.save(&d).unwrap();
        assert!(fs::read_to_string(dir.join("doc.json")).unwrap().contains("\"schemaVersion\": 2"));
    }

    #[test]
    fn real_files_load_from_plan_examples() {
        use crate::model::{EventsFile, NotesFile, Settings};
        let dir = temp_dir();
        let store = Store::open(&dir).unwrap();
        fs::write(
            dir.join("events.json"),
            r#"{"schemaVersion":1,"events":[{"id":"7f3c","date":"2026-12-14","time":"14:30",
               "title":"牙醫","note":null,"createdAt":"c","updatedAt":"u"}]}"#,
        )
        .unwrap();
        fs::write(
            dir.join("notes.json"),
            r#"{"schemaVersion":1,"notes":[{"id":"a91e","content":"**採買**","color":"yellow",
               "x":1200,"y":80,"width":240,"height":240,"createdAt":"c","updatedAt":"u"}]}"#,
        )
        .unwrap();
        fs::write(dir.join("settings.json"), r#"{"schemaVersion":1,"locked":true,"noteOpacity":0.9}"#).unwrap();

        let (events, how) = store.load::<EventsFile>();
        assert_eq!((events.events[0].title.as_str(), how), ("牙醫", Loaded::File));
        let (notes, _) = store.load::<NotesFile>();
        assert_eq!(notes.notes[0].geometry.x, 1200);
        let (settings, _) = store.load::<Settings>();
        assert!(settings.locked);
        assert_eq!(settings.note_opacity, 0.9);
        assert_eq!(settings.calendar.opacity, 0.8);
        assert!(settings.holidays.taiwan && settings.holidays.japan, "a file from before there were any");

        // A partial calendar entry keeps the rest of its defaults.
        fs::write(dir.join("settings.json"), r#"{"calendar":{"opacity":0.5}}"#).unwrap();
        let (settings, how) = store.load::<Settings>();
        assert_eq!(how, Loaded::File);
        assert_eq!((settings.calendar.opacity, settings.calendar.geometry.x), (0.5, 40));
    }

    #[test]
    fn events_from_version_1_are_upgraded_to_version_3() {
        use crate::model::EventsFile;
        let dir = temp_dir();
        let store = Store::open(&dir).unwrap();
        fs::write(
            dir.join("events.json"),
            r#"{"schemaVersion":1,"events":[{"id":"7f3c","date":"2026-12-14","time":"14:30",
               "title":"牙醫","note":null,"createdAt":"c","updatedAt":"u"}]}"#,
        )
        .unwrap();
        let (mut events, how) = store.load::<EventsFile>();
        assert_eq!((events.events[0].category.as_deref(), how), (None, Loaded::File));

        events.events[0].category = Some("medical".into());
        store.save(&events).unwrap();
        let text = fs::read_to_string(dir.join("events.json")).unwrap();
        assert!(text.contains("\"schemaVersion\": 3") && text.contains("\"category\": \"medical\""), "{text}");
        assert!(text.contains("\"endDate\": null") && text.contains("\"repeat\": null"), "{text}");
        // The file as it was before the upgrade stays in the backup.
        assert!(fs::read_to_string(dir.join("events.json.bak")).unwrap().contains("\"schemaVersion\":1"));
        assert_eq!(Store::open(&dir).unwrap().load::<EventsFile>().0, events);
    }
}
