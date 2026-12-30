//! The one copy of all data, owned by the Rust side. Pages read and change
//! it only through commands; every change is written to disk at once.

use std::path::Path;
use std::sync::Mutex;

use crate::applog::log_error;
use crate::holidays::HolidaysFile;
use crate::model::{EventsFile, NotesFile, Settings};
use crate::store::{encode_file, Document, Loaded, Store};

pub struct AppState {
    pub store: Store,
    pub events: Mutex<EventsFile>,
    pub notes: Mutex<NotesFile>,
    pub settings: Mutex<Settings>,
    pub holidays: Mutex<HolidaysFile>,
}

/// What an import replaces, all at once.
#[derive(Clone)]
pub struct Everything {
    pub events: EventsFile,
    pub notes: NotesFile,
    pub settings: Settings,
}

impl AppState {
    pub fn load(dir: &Path) -> std::io::Result<Self> {
        let store = Store::open(dir)?;
        let events = load_logged::<EventsFile>(&store);
        let notes = load_logged::<NotesFile>(&store);
        let settings = load_logged::<Settings>(&store);
        let holidays = load_logged::<HolidaysFile>(&store);
        Ok(Self {
            store,
            events: Mutex::new(events),
            notes: Mutex::new(notes),
            settings: Mutex::new(settings),
            holidays: Mutex::new(holidays),
        })
    }

    /// Changes the data under its lock and writes the file.
    pub fn update<T: Document, R>(&self, data: &Mutex<T>, change: impl FnOnce(&mut T) -> R) -> R {
        let mut guard = data.lock().unwrap();
        let result = change(&mut guard);
        if let Err(err) = self.store.save(&*guard) {
            log_error!("cannot save {}: {err}", T::FILE);
        }
        result
    }

    /// Like `update`, for what the user typed: if `change` or writing the
    /// file fails, the data stays as it was and the page gets the error.
    pub fn try_update<T: Document + Clone, R>(
        &self,
        data: &Mutex<T>,
        change: impl FnOnce(&mut T) -> Result<R, String>,
    ) -> Result<R, String> {
        let mut guard = data.lock().unwrap();
        let mut next = guard.clone();
        let result = change(&mut next)?;
        self.store.save(&next).map_err(|err| {
            log_error!("cannot save {}: {err}", T::FILE);
            format!("無法存檔，請再試一次（{err}）")
        })?;
        *guard = next;
        Ok(result)
    }

    /// All events, notes and settings as they are now.
    pub fn everything(&self) -> Everything {
        Everything {
            events: self.events.lock().unwrap().clone(),
            notes: self.notes.lock().unwrap().clone(),
            settings: self.settings.lock().unwrap().clone(),
        }
    }

    /// Changes events, notes and settings as one, under all their locks: if
    /// `change` or writing any of the files fails, everything stays as it
    /// was. Nothing else holds two of these locks at a time.
    pub fn change_everything<R>(&self, change: impl FnOnce(&mut Everything) -> Result<R, String>) -> Result<R, String> {
        let (mut events, mut notes, mut settings) =
            (self.events.lock().unwrap(), self.notes.lock().unwrap(), self.settings.lock().unwrap());
        let mut next =
            Everything { events: events.clone(), notes: notes.clone(), settings: settings.clone() };
        let result = change(&mut next)?;
        let write = || {
            self.store.save_all(&[
                (EventsFile::FILE, encode_file(&next.events)?),
                (NotesFile::FILE, encode_file(&next.notes)?),
                (Settings::FILE, encode_file(&next.settings)?),
            ])
        };
        write().map_err(|err| {
            log_error!("cannot save an import: {err}");
            format!("無法存檔，請確認磁碟空間足夠，再試一次。原本的資料沒有改變。（{err}）")
        })?;
        (*events, *notes, *settings) = (next.events, next.notes, next.settings);
        Ok(result)
    }
}

fn load_logged<T: Document>(store: &Store) -> T {
    let (doc, how) = store.load::<T>();
    match how {
        Loaded::File | Loaded::New => {}
        Loaded::FromBackup { broken } => log_error!(
            "{} was unreadable and was restored from its backup; the bad copy is {}",
            T::FILE,
            broken.display()
        ),
        Loaded::Reset { broken } => log_error!(
            "{} and its backup were unreadable; starting empty. The bad copy is {}",
            T::FILE,
            broken.display()
        ),
    }
    doc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_that_cannot_be_written_is_undone() {
        let dir = std::env::temp_dir().join(format!("deskpebble-state-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let state = AppState::load(&dir).unwrap();
        let set = |opacity: f64| {
            state.try_update(&state.settings, |s| {
                s.note_opacity = opacity;
                Ok(())
            })
        };
        set(0.9).unwrap();

        // Something in the way of the temporary file.
        let blocker = dir.join("settings.json.tmp");
        std::fs::create_dir(&blocker).unwrap();
        assert!(set(0.5).is_err());
        assert_eq!(state.settings.lock().unwrap().note_opacity, 0.9);

        std::fs::remove_dir(&blocker).unwrap();
        set(0.6).unwrap();
        assert_eq!(AppState::load(&dir).unwrap().settings.lock().unwrap().note_opacity, 0.6);

        // Refused by the change itself: nothing changes either.
        let refused: Result<(), String> = state.try_update(&state.settings, |s| {
            s.locked = true;
            Err("no".into())
        });
        assert!(refused.is_err() && !state.settings.lock().unwrap().locked);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
