//! Data stored in events.json, notes.json and settings.json, plus the checks
//! applied to anything the pages send in.

use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::occurrences;
use crate::store::Document;

pub const NOTE_COLORS: [&str; 8] = ["yellow", "green", "pink", "purple", "blue", "orange", "gray", "charcoal"];
pub const DEFAULT_NOTE_COLOR: &str = "yellow";

/// Event categories, in the order the editor lists them; on the calendar,
/// a day shows the first of its categories in this order. Their names,
/// colours and icons are in `src/shared/categories.ts`.
pub const EVENT_CATEGORIES: [&str; 11] =
    ["important", "holiday", "travel", "fun", "party", "medical", "business", "work", "todo", "shopping", "personal"];

/// The values of `Event::repeat`.
pub const MONTHLY: &str = "monthly";
pub const YEARLY: &str = "yearly";

pub const MAX_TITLE_CHARS: usize = 200;
pub const MAX_EVENT_NOTE_CHARS: usize = 2_000;
pub const MAX_NOTE_CHARS: usize = 100_000;

// ---------------------------------------------------------------- events

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Event {
    pub id: String,
    /// The (first) day: a local date, `YYYY-MM-DD`; no time-zone conversion.
    pub date: String,
    /// The last day of a multi-day event, included; none for one day.
    #[serde(default)]
    pub end_date: Option<String>,
    /// `MONTHLY`, `YEARLY`, or none. A value this version does not know
    /// (from a hand-edited file) is kept and taken as none.
    #[serde(default)]
    pub repeat: Option<String>,
    /// `HH:mm` (on each day of the event), or none for an all-day event.
    pub time: Option<String>,
    pub title: String,
    pub note: Option<String>,
    /// One of `EVENT_CATEGORIES`, or none. An id this version does not know
    /// (from a hand-edited file) is kept when the file is read and shown as
    /// no category; saving the event from the editor clears it.
    #[serde(default)]
    pub category: Option<String>,
    /// Part of the file format, not used by this app: only kept.
    #[serde(default = "default_notify")]
    pub notify: bool,
    pub created_at: String,
    pub updated_at: String,
}

fn default_notify() -> bool {
    true
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EventsFile {
    #[serde(default)]
    pub events: Vec<Event>,
}

impl Document for EventsFile {
    const FILE: &'static str = "events.json";
    const VERSION: u32 = 4;

    fn upgrade(from: u32, value: Value) -> Result<Value, String> {
        // Fields each version added, and what older events get for them.
        // Version 4 also added the value `MONTHLY` of `repeat`.
        let added: &[(&str, Value)] = match from {
            1 => &[("category", Value::Null)],
            2 => &[("endDate", Value::Null), ("repeat", Value::Null)],
            3 => &[("notify", Value::Bool(true))],
            _ => return Err(format!("no upgrade from version {from}")),
        };
        Ok(with_fields(value, "events", added))
    }
}

/// Adds the fields `added` to each item of the list `list` that lacks them.
fn with_fields(mut value: Value, list: &str, added: &[(&str, Value)]) -> Value {
    if let Some(items) = value.get_mut(list).and_then(Value::as_array_mut) {
        for item in items.iter_mut().filter_map(Value::as_object_mut) {
            for (field, default) in added {
                item.entry(*field).or_insert_with(|| default.clone());
            }
        }
    }
    value
}

/// What the event editor sends: no id for a new event.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EventInput {
    pub id: Option<String>,
    pub date: String,
    #[serde(default)]
    pub end_date: Option<String>,
    #[serde(default)]
    pub repeat: Option<String>,
    pub time: Option<String>,
    pub title: String,
    pub note: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
}

impl EventInput {
    /// Trims the text fields and checks every field.
    pub fn validated(self) -> Result<EventInput, String> {
        if !is_date(&self.date) {
            return Err(format!("日期格式不正確：{}", self.date));
        }
        // A year typed as "26" arrives as 0026.
        if self.date.starts_with('0') {
            return Err("年份請輸入完整的四位數".into());
        }
        // An end on the first day is a one-day event.
        let end_date = self.end_date.filter(|end| !end.is_empty() && *end != self.date);
        if let Some(end) = &end_date {
            if !is_date(end) {
                return Err(format!("日期格式不正確：{end}"));
            }
            if *end < self.date {
                return Err("結束日不能早於開始日".into());
            }
        }
        let repeat = self.repeat.filter(|r| !r.is_empty());
        let lasts_into_next = |overlaps: fn(&str, &str) -> bool| {
            end_date.as_ref().is_some_and(|end| overlaps(&self.date, end))
        };
        match repeat.as_deref() {
            None => {}
            Some(MONTHLY) if lasts_into_next(occurrences::overlaps_next_month) => {
                return Err("每月循環的事件，長度不能超過一個月".into());
            }
            Some(YEARLY) if lasts_into_next(occurrences::overlaps_next_year) => {
                return Err("每年循環的事件，長度不能超過一年".into());
            }
            Some(MONTHLY | YEARLY) => {}
            Some(other) => return Err(format!("沒有這種循環方式：{other}")),
        }
        let time = self.time.map(|t| t.trim().to_string()).filter(|t| !t.is_empty());
        if let Some(t) = &time {
            if !is_time(t) {
                return Err(format!("時間格式不正確：{t}"));
            }
        }
        let title = self.title.trim().to_string();
        if title.is_empty() {
            return Err("標題不能空白".into());
        }
        if title.chars().count() > MAX_TITLE_CHARS {
            return Err(format!("標題最多 {MAX_TITLE_CHARS} 個字"));
        }
        let note = self.note.map(|n| n.trim().to_string()).filter(|n| !n.is_empty());
        if note.as_ref().is_some_and(|n| n.chars().count() > MAX_EVENT_NOTE_CHARS) {
            return Err(format!("備註最多 {MAX_EVENT_NOTE_CHARS} 個字"));
        }
        let category = self.category.filter(|c| !c.is_empty());
        if let Some(c) = &category {
            if !EVENT_CATEGORIES.contains(&c.as_str()) {
                return Err(format!("沒有這個類別：{c}"));
            }
        }
        Ok(EventInput { id: self.id, date: self.date, end_date, repeat, time, title, note, category })
    }
}

/// `YYYY-MM-DD` naming a real day (leap years included).
pub fn is_date(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return false;
    }
    let (Some(y), Some(m), Some(d)) = (digits(&s[0..4]), digits(&s[5..7]), digits(&s[8..10])) else {
        return false;
    };
    (1..=12).contains(&m) && (1..=days_in_month(y, m)).contains(&d)
}

/// `month` is 1 to 12.
pub fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        4 | 6 | 9 | 11 => 30,
        2 if is_leap(year) => 29,
        2 => 28,
        _ => 31,
    }
}

pub fn is_leap(year: u32) -> bool {
    (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400)
}

/// `HH:mm`, 00:00 to 23:59.
pub fn is_time(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 5 || b[2] != b':' {
        return false;
    }
    matches!((digits(&s[0..2]), digits(&s[3..5])), (Some(h), Some(m)) if h < 24 && m < 60)
}

fn digits(s: &str) -> Option<u32> {
    if s.bytes().all(|c| c.is_ascii_digit()) { s.parse().ok() } else { None }
}

// ---------------------------------------------------------------- notes

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Note {
    pub id: String,
    /// Markdown subset: `**bold**`, `[text](url)`, line breaks, escapes, and
    /// list marks at the start of a line (see `src/shared/markdown.ts`).
    #[serde(default)]
    pub content: String,
    #[serde(default = "default_note_color")]
    pub color: String,
    /// Part of the file format, not used by this app: only kept.
    #[serde(default)]
    pub hide_from_widget: bool,
    #[serde(flatten)]
    pub geometry: Geometry,
    pub created_at: String,
    pub updated_at: String,
}

fn default_note_color() -> String {
    DEFAULT_NOTE_COLOR.into()
}

pub fn is_note_color(color: &str) -> bool {
    NOTE_COLORS.contains(&color)
}

/// The links a note may open: http, https and mailto, without spaces.
pub fn is_safe_link(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    let rest = ["https://", "http://", "mailto:"].iter().find_map(|p| lower.strip_prefix(p));
    matches!(rest, Some(r) if !r.is_empty()) && !url.chars().any(|c| c.is_whitespace() || c.is_control())
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NotesFile {
    #[serde(default)]
    pub notes: Vec<Note>,
}

impl Document for NotesFile {
    const FILE: &'static str = "notes.json";
    const VERSION: u32 = 2;

    /// Version 2 also added the list marks in `content`; older text stays as
    /// it is.
    fn upgrade(from: u32, value: Value) -> Result<Value, String> {
        match from {
            1 => Ok(with_fields(value, "notes", &[("hideFromWidget", Value::Bool(false))])),
            _ => Err(format!("no upgrade from version {from}")),
        }
    }
}

// ---------------------------------------------------------------- settings

/// Window position in physical (screen) pixels, size in logical pixels.
/// Missing fields (a hand-edited file) take the calendar's defaults.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Geometry {
    pub x: i32,
    pub y: i32,
    pub width: f64,
    pub height: f64,
}

/// The calendar's place and size on the first launch. 190 × 180 is the size
/// the user chose for daily use (was 260 × 250).
impl Default for Geometry {
    fn default() -> Self {
        Self { x: 40, y: 60, width: 190.0, height: 180.0 }
    }
}

pub const NOTE_SIZE: (f64, f64) = (240.0, 240.0);
pub const MIN_WINDOW_SIZE: (f64, f64) = (160.0, 120.0);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CalendarSettings {
    #[serde(flatten)]
    pub geometry: Geometry,
    pub opacity: f64,
}

impl Default for CalendarSettings {
    fn default() -> Self {
        Self { geometry: Geometry::default(), opacity: 0.8 }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// First launch is unlocked, so the windows can be placed.
    pub locked: bool,
    pub calendar: CalendarSettings,
    pub note_opacity: f64,
    pub holidays: HolidaySettings,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            locked: false,
            calendar: CalendarSettings::default(),
            note_opacity: 1.0,
            holidays: HolidaySettings::default(),
        }
    }
}

/// Whose public holidays the calendar shows. A file from before there were
/// any (0.5.0) has no such field: both.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HolidaySettings {
    pub taiwan: bool,
    pub japan: bool,
}

impl Default for HolidaySettings {
    fn default() -> Self {
        Self { taiwan: true, japan: true }
    }
}

impl Document for Settings {
    const FILE: &'static str = "settings.json";
    const VERSION: u32 = 1;
}

// ---------------------------------------------------------------- ids and time

/// A short unique id: milliseconds since 1970 plus a per-run counter, in hex.
/// Only letters and digits, so it is safe inside a window label.
pub fn new_id() -> String {
    static COUNTER: AtomicU32 = AtomicU32::new(0);
    let ms = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis();
    format!("{ms:x}{:04x}", COUNTER.fetch_add(1, Ordering::Relaxed) & 0xffff)
}

/// Current UTC time as `YYYY-MM-DDTHH:MM:SSZ`.
pub fn now_iso() -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() as i64;
    iso_from_unix(secs)
}

/// Compact UTC stamp for file names: `YYYYMMDDTHHMMSSZ`.
pub fn now_compact() -> String {
    now_iso().replace(['-', ':'], "")
}

/// When this program was built, in seconds since 1970 (see build.rs).
const BUILD_TIME: i64 = match i64::from_str_radix(env!("DESKPEBBLE_BUILD_TIME"), 10) {
    Ok(secs) => secs,
    Err(_) => panic!("DESKPEBBLE_BUILD_TIME is not a number"),
};

/// The day this program was built, in Taiwan time: `YYYY-MM-DD`.
pub fn build_date() -> String {
    taiwan_date(BUILD_TIME)
}

/// The date in Taiwan (UTC+8, no summer time) at a Unix time.
fn taiwan_date(secs: i64) -> String {
    iso_date_from_unix(secs + 8 * 3600)
}

/// Today in Taiwan: `YYYY-MM-DD`.
pub fn today_in_taiwan() -> String {
    taiwan_date(SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() as i64)
}

/// The UTC date at a Unix time: `YYYY-MM-DD`.
pub fn iso_date_from_unix(secs: i64) -> String {
    let mut iso = iso_from_unix(secs);
    iso.truncate("YYYY-MM-DD".len());
    iso
}

fn iso_from_unix(secs: i64) -> String {
    let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    // Civil-from-days, Howard Hinnant's algorithm.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem / 60 % 60, rem % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_safe_links_open() {
        assert!(is_safe_link("https://example.com/a?b=1"));
        assert!(is_safe_link("HTTP://EXAMPLE.COM"));
        assert!(is_safe_link("mailto:me@example.com"));
        assert!(!is_safe_link("https://"));
        assert!(!is_safe_link("javascript:alert(1)"));
        assert!(!is_safe_link("file:///etc/passwd"));
        assert!(!is_safe_link("https://a b.com"));
        assert!(!is_safe_link("https://a.com/\nx"));
    }

    #[test]
    fn dates() {
        assert!(is_date("2026-12-14"));
        assert!(is_date("2024-02-29"));
        assert!(!is_date("2026-02-29"));
        assert!(is_date("2000-02-29"));
        assert!(!is_date("1900-02-29"));
        assert!(!is_date("2026-13-01"));
        assert!(!is_date("2026-04-31"));
        assert!(!is_date("2026-1-01"));
        assert!(!is_date("2026/01/01"));
        assert!(!is_date("２０２６-01-01"));
    }

    #[test]
    fn times() {
        assert!(is_time("00:00"));
        assert!(is_time("23:59"));
        assert!(!is_time("24:00"));
        assert!(!is_time("12:60"));
        assert!(!is_time("9:30"));
        assert!(!is_time("09-30"));
    }

    fn input(title: &str, time: Option<&str>) -> EventInput {
        EventInput {
            id: None,
            date: "2026-12-14".into(),
            end_date: None,
            repeat: None,
            time: time.map(Into::into),
            title: title.into(),
            note: Some("  ".into()),
            category: None,
        }
    }

    #[test]
    fn event_category_is_checked() {
        let with = |c: &str| EventInput { category: Some(c.into()), ..input("x", None) };
        assert_eq!(with("travel").validated().unwrap().category.as_deref(), Some("travel"));
        assert_eq!(with("").validated().unwrap().category, None);
        assert!(with("Travel").validated().is_err());
        assert!(with("birthday").validated().is_err());
        assert!(EVENT_CATEGORIES.iter().all(|c| with(c).validated().is_ok()));
    }

    #[test]
    fn events_file_from_version_1_gets_no_categories() {
        let v1 = serde_json::json!({
            "events": [
                { "id": "a", "date": "2026-12-14", "time": null, "title": "t", "note": null,
                  "createdAt": "c", "updatedAt": "u" },
                { "id": "b", "date": "2026-12-15", "time": null, "title": "t", "note": null,
                  "category": "travel", "createdAt": "c", "updatedAt": "u" }
            ]
        });
        let v2 = EventsFile::upgrade(1, v1).unwrap();
        assert_eq!(v2["events"][0]["category"], Value::Null);
        assert_eq!(v2["events"][1]["category"], "travel", "a value already there is kept");
        let file: EventsFile = serde_json::from_value(v2).unwrap();
        assert_eq!(file.events[0].category, None);
    }

    #[test]
    fn events_file_from_version_2_gets_one_day_events_that_do_not_repeat() {
        let v2 = serde_json::json!({
            "events": [
                { "id": "a", "date": "2026-12-14", "time": null, "title": "t", "note": null,
                  "category": "travel", "createdAt": "c", "updatedAt": "u" }
            ]
        });
        let v3 = EventsFile::upgrade(2, v2).unwrap();
        assert_eq!(v3["events"][0]["endDate"], Value::Null);
        assert_eq!(v3["events"][0]["repeat"], Value::Null);
        let file: EventsFile = serde_json::from_value(v3).unwrap();
        assert_eq!((&file.events[0].end_date, &file.events[0].repeat), (&None, &None));
        assert_eq!(file.events[0].category.as_deref(), Some("travel"), "the rest is kept");
    }

    #[test]
    fn events_file_from_version_3_gets_the_kept_field() {
        let v3 = serde_json::json!({
            "events": [
                { "id": "a", "date": "2026-12-14", "endDate": null, "repeat": "yearly", "time": null, "title": "t",
                  "note": null, "category": null, "createdAt": "c", "updatedAt": "u" },
                { "id": "b", "date": "2026-12-14", "title": "t", "notify": false, "createdAt": "c", "updatedAt": "u" }
            ]
        });
        let file: EventsFile = serde_json::from_value(EventsFile::upgrade(3, v3).unwrap()).unwrap();
        assert!(file.events[0].notify);
        assert_eq!(file.events[0].repeat.as_deref(), Some(YEARLY), "the rest is kept");
        assert!(!file.events[1].notify, "a value already there is kept");
        assert!(EventsFile::upgrade(4, serde_json::json!({})).is_err());
    }

    #[test]
    fn notes_file_from_version_1_keeps_its_text() {
        let v1 = serde_json::json!({
            "notes": [{ "id": "a", "content": "- 牛奶", "color": "pink", "x": 5, "y": 6, "width": 200, "height": 210,
                        "createdAt": "c", "updatedAt": "u" }]
        });
        let file: NotesFile = serde_json::from_value(NotesFile::upgrade(1, v1).unwrap()).unwrap();
        let note = &file.notes[0];
        assert_eq!((note.content.as_str(), note.hide_from_widget), ("- 牛奶", false));
        assert_eq!(note.geometry, Geometry { x: 5, y: 6, width: 200.0, height: 210.0 });
        assert!(NotesFile::upgrade(2, serde_json::json!({})).is_err());
    }

    #[test]
    fn a_two_digit_year_is_refused() {
        let on = |date: &str| EventInput { date: date.into(), ..input("x", None) }.validated();
        assert!(on("0026-12-14").is_err());
        assert!(on("1926-12-14").is_ok());
    }

    #[test]
    fn event_end_date_is_checked() {
        let until = |end: &str| EventInput { end_date: Some(end.into()), ..input("x", None) }.validated();
        assert_eq!(until("2026-12-31").unwrap().end_date.as_deref(), Some("2026-12-31"));
        assert_eq!(until("2027-01-02").unwrap().end_date.as_deref(), Some("2027-01-02"));
        assert_eq!(until("2026-12-14").unwrap().end_date, None, "one day");
        assert_eq!(until("").unwrap().end_date, None);
        assert!(until("2026-12-13").is_err());
        assert!(until("2026-12-32").is_err());
    }

    #[test]
    fn event_repeat_is_checked() {
        let repeat = |repeat: &str, end: Option<&str>| {
            EventInput { repeat: Some(repeat.into()), end_date: end.map(Into::into), ..input("x", None) }.validated()
        };
        assert_eq!(repeat("yearly", None).unwrap().repeat.as_deref(), Some("yearly"));
        assert_eq!(repeat("", None).unwrap().repeat, None);
        assert!(repeat("weekly", None).is_err());
        // Up to the day before it starts again.
        assert!(repeat("yearly", Some("2027-12-13")).is_ok());
        assert!(repeat("yearly", Some("2027-12-14")).is_err());
        assert!(repeat("", Some("2028-12-14")).is_ok(), "without repeating, any length");
        assert_eq!(repeat("monthly", None).unwrap().repeat.as_deref(), Some("monthly"));
        assert!(repeat("monthly", Some("2027-01-13")).is_ok());
        assert!(repeat("monthly", Some("2027-01-14")).is_err());
    }

    #[test]
    fn event_input_is_trimmed_and_checked() {
        let ok = input("  牙醫 ", Some(" ")).validated().unwrap();
        assert_eq!(ok.title, "牙醫");
        assert_eq!(ok.time, None);
        assert_eq!(ok.note, None);
        assert!(input("   ", None).validated().is_err());
        assert!(input("x", Some("25:00")).validated().is_err());
        assert!(input(&"字".repeat(201), None).validated().is_err());
        assert!(input(&"字".repeat(200), Some("14:30")).validated().is_ok());
    }

    #[test]
    fn ids_are_unique_and_label_safe() {
        let a = new_id();
        let b = new_id();
        assert_ne!(a, b);
        assert!(a.chars().all(|c| c.is_ascii_alphanumeric()));
    }

    #[test]
    fn iso_time() {
        assert_eq!(iso_from_unix(0), "1970-01-01T00:00:00Z");
        assert_eq!(iso_from_unix(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(iso_from_unix(1_797_206_400), "2026-12-14T00:00:00Z");
    }

    #[test]
    fn build_dates_are_in_taiwan_time() {
        // 2026-12-14T16:00:00Z is midnight in Taiwan.
        assert_eq!(taiwan_date(1_797_264_000 - 1), "2026-12-14");
        assert_eq!(taiwan_date(1_797_264_000), "2026-12-15");
        assert!(is_date(&build_date()));
        assert!(build_date().as_str() >= "2026-12-22");
    }

    #[test]
    fn settings_fill_missing_fields() {
        let s: Settings = serde_json::from_str(r#"{"locked": true}"#).unwrap();
        assert!(s.locked);
        assert_eq!(s.calendar, CalendarSettings::default());
        assert_eq!(s.note_opacity, 1.0);
    }

    #[test]
    fn default_calendar_size_is_the_chosen_one_and_not_below_the_minimum() {
        let g = Geometry::default();
        assert_eq!((g.width, g.height), (190.0, 180.0));
        assert!(g.width >= MIN_WINDOW_SIZE.0 && g.height >= MIN_WINDOW_SIZE.1);
    }

    #[test]
    fn note_json_matches_the_plan() {
        let note = Note {
            id: "a1".into(),
            content: "**採買**".into(),
            color: "yellow".into(),
            hide_from_widget: true,
            geometry: Geometry { x: 1200, y: 80, width: 240.0, height: 240.0 },
            created_at: "c".into(),
            updated_at: "u".into(),
        };
        let v = serde_json::to_value(&note).unwrap();
        assert_eq!(v["x"], 1200);
        assert_eq!(v["width"], 240.0);
        assert_eq!(v["createdAt"], "c");
        assert_eq!(v["hideFromWidget"], true);
        let back: Note = serde_json::from_value(v).unwrap();
        assert_eq!(back, note);
    }
}
