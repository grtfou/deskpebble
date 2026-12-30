//! What an export holds: `{"events": …, "notes": …, "settings": …}`, each
//! the complete content of its data file, with its own `schemaVersion`. Also
//! the form of the copy kept before an import.
//!
//! An import is untrusted input: every field is checked again (`check`). An
//! export runs the same check, so a file that would be refused is never made.

use std::collections::{HashMap, HashSet};

use serde::Serialize;
use serde_json::Value;

use crate::model::{
    self, Event, EventsFile, Geometry, HolidaySettings, Note, NotesFile, Settings, EVENT_CATEGORIES, MIN_WINDOW_SIZE,
    MONTHLY, YEARLY,
};
use crate::occurrences;
use crate::state::Everything;
use crate::store::{decode, versioned, Unusable, Versioned};

const MAX_EVENTS: usize = 10_000;
const MAX_NOTES: usize = 1_000;
/// Of `createdAt` and `updatedAt`.
const MAX_TIME_CHARS: usize = 64;

#[derive(Debug, PartialEq)]
pub struct Snapshot {
    pub events: Vec<Event>,
    pub notes: Vec<FoundNote>,
    settings: FoundSettings,
    /// When this copy was made; only in the one kept before an import.
    pub at: Option<String>,
}

#[derive(Debug, PartialEq)]
pub struct FoundNote {
    pub note: Note,
    /// The file says where its window was. Without that (or with a place no
    /// screen has), `note.geometry` means nothing yet.
    pub placed: bool,
}

/// The settings an import may change, as far as the file has them. Not where
/// the calendar is and not the lock: they belong to this computer.
#[derive(Debug, Default, PartialEq)]
struct FoundSettings {
    calendar_opacity: Option<f64>,
    note_opacity: Option<f64>,
    holidays: Option<HolidaySettings>,
}

/// Something in the data that an import would refuse. `why` has no content
/// of the user's in it: it may go to the log.
#[derive(Debug, PartialEq)]
pub struct Flaw {
    /// "事件「牙醫」", or "" when it is about all of them.
    pub item: String,
    pub why: &'static str,
}

#[derive(Debug, PartialEq)]
pub enum Refused {
    /// Made by a newer DeskPebble.
    Newer,
    /// Not an export, or one the app could not have made.
    Damaged(String),
}

impl From<Unusable> for Refused {
    fn from(problem: Unusable) -> Self {
        match problem {
            Unusable::Newer(_) => Refused::Newer,
            Unusable::Damaged(_) => Refused::Damaged("a part cannot be read".into()),
        }
    }
}

/// The plaintext of an export; `at` only for the copy kept before an import.
pub fn encode(data: &Everything, at: Option<&str>) -> serde_json::Result<Vec<u8>> {
    #[derive(Serialize)]
    struct Export<'a> {
        #[serde(skip_serializing_if = "Option::is_none")]
        at: Option<&'a str>,
        events: Versioned<'a, EventsFile>,
        notes: Versioned<'a, NotesFile>,
        settings: Versioned<'a, Settings>,
    }
    serde_json::to_vec(&Export {
        at,
        events: versioned(&data.events),
        notes: versioned(&data.notes),
        settings: versioned(&data.settings),
    })
}

/// Reads and checks an export.
pub fn read(bytes: &[u8]) -> Result<Snapshot, Refused> {
    let snapshot = read_own(bytes)?;
    check(&snapshot.events, snapshot.notes.iter().map(|f| &f.note)).map_err(|flaw| Refused::Damaged(flaw.why.into()))?;
    Ok(snapshot)
}

/// Reads the copy kept before an import, unchecked: it is the app's own
/// file, and an odd value in the data must not make the undo fail.
pub fn read_own(bytes: &[u8]) -> Result<Snapshot, Refused> {
    let mut parts: Value = serde_json::from_slice(bytes).map_err(|_| Refused::Damaged("not JSON".into()))?;
    let mut part = |name: &str| {
        parts.get_mut(name).map(Value::take).ok_or_else(|| Refused::Damaged(format!("no {name}")))
    };
    let (events, notes, settings) = (part("events")?, part("notes")?, part("settings")?);
    let at = part("at").ok().and_then(|at| at.as_str().map(str::to_string)).filter(|at| is_utc_time(at));

    let has_place: Vec<bool> = notes
        .get("notes")
        .and_then(Value::as_array)
        .map(|list| list.iter().map(|n| ["x", "y", "width", "height"].iter().all(|f| n.get(f).is_some())).collect())
        .unwrap_or_default();
    let events = decode::<EventsFile>(events)?.events;
    let notes = decode::<NotesFile>(notes)?.notes;
    let notes = notes
        .into_iter()
        .zip(has_place)
        .map(|(note, has)| FoundNote { placed: has && is_sane(&note.geometry), note })
        .collect();
    Ok(Snapshot { events, notes, settings: FoundSettings::read(settings)?, at })
}

impl FoundSettings {
    fn read(value: Value) -> Result<Self, Refused> {
        let has = |field: &str| value.pointer(field).is_some();
        let (calendar, note, holidays) = (has("/calendar/opacity"), has("/noteOpacity"), has("/holidays"));
        let settings: Settings = decode(value)?;
        let opacities = [settings.calendar.opacity, settings.note_opacity];
        if opacities.iter().any(|o| !(0.0..=1.0).contains(o)) {
            return Err(Refused::Damaged("an opacity".into()));
        }
        // The menu has nothing below one half.
        let opacity = |has: bool, value: f64| has.then_some(value.max(0.5));
        Ok(Self {
            calendar_opacity: opacity(calendar, settings.calendar.opacity),
            note_opacity: opacity(note, settings.note_opacity),
            holidays: holidays.then_some(settings.holidays),
        })
    }

    fn apply(&self, settings: &mut Settings) {
        settings.calendar.opacity = self.calendar_opacity.unwrap_or(settings.calendar.opacity);
        settings.note_opacity = self.note_opacity.unwrap_or(settings.note_opacity);
        settings.holidays = self.holidays.unwrap_or(settings.holidays);
    }
}

/// A place that some screen can have; more only makes the sums overflow.
fn is_sane(g: &Geometry) -> bool {
    let size = |value: f64, min: f64| (min..=10_000.0).contains(&value);
    g.x.abs() <= 100_000
        && g.y.abs() <= 100_000
        && size(g.width, MIN_WINDOW_SIZE.0)
        && size(g.height, MIN_WINDOW_SIZE.1)
}

/// Whether this is data the app itself could have written.
pub fn check<'a>(events: &[Event], notes: impl ExactSizeIterator<Item = &'a Note>) -> Result<(), Flaw> {
    check_counts(events.len(), notes.len())?;
    let mut ids = HashSet::new();
    for event in events {
        let why = event_flaw(event).or_else(|| (!ids.insert(&event.id)).then_some("編號重複"));
        if let Some(why) = why {
            return Err(Flaw { item: format!("事件「{}」", shortened(&event.title)), why });
        }
    }
    let mut ids = HashSet::new();
    for note in notes {
        let why = note_flaw(note).or_else(|| (!ids.insert(&note.id)).then_some("編號重複"));
        if let Some(why) = why {
            return Err(Flaw { item: format!("便條「{}」", shortened(&note.content)), why });
        }
    }
    Ok(())
}

/// Far more than one person needs.
fn check_counts(events: usize, notes: usize) -> Result<(), Flaw> {
    let all = |why| Err(Flaw { item: String::new(), why });
    if events > MAX_EVENTS {
        return all("事件超過 10,000 個");
    }
    if notes > MAX_NOTES {
        return all("便條超過 1,000 張");
    }
    Ok(())
}

/// The start of the first line, enough to find the item.
fn shortened(text: &str) -> String {
    text.trim_start().lines().next().unwrap_or_default().chars().take(20).collect()
}

fn event_flaw(e: &Event) -> Option<&'static str> {
    let is_day = |date: &str| model::is_date(date) && !date.starts_with("0000");
    let end = e.end_date.as_deref();
    let longer_than_its_repeat = match (e.repeat.as_deref(), end) {
        (None, _) | (Some(MONTHLY | YEARLY), None) => false,
        (Some(MONTHLY), Some(end)) => occurrences::overlaps_next_month(&e.date, end),
        (Some(YEARLY), Some(end)) => occurrences::overlaps_next_year(&e.date, end),
        (Some(_), _) => return Some("循環方式不正確"),
    };
    if !is_id(&e.id) {
        Some("編號不正確")
    } else if !is_day(&e.date) || end.is_some_and(|end| !is_day(end) || end < e.date.as_str()) {
        Some("日期不正確")
    } else if longer_than_its_repeat {
        Some("循環事件太長")
    } else if e.time.as_deref().is_some_and(|t| !model::is_time(t)) {
        Some("時間不正確")
    } else if e.title.trim().is_empty() || e.title.chars().count() > model::MAX_TITLE_CHARS {
        Some("標題空白或太長")
    } else if e.note.as_ref().is_some_and(|n| n.chars().count() > model::MAX_EVENT_NOTE_CHARS) {
        Some("備註太長")
    } else if e.category.as_deref().is_some_and(|c| !EVENT_CATEGORIES.contains(&c)) {
        Some("類別不正確")
    } else {
        stamps_flaw(&e.created_at, &e.updated_at)
    }
}

fn note_flaw(n: &Note) -> Option<&'static str> {
    if !is_id(&n.id) {
        Some("編號不正確")
    } else if n.content.chars().count() > model::MAX_NOTE_CHARS {
        Some("內容太長")
    } else if !model::is_note_color(&n.color) {
        Some("紙色不正確")
    } else {
        stamps_flaw(&n.created_at, &n.updated_at)
    }
}

fn stamps_flaw(created: &str, updated: &str) -> Option<&'static str> {
    [created, updated].iter().any(|t| t.chars().count() > MAX_TIME_CHARS).then_some("建立或修改的時間不正確")
}

/// Letters and digits only: a note's id becomes part of its window's label.
fn is_id(id: &str) -> bool {
    (1..=64).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric())
}

// ---------------------------------------------------------------- importing

/// How many items a merge adds and updates.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Changes {
    pub added_events: usize,
    pub updated_events: usize,
    pub added_notes: usize,
    pub updated_notes: usize,
}

impl Changes {
    pub fn none(&self) -> bool {
        *self == Self::default()
    }
}

/// Adds what `data` does not have. Of what both have (the same id), the one
/// changed last stays; nothing is deleted and the settings stay as they are.
pub fn merge(data: &mut Everything, found: &Snapshot) -> Result<Changes, Flaw> {
    let mut changes = Changes::default();
    let events = &mut data.events.events;
    let known = places(events.iter().map(|e| &e.id));
    for new in &found.events {
        match known.get(&new.id) {
            None => {
                events.push(new.clone());
                changes.added_events += 1;
            }
            Some(&at) if is_later(&new.updated_at, &events[at].updated_at) => {
                events[at] = new.clone();
                changes.updated_events += 1;
            }
            Some(_) => {}
        }
    }
    let notes = &mut data.notes.notes;
    let known = places(notes.iter().map(|n| &n.id));
    for FoundNote { note: new, .. } in &found.notes {
        match known.get(&new.id) {
            None => {
                notes.push(new.clone());
                changes.added_notes += 1;
            }
            Some(&at) if is_later(&new.updated_at, &notes[at].updated_at) => {
                notes[at] = Note { geometry: notes[at].geometry, ..new.clone() };
                changes.updated_notes += 1;
            }
            Some(_) => {}
        }
    }
    check_counts(data.events.events.len(), data.notes.notes.len())?;
    Ok(changes)
}

/// Puts what was found in the place of everything in `data`. A note that is
/// here already keeps its place on the desktop.
pub fn replace(data: &mut Everything, found: &Snapshot) {
    let here: HashMap<&String, Geometry> = data.notes.notes.iter().map(|n| (&n.id, n.geometry)).collect();
    let notes = found
        .notes
        .iter()
        .map(|FoundNote { note, .. }| Note {
            geometry: here.get(&note.id).copied().unwrap_or(note.geometry),
            ..note.clone()
        })
        .collect();
    data.notes.notes = notes;
    data.events.events = found.events.clone();
    found.settings.apply(&mut data.settings);
}

fn places<'a>(ids: impl Iterator<Item = &'a String>) -> HashMap<String, usize> {
    ids.enumerate().map(|(at, id)| (id.clone(), at)).collect()
}

/// Whether time `a` is after `b`; one that is no time counts as the oldest.
fn is_later(a: &str, b: &str) -> bool {
    is_utc_time(a) && (!is_utc_time(b) || a > b)
}

/// `YYYY-MM-DDTHH:MM:SSZ`, as `model::now_iso` writes it.
fn is_utc_time(text: &str) -> bool {
    let digits_at = |at: &[usize]| at.iter().all(|&i| text.as_bytes()[i].is_ascii_digit());
    text.len() == 20
        && text.is_ascii()
        && model::is_date(&text[..10])
        && model::is_time(&text[11..16])
        && [10, 16, 19].map(|i| text.as_bytes()[i]) == *b"T:Z"
        && digits_at(&[17, 18])
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use serde_json::json;

    pub const OLD: &str = "2026-12-20T10:00:00Z";
    pub const NEW: &str = "2026-12-21T08:30:00Z";

    pub fn event(id: &str, title: &str, updated: &str) -> Event {
        Event {
            id: id.into(),
            date: "2026-12-14".into(),
            end_date: None,
            repeat: None,
            time: Some("09:30".into()),
            title: title.into(),
            note: None,
            category: Some("medical".into()),
            notify: false,
            created_at: OLD.into(),
            updated_at: updated.into(),
        }
    }

    pub fn note(id: &str, content: &str, updated: &str) -> Note {
        Note {
            id: id.into(),
            content: content.into(),
            color: "pink".into(),
            hide_from_widget: true,
            geometry: Geometry { x: 700, y: 80, width: 240.0, height: 250.0 },
            created_at: OLD.into(),
            updated_at: updated.into(),
        }
    }

    pub fn data(events: Vec<Event>, notes: Vec<Note>) -> Everything {
        Everything { events: EventsFile { events }, notes: NotesFile { notes }, settings: Settings::default() }
    }

    fn full() -> Everything {
        let mut full = data(
            vec![
                event("event1", "看牙醫", NEW),
                Event {
                    repeat: Some(MONTHLY.into()),
                    end_date: Some("2027-01-13".into()),
                    notify: true,
                    note: Some("自動扣款\n第二行".into()),
                    ..event("event2", "繳卡費", OLD)
                },
            ],
            vec![note("note1", "**買菜**\n- [ ] 牛奶\n- [x] 蛋", NEW), note("note2", "", OLD)],
        );
        full.settings.note_opacity = 0.9;
        full.settings.holidays.japan = false;
        full
    }

    fn json_of(data: &Everything) -> Value {
        serde_json::from_slice(&encode(data, None).unwrap()).unwrap()
    }

    fn read_json(value: &Value) -> Result<Snapshot, Refused> {
        read(value.to_string().as_bytes())
    }

    #[test]
    fn everything_comes_back() {
        let full = full();
        let found = read(&encode(&full, None).unwrap()).unwrap();
        assert_eq!(found.at, None);
        assert!(found.notes.iter().all(|n| n.placed));

        let mut here = data(vec![event("gone", "x", NEW)], vec![note("gone", "x", NEW)]);
        here.settings.locked = true;
        here.settings.calendar.geometry.x = 999;
        replace(&mut here, &found);
        assert_eq!((&here.events, &here.notes), (&full.events, &full.notes));
        assert_eq!((here.settings.note_opacity, here.settings.holidays.japan), (0.9, false));
        assert!(here.settings.locked && here.settings.calendar.geometry.x == 999, "these stay this computer's");
    }

    #[test]
    fn the_format_of_an_export() {
        let v = json_of(&full());
        let versions = ["events", "notes", "settings"].map(|part| v[part]["schemaVersion"].as_u64().unwrap());
        assert_eq!(versions, [4, 2, 1]);
        assert_eq!(v["events"]["events"][1]["repeat"], "monthly");
        assert_eq!(v["events"]["events"][0]["notify"], false);
        assert_eq!(v["notes"]["notes"][0]["hideFromWidget"], true);
        assert_eq!(v["settings"]["noteOpacity"], 0.9);
        assert_eq!(v["settings"]["calendar"]["opacity"], 0.8);
        assert_eq!(v.as_object().unwrap().len(), 3);
    }

    /// Without window places, and with only the settings they share.
    fn from_elsewhere() -> Value {
        json!({
            "events": { "schemaVersion": 4, "events": [
                { "id": "0f8c2a5e9b7d4c31a6e2f4d8b1907c53", "date": "2027-01-31", "endDate": null, "repeat": "monthly",
                  "time": null, "title": "繳費", "note": null, "category": "todo", "notify": true,
                  "createdAt": OLD, "updatedAt": OLD } ] },
            "notes": { "schemaVersion": 2, "notes": [
                { "id": "7b1d9e0c4f2a48d5b3c6a8e1f0925d47", "content": "- [x] 牛奶", "color": "yellow",
                  "hideFromWidget": false, "createdAt": OLD, "updatedAt": OLD } ] },
            "settings": { "schemaVersion": 1, "calendar": { "opacity": 0.6 }, "noteOpacity": 0.3 }
        })
    }

    #[test]
    fn an_export_without_window_places() {
        let found = read_json(&from_elsewhere()).unwrap();
        assert!(!found.notes[0].placed);
        let mut here = data(vec![], vec![]);
        here.settings.calendar.geometry.x = 999;
        here.settings.holidays.taiwan = false;
        replace(&mut here, &found);
        assert_eq!((here.settings.calendar.opacity, here.settings.note_opacity), (0.6, 0.5), "never below one half");
        assert!(!here.settings.holidays.taiwan, "the file says nothing about it");
        assert_eq!(here.settings.calendar.geometry.x, 999);
    }

    #[test]
    fn older_parts_are_upgraded_and_newer_ones_refused() {
        let mut v = from_elsewhere();
        v["events"]["schemaVersion"] = 3.into();
        v["events"]["events"][0].as_object_mut().unwrap().remove("notify");
        v["events"]["events"][0]["repeat"] = Value::Null;
        v["notes"]["schemaVersion"] = 1.into();
        v["notes"]["notes"][0].as_object_mut().unwrap().remove("hideFromWidget");
        let found = read_json(&v).unwrap();
        assert!(found.events[0].notify && !found.notes[0].note.hide_from_widget);

        for (part, version) in [("events", 5), ("notes", 3), ("settings", 2)] {
            let mut v = from_elsewhere();
            v[part]["schemaVersion"] = version.into();
            assert_eq!(read_json(&v), Err(Refused::Newer), "{part}");
        }
    }

    #[test]
    fn what_the_app_could_not_have_made_is_refused() {
        let refused = |change: &dyn Fn(&mut Value)| {
            let mut v = from_elsewhere();
            change(&mut v);
            assert!(matches!(read_json(&v), Err(Refused::Damaged(_))), "{v}");
        };
        for text in ["", "[]", "null", "{}", "{\"events\":[],\"notes\":[],\"settings\":[]}"] {
            assert!(matches!(read(text.as_bytes()), Err(Refused::Damaged(_))), "{text}");
        }
        assert!(read(&[b'{', 0xff, b'}']).is_err());
        assert!(read("[".repeat(100_000).as_bytes()).is_err(), "too deep, but no crash");
        for part in ["events", "notes", "settings"] {
            refused(&|v| drop(v.as_object_mut().unwrap().remove(part)));
            refused(&|v| v[part] = json!(3));
        }

        for (field, value) in [
            ("id", json!("../events")),
            ("id", json!("")),
            ("id", json!("a".repeat(65))),
            ("id", json!(7)),
            ("date", json!("2026-02-30")),
            ("date", json!("0000-01-01")),
            ("date", json!("２０26-1")),
            ("endDate", json!("2027-01-30")),
            ("endDate", json!("2027-02-28")), // it would still run when it starts again
            ("repeat", json!("weekly")),
            ("time", json!("25:00")),
            ("time", json!("字:0")),
            ("title", json!(" ")),
            ("title", json!("字".repeat(201))),
            ("note", json!("字".repeat(2_001))),
            ("category", json!("unknown")),
            ("createdAt", json!("x".repeat(65))),
            ("notify", json!("yes")),
        ] {
            refused(&|v| v["events"]["events"][0][field] = value.clone());
        }
        for (field, value) in [
            ("id", json!("a b")),
            ("id", json!("a:b")),
            ("color", json!("#ff0000")),
            ("content", json!("字".repeat(100_001))),
            ("updatedAt", json!("x".repeat(65))),
            ("x", json!(99_999_999_999_i64)),
        ] {
            refused(&|v| v["notes"]["notes"][0][field] = value.clone());
        }
        for part in ["events", "notes"] {
            refused(&|v| {
                let item = v[part][part][0].clone();
                v[part][part].as_array_mut().unwrap().push(item); // the same id twice
            });
        }
        refused(&|v| v["settings"]["noteOpacity"] = json!(1.5));
        refused(&|v| v["settings"]["calendar"]["opacity"] = json!(-0.1));
        refused(&|v| {
            let item = v["notes"]["notes"][0].clone();
            let many = (0..1_001).map(|i| { let mut n = item.clone(); n["id"] = json!(format!("n{i}")); n });
            v["notes"]["notes"] = many.collect();
        });
    }

    #[test]
    fn a_window_place_no_screen_has_counts_as_none() {
        for (x, width, placed) in [(5, 240.0, true), (-1900, 160.0, true), (2_000_000_000, 240.0, false), (5, 10.0, false), (5, 1e9, false)] {
            let mut v = from_elsewhere();
            let note = v["notes"]["notes"][0].as_object_mut().unwrap();
            note.extend([("x", json!(x)), ("y", json!(5)), ("width", json!(width)), ("height", json!(240))].map(|(k, v)| (k.to_string(), v)));
            assert_eq!(read_json(&v).unwrap().notes[0].placed, placed, "{x} {width}");
        }
    }

    #[test]
    fn a_merge_adds_and_takes_the_later_change() {
        let mut here = data(
            vec![event("same", "same", OLD), event("newer", "here", NEW), event("older", "here", OLD), event("mine", "mine", OLD)],
            vec![note("older", "here", OLD), note("newer", "here", NEW), note("mine", "mine", OLD)],
        );
        here.notes.notes[0].geometry.x = 111;
        here.settings.note_opacity = 0.7;
        let there = data(
            vec![event("new", "new", OLD), event("same", "same", OLD), event("newer", "there", OLD), event("older", "there", NEW)],
            vec![note("older", "there", NEW), note("newer", "there", OLD), note("new", "new", OLD)],
        );
        let found = read(&encode(&there, None).unwrap()).unwrap();
        let changes = merge(&mut here, &found).unwrap();
        assert_eq!(changes, Changes { added_events: 1, updated_events: 1, added_notes: 1, updated_notes: 1 });
        let titles: Vec<_> = here.events.events.iter().map(|e| (e.id.as_str(), e.title.as_str())).collect();
        assert_eq!(titles, [("same", "same"), ("newer", "here"), ("older", "there"), ("mine", "mine"), ("new", "new")]);
        let texts: Vec<_> = here.notes.notes.iter().map(|n| (n.id.as_str(), n.content.as_str())).collect();
        assert_eq!(texts, [("older", "there"), ("newer", "here"), ("mine", "mine"), ("new", "new")]);
        assert_eq!(here.notes.notes[0].geometry.x, 111, "the note stays where it is on this desktop");
        assert_eq!(here.settings.note_opacity, 0.7);

        assert!(merge(&mut here, &found).unwrap().none(), "a second time changes nothing");
    }

    #[test]
    fn there_and_back_makes_both_sides_the_same() {
        let mut here = data(vec![event("a", "here", NEW), event("b", "here", OLD)], vec![note("n", "here", OLD)]);
        let mut there = data(vec![event("b", "there", NEW), event("c", "there", OLD)], vec![note("m", "there", OLD)]);
        merge(&mut here, &read(&encode(&there, None).unwrap()).unwrap()).unwrap();
        replace(&mut there, &read(&encode(&here, None).unwrap()).unwrap());
        assert_eq!((&here.events, &here.notes), (&there.events, &there.notes));
        assert_eq!(here.events.events.len(), 3);
    }

    #[test]
    fn a_time_that_is_none_is_never_later() {
        assert!(is_later(NEW, OLD) && !is_later(OLD, NEW) && !is_later(NEW, NEW));
        for odd in ["", "z", "9999", "2026-13-21T08:30:00Z", "2026-12-21 08:30:00Z", "2026-12-21T08:30:0xZ", "２０26-12-21T08:30Z"] {
            assert!(!is_later(odd, OLD) && is_later(OLD, odd), "{odd}");
        }
        assert!(is_utc_time(&model::now_iso()));
    }

    #[test]
    fn a_merge_that_would_be_too_much_is_refused() {
        let many = |prefix: &str| (0..6_000).map(|i| event(&format!("{prefix}{i}"), "x", OLD)).collect();
        let mut here = data(many("a"), vec![]);
        let found = read(&encode(&data(many("b"), vec![]), None).unwrap()).unwrap();
        assert_eq!(merge(&mut here, &found).unwrap_err().why, "事件超過 10,000 個");
    }

    #[test]
    fn a_flaw_names_the_item() {
        let odd = Event { category: Some("birthday".into()), ..event("a", "生日快樂", OLD) };
        let flaw = check(&[odd], [].iter()).unwrap_err();
        assert_eq!((flaw.item.as_str(), flaw.why), ("事件「生日快樂」", "類別不正確"));
        let odd = Note { color: "red".into(), ..note("a", "\n第一行\n第二行", OLD) };
        assert_eq!(check(&[], [odd].iter()).unwrap_err().item, "便條「第一行」");
    }
}
