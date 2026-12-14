//! The one copy of all data, owned by the Rust side. Pages read and change
//! it only through commands; every change is written to disk at once.

use std::path::Path;
use std::sync::Mutex;

use crate::model::{EventsFile, NotesFile, Settings};
use crate::store::{Document, Loaded, Store};

pub struct AppState {
    store: Store,
    pub events: Mutex<EventsFile>,
    pub notes: Mutex<NotesFile>,
    pub settings: Mutex<Settings>,
}

impl AppState {
    pub fn load(dir: &Path) -> std::io::Result<Self> {
        let store = Store::open(dir)?;
        let events = load_logged::<EventsFile>(&store);
        let notes = load_logged::<NotesFile>(&store);
        let settings = load_logged::<Settings>(&store);
        Ok(Self { store, events: Mutex::new(events), notes: Mutex::new(notes), settings: Mutex::new(settings) })
    }

    /// Changes the data under its lock and writes the file.
    pub fn update<T: Document, R>(&self, data: &Mutex<T>, change: impl FnOnce(&mut T) -> R) -> R {
        let mut guard = data.lock().unwrap();
        let result = change(&mut guard);
        if let Err(err) = self.store.save(&*guard) {
            eprintln!("DeskPebble: cannot save {}: {err}", T::FILE);
        }
        result
    }
}

fn load_logged<T: Document>(store: &Store) -> T {
    let (doc, how) = store.load::<T>();
    match how {
        Loaded::File | Loaded::New => {}
        Loaded::FromBackup { broken } => eprintln!(
            "DeskPebble: {} was unreadable and was restored from its backup; the bad copy is {}",
            T::FILE,
            broken.display()
        ),
        Loaded::Reset { broken } => eprintln!(
            "DeskPebble: {} and its backup were unreadable; starting empty. The bad copy is {}",
            T::FILE,
            broken.display()
        ),
    }
    doc
}
