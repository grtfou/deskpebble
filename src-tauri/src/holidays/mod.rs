//! Public holidays of Taiwan and Japan: which days the calendar marks, and
//! keeping them up to date.
//!
//! Each year of each country comes from the first of these that has it:
//! 1. what was fetched from the government (`holidays.json`);
//! 2. the official files built into the app (`data/`);
//! 3. the rules in the law (`rules.rs`), up to 2050: a forecast.
//!
//! Fetching (`source.rs`) happens when the user asks for it, and by itself
//! on a few days in November and December. What comes by itself is used only
//! when two fetches on different days agree.

mod rules;
mod source;

use std::borrow::Cow;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};

use crate::applog::{self, log_error};
use crate::model::{self, HolidaySettings};
use crate::state::AppState;
use crate::store::Document;
use crate::{desktop, popups, tray};
use rules::{Day, Days};
use source::{Problem, Years};

pub use source::Why;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Country {
    Taiwan,
    Japan,
}

const COUNTRIES: [Country; 2] = [Country::Taiwan, Country::Japan];

impl Country {
    fn name(self) -> &'static str {
        match self {
            Country::Taiwan => "台灣",
            Country::Japan => "日本",
        }
    }
}

/// A holiday, for the pages.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Holiday {
    date: String,
    country: Country,
    name: String,
    /// Worked out by the rules; not announced yet.
    forecast: bool,
}

// ---------------------------------------------------------------- data

/// What was fetched. Nothing in it is the user's own: without the file, the
/// built-in data is used until the next update.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HolidaysFile {
    taiwan: Record,
    japan: Record,
}

impl Document for HolidaysFile {
    const FILE: &'static str = "holidays.json";
    const VERSION: u32 = 1;
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Record {
    /// The official days off in use, by year.
    years: Years,
    /// The latest fetch, until another one on a later day agrees with it.
    unconfirmed: Option<Fetched>,
    /// The last day DeskPebble tried by itself, whatever came of it.
    last_try: Option<String>,
    /// The latest year that two fetches agreed on.
    confirmed: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Fetched {
    on: String,
    years: Years,
}

impl HolidaysFile {
    fn of(&self, country: Country) -> &Record {
        match country {
            Country::Taiwan => &self.taiwan,
            Country::Japan => &self.japan,
        }
    }

    fn of_mut(&mut self, country: Country) -> &mut Record {
        match country {
            Country::Taiwan => &mut self.taiwan,
            Country::Japan => &mut self.japan,
        }
    }
}

/// The official files that are part of the app, exactly as published.
fn builtin(country: Country) -> &'static Years {
    static TAIWAN: OnceLock<Years> = OnceLock::new();
    static JAPAN: OnceLock<Years> = OnceLock::new();
    // The tests read the same files, so this cannot fail in a release.
    const GOOD: &str = "a built-in holiday file is damaged";
    match country {
        Country::Taiwan => TAIWAN.get_or_init(|| {
            let files: [(u32, &[u8]); 2] =
                [(2026, include_bytes!("data/tw-2026.csv")), (2027, include_bytes!("data/tw-2027.csv"))];
            files.into_iter().map(|(year, file)| (year, source::read_taiwan(file, year).expect(GOOD))).collect()
        }),
        Country::Japan => JAPAN.get_or_init(|| {
            let mut years = source::read_japan(include_bytes!("data/jp.csv")).expect(GOOD);
            years.retain(|year, _| rules::YEARS.contains(year));
            years
        }),
    }
}

/// A year's days off, and whether they are only a forecast.
fn days_of(record: &Record, country: Country, year: u32) -> (Cow<'_, Days>, bool) {
    if let Some(days) = record.years.get(&year).or_else(|| builtin(country).get(&year)) {
        return (Cow::Borrowed(days), false);
    }
    let days = match country {
        Country::Taiwan => rules::taiwan(year),
        Country::Japan => rules::japan(year),
    };
    (Cow::Owned(days.unwrap_or_default()), true)
}

/// The holidays from `from` to `to` (inclusive, `YYYY-MM-DD`) of the
/// countries that are switched on, by date, Taiwan first.
pub fn between(file: &HolidaysFile, show: HolidaySettings, from: &str, to: &str) -> Vec<Holiday> {
    let year = |date: &str| Day::from_iso(date).and_then(|_| date[..4].parse::<u32>().ok());
    let (Some(first), Some(last)) = (year(from), year(to)) else { return vec![] };
    let mut list = Vec::new();
    for country in COUNTRIES {
        let on = match country {
            Country::Taiwan => show.taiwan,
            Country::Japan => show.japan,
        };
        for year in (first..=last).filter(|y| on && rules::YEARS.contains(y)) {
            let (days, forecast) = days_of(file.of(country), country, year);
            list.extend(days.iter().filter(|(date, _)| (from..=to).contains(&date.as_str())).map(|(date, name)| {
                Holiday { date: date.clone(), country, name: name.clone(), forecast }
            }));
        }
    }
    // Stable, so Taiwan stays in front on the same day.
    list.sort_by(|a, b| a.date.cmp(&b.date));
    list
}

// ---------------------------------------------------------------- updating

/// DeskPebble updates by itself only in November and December, when both
/// countries have announced the next year.
fn in_update_season(today: &str) -> bool {
    matches!(today.get(5..7), Some("11" | "12"))
}

/// Whether to fetch by itself today: on 1 November and every 7 days after
/// it, or later if DeskPebble was not running or the fetch failed, at most
/// once a day, until the next year is confirmed.
fn is_due(record: &Record, today: &str) -> bool {
    let Some(day) = Day::from_iso(today).filter(|_| in_update_season(today)) else { return false };
    let Ok(year) = today[..4].parse::<u32>() else { return false };
    let first = Day::new(year, 11, 1);
    let update_day = first.plus(day.days_since(first) / 7 * 7).iso();
    let fetched = record.unconfirmed.as_ref().is_some_and(|f| f.on >= update_day);
    record.confirmed.is_none_or(|y| y <= year) && record.last_try.as_deref() != Some(today) && !fetched
}

/// What came of an update that worked.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Outcome {
    /// The calendar shows other days than before.
    Changed,
    /// It shows the same.
    Same,
}

type Outcomes = Vec<(Country, Result<Outcome, Problem>)>;

/// Puts fetched data to use: at once when the user asked for it, otherwise
/// when an earlier day's fetch was the same.
fn apply(record: &mut Record, country: Country, years: Years, today: &str, why: Why) -> Outcome {
    let agreed = record.unconfirmed.as_ref().is_some_and(|f| f.on.as_str() < today && f.years == years);
    let mut outcome = Outcome::Same;
    if agreed || why == Why::UserAsked {
        for (year, days) in &years {
            let (shown, forecast) = days_of(record, country, *year);
            if forecast || *shown != *days {
                outcome = Outcome::Changed;
            }
            record.years.insert(*year, days.clone());
        }
    }
    if agreed && in_update_season(today) {
        record.confirmed = years.keys().next_back().copied();
        record.unconfirmed = None;
    } else {
        record.unconfirmed = Some(Fetched { on: today.into(), years });
    }
    outcome
}

/// Fetches, checks and stores the holidays: both countries when the user
/// asked, otherwise those that are due.
fn run(
    state: &AppState,
    today: &str,
    why: Why,
    get: &(dyn Fn(&str) -> Result<Vec<u8>, Problem> + Sync),
) -> Outcomes {
    let wanted: Vec<Country> = {
        let file = state.holidays.lock().unwrap();
        COUNTRIES.into_iter().filter(|c| why == Why::UserAsked || is_due(file.of(*c), today)).collect()
    };
    if wanted.is_empty() {
        return vec![];
    }
    // Both at once: a slow site holds up only itself.
    let fetched: Vec<(Country, Result<Years, Problem>)> = std::thread::scope(|scope| {
        let running: Vec<_> =
            wanted.iter().map(|&c| (c, scope.spawn(move || source::fetch(c, today, &|url| get(url))))).collect();
        running.into_iter().map(|(c, thread)| (c, thread.join().unwrap())).collect()
    });
    let saved = state.try_update(&state.holidays, |file| {
        Ok(fetched
            .into_iter()
            .map(|(country, result)| {
                let record = file.of_mut(country);
                if why == Why::UpdateDay {
                    record.last_try = Some(today.into());
                }
                (country, result.map(|years| apply(record, country, years, today, why)))
            })
            .collect())
    });
    // Not written (already in the log): nothing has changed.
    saved.unwrap_or_else(|_| wanted.into_iter().map(|c| (c, Err(Problem::NotSaved))).collect())
}

/// Set while an update runs: only one at a time.
static UPDATING: AtomicBool = AtomicBool::new(false);

pub fn is_updating() -> bool {
    UPDATING.load(Ordering::Relaxed)
}

/// How long an update by itself waits first: right after logging in or
/// waking up, the network may not be there yet, and a failure would use up
/// the day's only try.
const NETWORK_WAIT: Duration = Duration::from_secs(60);

/// The calendar has started, or a new day has: if today is a day for it,
/// fetch in a minute (`run` then checks again).
pub fn day_started(app: &AppHandle) {
    let today = model::today_in_taiwan();
    let due = {
        let state = app.state::<AppState>();
        let file = state.holidays.lock().unwrap();
        COUNTRIES.into_iter().any(|c| is_due(file.of(c), &today))
    };
    if due {
        let app = app.clone();
        std::thread::spawn(move || {
            std::thread::sleep(NETWORK_WAIT);
            update(&app, Why::UpdateDay);
        });
    }
}

/// Updates the holidays, on its own thread. If the user asked for it, they
/// hear what came of it: a toast, or for a failure a dialog that stays.
pub fn update(app: &AppHandle, why: Why) {
    if UPDATING.swap(true, Ordering::Relaxed) {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        tray::show_holiday_update(&app);
        let today = model::today_in_taiwan();
        let outcomes = run(&app.state::<AppState>(), &today, why, &|url| source::download(url, why, &today));
        UPDATING.store(false, Ordering::Relaxed);
        tray::show_holiday_update(&app);

        for (country, result) in &outcomes {
            if let Err(problem) = result {
                log_error!("cannot update the holidays of {country:?}: {problem:?}");
            }
        }
        let changed = outcomes.iter().any(|(_, r)| *r == Ok(Outcome::Changed));
        if changed {
            let _ = app.emit("holidays-changed", ());
        }
        if why != Why::UserAsked {
            return;
        }
        if let Some(text) = failure_text(&outcomes, &applog::path_text()) {
            desktop::show_info(&app, "國定假日更新失敗", &text);
        } else if let Some(calendar) = app.get_webview_window(crate::window_manager::CALENDAR) {
            let text = if changed { "已更新國定假日" } else { "國定假日沒有變動" };
            if let Err(err) = popups::show_toast(&app, &calendar, text) {
                log_error!("cannot show the toast: {err}");
            }
        }
    });
}

/// What the dialog says when a country failed: what happened to each, and
/// what the user can do. A government that changes its files needs a new
/// version of DeskPebble, so that must not go unnoticed.
fn failure_text(outcomes: &Outcomes, log: &str) -> Option<String> {
    let (mut offline, mut unexpected, mut failed) = (false, false, false);
    let mut lines: Vec<String> = Vec::new();
    for (country, result) in outcomes {
        let text = match result {
            Ok(Outcome::Changed) => "已更新。".to_string(),
            Ok(Outcome::Same) => "沒有變動。".to_string(),
            Err(Problem::NoConnection(_)) => {
                offline = true;
                "連不上政府網站，或網站暫時故障。".to_string()
            }
            Err(Problem::NotSaved) => {
                failed = true;
                "無法存檔，請確認磁碟空間足夠。".to_string()
            }
            Err(Problem::NoCurl(_)) => {
                unexpected = true;
                "無法使用系統內建的下載工具（curl）。".to_string()
            }
            Err(Problem::Unexpected(reason)) => {
                unexpected = true;
                format!("政府網站的資料和以前不同：{reason}。")
            }
        };
        lines.push(format!("{}：{text}", country.name()));
    }
    if !offline && !unexpected && !failed {
        return None;
    }
    lines.push("\n沒有更新到的部分，日曆保留原本的假日。".into());
    if offline {
        lines.push("\n請確認網路正常，稍後再按一次「立即更新」。".into());
    }
    if unexpected {
        lines.push("\nDeskPebble 可能要更新到新版，才能修正這個問題。".into());
    }
    lines.push(format!("\n詳細原因在紀錄檔：\n{log}"));
    Some(lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOTH: HolidaySettings = HolidaySettings { taiwan: true, japan: true };

    /// "MM-DD country name", with "?" behind a forecast.
    fn shown(file: &HolidaysFile, show: HolidaySettings, from: &str, to: &str) -> Vec<String> {
        between(file, show, from, to)
            .iter()
            .map(|h| format!("{} {} {}{}", &h.date[5..], h.country.name(), h.name, if h.forecast { "?" } else { "" }))
            .collect()
    }

    fn state(name: &str) -> (AppState, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!("deskpebble-holidays-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        (AppState::load(&dir).unwrap(), dir)
    }

    /// The saved files, with one Taiwanese holiday renamed.
    fn renamed(url: &str) -> Result<Vec<u8>, Problem> {
        let bytes = source::tests::saved(url)?;
        Ok(match String::from_utf8(bytes) {
            Ok(text) => text.replace("行憲紀念日", "新的節日").into_bytes(),
            Err(err) => err.into_bytes(),
        })
    }

    #[test]
    fn official_years_then_a_forecast() {
        let none = HolidaysFile::default();
        assert_eq!(
            shown(&none, BOTH, "2026-12-27", "2027-02-06"),
            [
                "01-01 台灣 開國紀念日",
                "01-01 日本 元日",
                "01-11 日本 成人の日",
                "02-04 台灣 小年夜",
                "02-05 台灣 農曆除夕",
                "02-06 台灣 春節",
            ]
        );
        assert_eq!(shown(&none, BOTH, "2028-10-08", "2028-10-10"), ["10-09 日本 スポーツの日?", "10-10 台灣 國慶日?"]);
        let japan = HolidaySettings { taiwan: false, japan: true };
        assert_eq!(shown(&none, japan, "2027-01-01", "2027-01-01"), ["01-01 日本 元日"]);
        let neither = HolidaySettings { taiwan: false, japan: false };
        assert!(shown(&none, neither, "2027-01-01", "2027-12-31").is_empty());
        // Nothing outside the table, and nothing odd from odd dates.
        for (from, to) in [("2025-12-25", "2025-12-31"), ("2051-01-01", "2051-12-31"), ("", "x"), ("2027-02-30", "x")] {
            assert!(shown(&none, BOTH, from, to).is_empty(), "{from} {to}");
        }
    }

    #[test]
    fn update_days() {
        let mut record = Record::default();
        for (today, due) in [
            ("2027-10-31", false),
            ("2027-11-01", true),
            ("2027-12-31", true), // off since October: better late than never
            ("2028-01-01", false),
        ] {
            assert_eq!(is_due(&record, today), due, "{today}");
        }
        // Failed on the 1st: again the next day, not twice a day.
        record.last_try = Some("2027-11-01".into());
        assert!(!is_due(&record, "2027-11-01") && is_due(&record, "2027-11-02"));
        // Worked on the 2nd: not before the 8th.
        record.last_try = Some("2027-11-02".into());
        record.unconfirmed = Some(Fetched { on: "2027-11-02".into(), years: Years::new() });
        assert!(!is_due(&record, "2027-11-07") && is_due(&record, "2027-11-08"));
        // The last update day is 27 December.
        record.unconfirmed = Some(Fetched { on: "2027-12-27".into(), years: Years::new() });
        assert!(!is_due(&record, "2027-12-31"));
        // Confirmed: not before the next November.
        record.confirmed = Some(2028);
        record.unconfirmed = None;
        assert!(!is_due(&record, "2027-11-15") && is_due(&record, "2028-11-01"));
    }

    #[test]
    fn by_itself_only_after_two_equal_fetches() {
        let (state, dir) = state("auto");
        let christmas = || shown(&state.holidays.lock().unwrap(), BOTH, "2026-12-25", "2026-12-25");
        let run = |today, get: &(dyn Fn(&str) -> Result<Vec<u8>, Problem> + Sync)| {
            run(&state, today, Why::UpdateDay, get).into_iter().map(|(_, r)| r).collect::<Vec<_>>()
        };
        let same = [Ok(Outcome::Same), Ok(Outcome::Same)];

        // The first fetch differs from what is built in: not used yet.
        assert_eq!(run("2026-11-01", &renamed), same);
        assert_eq!(christmas(), ["12-25 台灣 行憲紀念日"]);
        // Nothing to do in between, so nothing is fetched.
        assert!(run("2026-11-05", &|url| panic!("fetched {url}")).is_empty());
        // Another answer on the 8th: they don't agree.
        assert_eq!(run("2026-11-08", &source::tests::saved), same);
        assert_eq!(christmas(), ["12-25 台灣 行憲紀念日"]);
        // Japan agreed with itself on the 8th, so only Taiwan is left.
        let on_the_15th = super::run(&state, "2026-11-15", Why::UpdateDay, &renamed);
        assert_eq!(on_the_15th, [(Country::Taiwan, Ok(Outcome::Same))]);
        // A failure changes nothing and does not count.
        let offline = |_: &str| Err(Problem::NoConnection("no network".into()));
        assert_eq!(run("2026-11-22", &offline).len(), 1);
        assert_eq!(christmas(), ["12-25 台灣 行憲紀念日"]);
        // The next day the same as on the 15th: now it is used, and done.
        assert_eq!(run("2026-11-23", &renamed), [Ok(Outcome::Changed)]);
        assert_eq!(christmas(), ["12-25 台灣 新的節日"]);
        assert!(run("2026-12-27", &|url| panic!("fetched {url}")).is_empty());

        // All of it is in the file.
        let again = AppState::load(&dir).unwrap();
        assert_eq!(*again.holidays.lock().unwrap(), *state.holidays.lock().unwrap());
        assert_eq!(again.holidays.lock().unwrap().taiwan.confirmed, Some(2027));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn at_once_when_the_user_asks() {
        let (state, dir) = state("asked");
        let run = |get: &(dyn Fn(&str) -> Result<Vec<u8>, Problem> + Sync)| run(&state, "2026-12-26", Why::UserAsked, get);
        assert_eq!(
            run(&source::tests::saved),
            [(Country::Taiwan, Ok(Outcome::Same)), (Country::Japan, Ok(Outcome::Same))]
        );
        assert_eq!(
            run(&renamed),
            [(Country::Taiwan, Ok(Outcome::Changed)), (Country::Japan, Ok(Outcome::Same))]
        );
        assert_eq!(
            shown(&state.holidays.lock().unwrap(), BOTH, "2026-12-25", "2026-12-25"),
            ["12-25 台灣 新的節日"]
        );

        // One country fails: the other one still counts, and what was there stays.
        let half = |url: &str| if url.contains("cao.go.jp") { Ok(b"<html>".to_vec()) } else { source::tests::saved(url) };
        let outcomes = run(&half);
        assert_eq!(outcomes[0], (Country::Taiwan, Ok(Outcome::Changed)));
        assert!(matches!(outcomes[1].1, Err(Problem::Unexpected(_))));
        assert_eq!(shown(&state.holidays.lock().unwrap(), BOTH, "2027-01-11", "2027-01-11"), ["01-11 日本 成人の日"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn official_data_replaces_a_forecast() {
        let mut record = Record::default();
        let official = Years::from([(2028, rules::taiwan(2028).unwrap())]);
        // The same days, but no longer a forecast.
        assert_eq!(apply(&mut record, Country::Taiwan, official, "2027-07-01", Why::UserAsked), Outcome::Changed);
        assert!(!days_of(&record, Country::Taiwan, 2028).1);
        assert!(days_of(&record, Country::Taiwan, 2029).1);
        assert_eq!(record.confirmed, None, "asking in July does not replace the update in November");
    }

    #[test]
    fn the_dialog_says_what_to_do() {
        let text = |taiwan, japan| failure_text(&vec![(Country::Taiwan, taiwan), (Country::Japan, japan)], "LOG");
        let offline = || Err(Problem::NoConnection("curl: (6) Could not resolve host".into()));
        let unexpected = || Err(Problem::Unexpected("找不到 2028 年的資料".into()));

        assert_eq!(text(Ok(Outcome::Changed), Ok(Outcome::Same)), None);
        assert_eq!(
            text(offline(), offline()).unwrap(),
            "台灣：連不上政府網站，或網站暫時故障。\n日本：連不上政府網站，或網站暫時故障。\n\n\
             沒有更新到的部分，日曆保留原本的假日。\n\n請確認網路正常，稍後再按一次「立即更新」。\n\n\
             詳細原因在紀錄檔：\nLOG"
        );
        assert_eq!(
            text(unexpected(), Ok(Outcome::Changed)).unwrap(),
            "台灣：政府網站的資料和以前不同：找不到 2028 年的資料。\n日本：已更新。\n\n\
             沒有更新到的部分，日曆保留原本的假日。\n\n\
             DeskPebble 可能要更新到新版，才能修正這個問題。\n\n詳細原因在紀錄檔：\nLOG"
        );
        let both = text(offline(), unexpected()).unwrap();
        assert!(both.contains("請確認網路") && both.contains("新版"));
        let not_saved = text(Err(Problem::NotSaved), Err(Problem::NotSaved)).unwrap();
        assert!(not_saved.contains("台灣：無法存檔") && !not_saved.contains("新版"));
        assert!(text(Err(Problem::NoCurl("not found".into())), Ok(Outcome::Same)).unwrap().contains("curl"));
    }
}
