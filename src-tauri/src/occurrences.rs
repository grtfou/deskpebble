//! On which days an event shows. An event is stored once, also when it
//! lasts several days or comes back every year; this is the only place
//! that works out its dates, so the calendar, the editor's list and the
//! hover popup always agree.
//!
//! Dates are `YYYY-MM-DD`, so comparing the text compares the dates.
//! Nothing here may panic on a date from a hand-edited file: such an event
//! just does not show.

use std::cmp::Reverse;

use serde::Serialize;

use crate::model::{is_leap, Event, YEARLY};

/// One showing of an event: this year's, for a yearly one.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Occurrence {
    #[serde(flatten)]
    pub event: Event,
    /// First and last day of this showing (both included).
    pub start: String,
    pub end: String,
}

/// The showings that touch the days `from` to `to` (inclusive), by day and
/// time. All-day events (no time) come first. One that began before `from`
/// counts as on `from`, so a single day's list is simply by time.
pub fn between(events: &[Event], from: &str, to: &str) -> Vec<Occurrence> {
    let mut list: Vec<Occurrence> = events
        .iter()
        .flat_map(|event| {
            dates(event, from, to).into_iter().map(|(start, end)| Occurrence { event: event.clone(), start, end })
        })
        .collect();
    list.sort_by(|a, b| {
        let key = |o: &'_ Occurrence| (o.start.as_str().max(from).to_string(), o.event.time.clone());
        key(a).cmp(&key(b))
    });
    list
}

/// Every event once, in the overview's order: first the yearly ones,
/// January to December; then the others by their last day, latest first
/// (on the same day: all-day events, due when the day ends, then the
/// later time first).
pub fn overview(events: &[Event]) -> Vec<Event> {
    let (mut yearly, mut others): (Vec<Event>, Vec<Event>) = events.iter().cloned().partition(is_yearly);
    yearly.sort_by_cached_key(|e| (e.date.get(5..).map(str::to_string), e.time.clone(), e.title.clone()));
    others.sort_by_cached_key(|e| {
        let time = e.time.clone().unwrap_or_else(|| "24:00".into());
        (Reverse((last_day(e).to_string(), time)), e.title.clone())
    });
    yearly.append(&mut others);
    yearly
}

/// Whether an event from `date` to `end` would still run when it starts
/// again a year later.
pub fn overlaps_next_year(date: &str, end: &str) -> bool {
    year(date).and_then(|y| in_year(date, y + 1)).is_some_and(|next| *end >= *next)
}

fn is_yearly(event: &Event) -> bool {
    event.repeat.as_deref() == Some(YEARLY)
}

/// An end before the start (a hand-edited file) counts as one day.
fn last_day(event: &Event) -> &str {
    event.end_date.as_deref().filter(|end| *end > event.date.as_str()).unwrap_or(&event.date)
}

/// First and last day of each showing that touches `from` to `to`.
fn dates(event: &Event, from: &str, to: &str) -> Vec<(String, String)> {
    let (first, last) = (event.date.as_str(), last_day(event));
    let touches = |start: &str, end: &str| start <= to && end >= from;
    if !is_yearly(event) {
        return if touches(first, last) { vec![(first.into(), last.into())] } else { vec![] };
    }
    let (Some(first_year), Some(last_year), Some(from_year), Some(to_year)) =
        (year(first), year(last), year(from), year(to))
    else {
        return vec![];
    };
    // 1 when the event runs over New Year: last year's may still be on.
    let over = last_year - first_year;
    (first_year.max(from_year.saturating_sub(over))..=to_year)
        .filter_map(|y| Some((in_year(first, y)?, in_year(last, y + over)?)))
        .filter(|(start, end)| touches(start, end))
        .collect()
}

fn year(date: &str) -> Option<u32> {
    date.get(..4)?.parse().ok()
}

/// The same month and day in another year; 29 February becomes the 28th
/// when that year has no 29th.
fn in_year(date: &str, year: u32) -> Option<String> {
    let day = match date.get(5..)? {
        "02-29" if !is_leap(year) => "02-28",
        day => day,
    };
    Some(format!("{year:04}-{day}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(title: &str, date: &str, end: Option<&str>, yearly: bool) -> Event {
        Event {
            id: title.into(),
            date: date.into(),
            end_date: end.map(Into::into),
            repeat: yearly.then(|| YEARLY.into()),
            time: None,
            title: title.into(),
            note: None,
            category: None,
            created_at: String::new(),
            updated_at: String::new(),
        }
    }

    fn at(time: &str, event: Event) -> Event {
        Event { time: Some(time.into()), ..event }
    }

    /// "start end" of each showing of one event.
    fn shown(e: &Event, from: &str, to: &str) -> Vec<String> {
        between(std::slice::from_ref(e), from, to).iter().map(|o| format!("{} {}", o.start, o.end)).collect()
    }

    fn titles<'a>(list: impl IntoIterator<Item = &'a Event>) -> Vec<&'a str> {
        list.into_iter().map(|e| e.title.as_str()).collect()
    }

    #[test]
    fn one_day_event() {
        let e = event("a", "2026-12-14", None, false);
        assert_eq!(shown(&e, "2026-12-14", "2026-12-14"), ["2026-12-14 2026-12-14"]);
        assert_eq!(shown(&e, "2026-11-29", "2027-01-09"), ["2026-12-14 2026-12-14"]);
        assert!(shown(&e, "2026-12-15", "2026-12-31").is_empty());
        assert!(shown(&e, "2027-12-14", "2027-12-14").is_empty());
    }

    #[test]
    fn multi_day_event_shows_once_for_every_range_it_touches() {
        let e = event("a", "2026-12-24", Some("2026-12-31"), false);
        let all = ["2026-12-24 2026-12-31"];
        for (from, to) in [
            ("2026-12-24", "2026-12-24"),
            ("2026-12-27", "2026-12-27"),
            ("2026-12-31", "2026-12-31"),
            ("2026-11-29", "2026-12-24"), // only its first day
            ("2026-12-31", "2027-02-06"), // only its last day
            ("2026-12-01", "2027-01-31"),
        ] {
            assert_eq!(shown(&e, from, to), all, "{from} to {to}");
        }
        assert!(shown(&e, "2026-12-01", "2026-12-23").is_empty());
        assert!(shown(&e, "2027-01-01", "2027-01-31").is_empty());
    }

    #[test]
    fn yearly_event_shows_from_its_first_year_on() {
        let e = event("a", "2026-03-05", None, true);
        assert!(shown(&e, "2025-03-05", "2025-03-05").is_empty());
        assert_eq!(shown(&e, "2026-03-05", "2026-03-05"), ["2026-03-05 2026-03-05"]);
        assert_eq!(shown(&e, "2051-03-01", "2051-03-31"), ["2051-03-05 2051-03-05"]);
        assert!(shown(&e, "2051-04-01", "2051-04-30").is_empty());
        // A month view that spans New Year holds January events of the next year.
        let jan = event("b", "2026-01-02", None, true);
        assert_eq!(shown(&jan, "2026-11-29", "2027-01-09"), ["2027-01-02 2027-01-02"]);
    }

    #[test]
    fn yearly_multi_day_event_over_new_year() {
        let e = event("a", "2026-12-30", Some("2027-01-02"), true);
        assert_eq!(shown(&e, "2028-01-01", "2028-01-01"), ["2027-12-30 2028-01-02"]);
        assert_eq!(shown(&e, "2027-12-31", "2027-12-31"), ["2027-12-30 2028-01-02"]);
        assert!(shown(&e, "2026-01-01", "2026-01-02").is_empty(), "not before its first year");
        assert_eq!(
            shown(&e, "2027-01-01", "2027-12-31"),
            ["2026-12-30 2027-01-02", "2027-12-30 2028-01-02"],
            "two showings touch one year"
        );
    }

    #[test]
    fn yearly_event_on_29_february() {
        let e = event("a", "2024-02-29", None, true);
        assert_eq!(shown(&e, "2026-02-01", "2026-03-31"), ["2026-02-28 2026-02-28"]);
        assert_eq!(shown(&e, "2028-02-01", "2028-03-31"), ["2028-02-29 2028-02-29"]);
        let range = event("b", "2024-02-27", Some("2024-02-29"), true);
        assert_eq!(shown(&range, "2026-02-01", "2026-03-31"), ["2026-02-27 2026-02-28"]);
    }

    #[test]
    fn a_yearly_event_may_not_overlap_itself() {
        assert!(!overlaps_next_year("2026-12-24", "2027-12-23"));
        assert!(overlaps_next_year("2026-12-24", "2027-12-24"));
        // It starts on 28 February 2025, so it has to end before that.
        assert!(!overlaps_next_year("2024-02-29", "2025-02-27"));
        assert!(overlaps_next_year("2024-02-29", "2025-02-28"));
    }

    #[test]
    fn a_days_list_is_by_time_also_for_events_that_began_earlier() {
        let events = [
            at("14:30", event("range", "2026-12-24", Some("2026-12-31"), false)),
            at("09:00", event("morning", "2026-12-25", None, false)),
            event("all day", "2026-12-25", None, false),
            at("20:00", event("yearly", "2020-12-25", None, true)),
        ];
        let day = between(&events, "2026-12-25", "2026-12-25");
        assert_eq!(titles(day.iter().map(|o| &o.event)), ["all day", "morning", "range", "yearly"]);
    }

    #[test]
    fn overview_order() {
        let events = [
            event("past", "2026-12-10", None, false),
            event("birthday", "2026-12-05", None, true),
            at("09:00", event("early", "2026-12-22", None, false)),
            at("14:30", event("late", "2026-12-22", None, false)),
            event("whole day", "2026-12-22", None, false),
            event("long", "2026-12-01", Some("2026-12-31"), false),
            event("new year", "2030-01-01", None, true),
        ];
        assert_eq!(
            titles(&overview(&events)),
            ["new year", "birthday", "long", "whole day", "late", "early", "past"]
        );
    }

    #[test]
    fn odd_values_from_a_hand_edited_file_do_no_harm() {
        let odd = [
            event("no date", "", None, true),
            event("text", "生日快樂", Some("xx"), true),
            event("backwards", "2026-12-14", Some("2026-12-01"), false),
            Event { repeat: Some("weekly".into()), ..event("unknown repeat", "2026-12-14", None, false) },
        ];
        let day = between(&odd, "2026-12-14", "2026-12-14");
        assert_eq!(titles(day.iter().map(|o| &o.event)), ["backwards", "unknown repeat"]);
        assert!(between(&odd, "2026-12-01", "2026-12-13").is_empty());
        assert_eq!(overview(&odd).len(), 4, "the overview still lists them, so they can be deleted");
        assert_eq!(between(&odd, "", "x").len(), 2, "an odd range does no harm either");
    }

    #[test]
    fn json_for_the_pages() {
        let list = between(&[event("a", "2024-12-24", Some("2024-12-31"), true)], "2026-12-25", "2026-12-25");
        let v = serde_json::to_value(&list[0]).unwrap();
        assert_eq!((v["date"].as_str(), v["endDate"].as_str()), (Some("2024-12-24"), Some("2024-12-31")));
        assert_eq!((v["start"].as_str(), v["end"].as_str()), (Some("2026-12-24"), Some("2026-12-31")));
        assert_eq!(v["repeat"], "yearly");
    }
}
