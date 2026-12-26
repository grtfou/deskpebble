//! Works out the public holidays of years that are not announced yet, from
//! the laws of the two countries. Official data replaces all of this as
//! soon as there is some (see `mod.rs`).
//!
//! - Taiwan: 紀念日及節日實施條例 (articles 4, 5, 6 and 8) and points 3 and
//!   4 of the directions on make-up days (both of 2025).
//! - Japan: 国民の祝日に関する法律 (articles 2 and 3).
//!
//! What the laws leave to the moon and the sun comes from a table made of
//! official data. Do not replace it by the Chinese calendar of the system
//! or a library: some put Lunar New Year 2027 a day late.

use std::collections::BTreeMap;
use std::ops::RangeInclusive;

use crate::model::is_leap;

/// The years of `SKY`. The official tables end in 2050.
pub const YEARS: RangeInclusive<u32> = 2026..=2050;

/// Month and day of: Lunar New Year, Tomb Sweeping Day, Dragon Boat
/// Festival, Mid-Autumn Festival; the days of the spring and the autumn
/// equinox in Japan (in March and in September).
///
/// Lunar dates: Central Weather Administration, Taiwan (data.gov.tw,
/// dataset 157677). Tomb Sweeping Day: the same up to 2028, then the usual
/// formula, equal to the Hong Kong Observatory's calendars in every year.
/// Equinoxes: National Astronomical Observatory of Japan (nao.ac.jp/faq/a0301.html).
type Sky = ((u32, u32), (u32, u32), (u32, u32), (u32, u32), u32, u32);
#[rustfmt::skip]
const SKY: [Sky; 25] = [
    ((2, 17), (4, 5), (6, 19), (9, 25), 20, 23), // 2026
    ((2, 6), (4, 5), (6, 9), (9, 15), 21, 23),
    ((1, 26), (4, 4), (5, 28), (10, 3), 20, 22),
    ((2, 13), (4, 4), (6, 16), (9, 22), 20, 23),
    ((2, 3), (4, 5), (6, 5), (9, 12), 20, 23), // 2030
    ((1, 23), (4, 5), (6, 24), (10, 1), 21, 23),
    ((2, 11), (4, 4), (6, 12), (9, 19), 20, 22),
    ((1, 31), (4, 4), (6, 1), (9, 8), 20, 23),
    ((2, 19), (4, 5), (6, 20), (9, 27), 20, 23),
    ((2, 8), (4, 5), (6, 10), (9, 16), 21, 23), // 2035
    ((1, 28), (4, 4), (5, 30), (10, 4), 20, 22),
    ((2, 15), (4, 4), (6, 18), (9, 24), 20, 23),
    ((2, 4), (4, 5), (6, 7), (9, 13), 20, 23),
    ((1, 24), (4, 5), (5, 27), (10, 2), 21, 23),
    ((2, 12), (4, 4), (6, 14), (9, 20), 20, 22), // 2040
    ((2, 1), (4, 4), (6, 3), (9, 10), 20, 23),
    ((1, 22), (4, 4), (6, 22), (9, 28), 20, 23),
    ((2, 10), (4, 5), (6, 11), (9, 17), 21, 23),
    ((1, 30), (4, 4), (5, 31), (10, 5), 20, 22),
    ((2, 17), (4, 4), (6, 19), (9, 25), 20, 22), // 2045
    ((2, 6), (4, 4), (6, 8), (9, 15), 20, 23),
    ((1, 26), (4, 5), (5, 29), (10, 4), 21, 23),
    ((2, 14), (4, 4), (6, 15), (9, 22), 20, 22),
    ((2, 2), (4, 4), (6, 4), (9, 11), 20, 22),
    ((1, 23), (4, 4), (6, 23), (9, 30), 20, 23), // 2050
];

fn sky(year: u32) -> Option<&'static Sky> {
    SKY.get(year.checked_sub(*YEARS.start())? as usize)
}

/// Holidays of one year: `YYYY-MM-DD` and the name, in order.
pub type Days = Vec<(String, String)>;

/// Taiwan's days off, make-up days (補假) included. Days off that fall on a
/// weekend are in the list too, as in the official calendar.
pub fn taiwan(year: u32) -> Option<Days> {
    let &(new_year, tomb, dragon, moon, _, _) = sky(year)?;
    let on = |(m, d): (u32, u32)| Day::new(year, m, d);
    let new_year = on(new_year);
    let mut off = Calendar::default();

    let lunar: Vec<Day> = (-2..=2).map(|n| new_year.plus(n)).collect();
    for (day, name) in lunar.iter().zip(["小年夜", "農曆除夕", "春節", "春節", "春節"]) {
        off.add(*day, name);
    }
    let peace = on((2, 28));
    let mut others = vec![
        (on((1, 1)), "開國紀念日"),
        (peace, "和平紀念日"),
        (on((4, 4)), "兒童節"),
        (on(tomb), "清明節"),
        (on((5, 1)), "勞動節"),
        (on(dragon), "端午節"),
        (on(moon), "中秋節"),
        (on((9, 28)), "孔子誕辰紀念日/教師節"),
        (on((10, 10)), "國慶日"),
        (on((10, 25)), "臺灣光復暨金門古寧頭大捷紀念日"),
        (on((12, 25)), "行憲紀念日"),
    ];
    for (day, name) in &others {
        off.add(*day, name);
    }
    // Children's Day on the same day as Tomb Sweeping Day: the day before
    // is off instead; after a Thursday, the day after.
    if tomb == (4, 4) {
        let instead = on(tomb).plus(if on(tomb).weekday() == THURSDAY { 1 } else { -1 });
        if instead.is_weekend() {
            others.push((instead, MAKE_UP));
        } else {
            off.add(instead, MAKE_UP);
        }
    }

    // Lunar New Year: the make-up days may be before or after it. After, as
    // in every official calendar so far.
    for day in lunar.iter().filter(|d| d.is_weekend()) {
        let free = off.working_day_from(*day, 1);
        off.add(free, MAKE_UP);
    }
    let back_to_work = off.working_day_from(new_year.plus(2), 1);
    others.sort();
    // Two holidays on one day are one day off, so one make-up day.
    others.dedup_by_key(|(day, _)| *day);
    for (day, _) in others.iter().filter(|(d, _)| d.is_weekend()) {
        let free = if *day == peace && back_to_work.weekday() == FRIDAY {
            // So that the Lunar New Year holidays run on to the weekend.
            back_to_work
        } else {
            // Saturday: the working day before; Sunday: the one after.
            off.working_day_from(*day, if day.weekday() == SATURDAY { -1 } else { 1 })
        };
        off.add(free, MAKE_UP);
    }
    // For 1 January of the next year.
    let new_years_eve = on((12, 31));
    if new_years_eve.weekday() == FRIDAY {
        off.add(new_years_eve, MAKE_UP);
    }
    Some(off.of_year(year))
}

const MAKE_UP: &str = "補假";

/// Japan's national holidays, with the days off the law adds (休日).
pub fn japan(year: u32) -> Option<Days> {
    let &(.., spring, autumn) = sky(year)?;
    Some(japan_with(year, spring, autumn))
}

/// `spring` and `autumn`: the days of the equinoxes in March and September.
/// Right from 2022 on (before, special laws moved some holidays).
fn japan_with(year: u32, spring: u32, autumn: u32) -> Days {
    let on = |m, d| Day::new(year, m, d);
    let monday = |m, nth: i64| {
        let first = on(m, 1);
        first.plus((MONDAY - first.weekday()).rem_euclid(7) + 7 * (nth - 1))
    };
    let mut national = Calendar::default();
    for (day, name) in [
        (on(1, 1), "元日"),
        (monday(1, 2), "成人の日"),
        (on(2, 11), "建国記念の日"),
        (on(2, 23), "天皇誕生日"),
        (on(3, spring), "春分の日"),
        (on(4, 29), "昭和の日"),
        (on(5, 3), "憲法記念日"),
        (on(5, 4), "みどりの日"),
        (on(5, 5), "こどもの日"),
        (monday(7, 3), "海の日"),
        (on(8, 11), "山の日"),
        (monday(9, 3), "敬老の日"),
        (on(9, autumn), "秋分の日"),
        (monday(10, 2), "スポーツの日"),
        (on(11, 3), "文化の日"),
        (on(11, 23), "勤労感謝の日"),
    ] {
        national.add(day, name);
    }
    let mut off = national.clone();
    for &day in national.0.keys() {
        // On a Sunday: the next day that is not a national holiday.
        if day.weekday() == SUNDAY {
            let free = (1..).map(|n| day.plus(n)).find(|d| !national.has(*d)).unwrap();
            off.add(free, "休日");
        }
        // Between two national holidays.
        if !off.has(day.plus(1)) && national.has(day.plus(2)) {
            off.add(day.plus(1), "休日");
        }
    }
    off.of_year(year)
}

// ---------------------------------------------------------------- dates

const SUNDAY: i64 = 0;
const MONDAY: i64 = 1;
const THURSDAY: i64 = 4;
const FRIDAY: i64 = 5;
const SATURDAY: i64 = 6;

/// A date, as days since 1 January 1970.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Day(i64);

impl Day {
    /// The date must exist (`model::is_date`).
    pub fn new(year: u32, month: u32, day: u32) -> Self {
        const BEFORE_MONTH: [i64; 12] = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
        let y = i64::from(year) - 1;
        let leap_day = i64::from(month > 2 && is_leap(year));
        let year_start = y * 365 + y / 4 - y / 100 + y / 400 - 719_162;
        Self(year_start + BEFORE_MONTH[month as usize - 1] + leap_day + i64::from(day) - 1)
    }

    /// A date from `YYYY-MM-DD`; none if there is no such day.
    pub fn from_iso(iso: &str) -> Option<Self> {
        if !crate::model::is_date(iso) || iso.starts_with("0000") {
            return None;
        }
        let part = |range: std::ops::Range<usize>| iso[range].parse::<u32>().ok();
        Some(Self::new(part(0..4)?, part(5..7)?, part(8..10)?))
    }

    pub fn iso(self) -> String {
        crate::model::iso_date_from_unix(self.0 * 86_400)
    }

    pub fn plus(self, days: i64) -> Self {
        Self(self.0 + days)
    }

    pub fn days_since(self, earlier: Self) -> i64 {
        self.0 - earlier.0
    }

    /// 0 is Sunday. (1 January 1970 was a Thursday.)
    pub fn weekday(self) -> i64 {
        (self.0 + THURSDAY).rem_euclid(7)
    }

    pub fn is_weekend(self) -> bool {
        matches!(self.weekday(), SATURDAY | SUNDAY)
    }
}

/// The days off found so far, with their names.
#[derive(Clone, Default)]
struct Calendar(BTreeMap<Day, String>);

impl Calendar {
    /// Two holidays on one day: both names.
    fn add(&mut self, day: Day, name: &str) {
        self.0
            .entry(day)
            .and_modify(|names| {
                names.push('、');
                names.push_str(name);
            })
            .or_insert_with(|| name.to_string());
    }

    fn has(&self, day: Day) -> bool {
        self.0.contains_key(&day)
    }

    /// `day` or, going forward (`step` 1) or back (-1), the next day that is
    /// neither on a weekend nor off already.
    fn working_day_from(&self, mut day: Day, step: i64) -> Day {
        while day.is_weekend() || self.has(day) {
            day = day.plus(step);
        }
        day
    }

    /// Without make-up days that fell into another year.
    fn of_year(self, year: u32) -> Days {
        let (first, last) = (Day::new(year, 1, 1), Day::new(year, 12, 31));
        self.0.range(first..=last).map(|(day, name)| (day.iso(), name.clone())).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::super::{builtin, source, Country};
    use super::*;

    /// "MM-DD name" of the days within a range.
    fn some(days: &Days, from: &str, to: &str) -> Vec<String> {
        days.iter()
            .filter(|(d, _)| (from..=to).contains(&&d[5..]))
            .map(|(d, name)| format!("{} {name}", &d[5..]))
            .collect()
    }

    #[test]
    fn dates() {
        assert_eq!(Day::new(1970, 1, 1), Day(0));
        assert_eq!(Day::new(2000, 3, 1).iso(), "2000-03-01");
        // Every day of `YEARS`, there and back; 1 January 2026 is a Thursday.
        let mut day = Day::from_iso("2026-01-01").unwrap();
        assert_eq!(day.weekday(), THURSDAY);
        while day < Day::new(2051, 1, 1) {
            assert_eq!(Day::from_iso(&day.iso()), Some(day));
            day = day.plus(1);
        }
        assert_eq!(day.iso(), "2051-01-01");
        assert_eq!(Day::from_iso("2027-02-29"), None);
        assert_eq!(Day::from_iso("0000-01-01"), None);
    }

    #[test]
    fn the_rules_give_the_official_calendars() {
        for year in [2026, 2027] {
            assert_eq!(taiwan(year).as_ref(), builtin(Country::Taiwan).get(&year), "Taiwan {year}");
            assert_eq!(japan(year).as_ref(), builtin(Country::Japan).get(&year), "Japan {year}");
        }
    }

    #[test]
    fn japans_earlier_years_too() {
        let official = source::read_japan(include_bytes!("data/jp.csv")).unwrap();
        for year in 2022..=2027 {
            let days = &official[&year];
            let equinox = |name| days.iter().find(|(_, n)| n == name).unwrap().0[8..].parse().unwrap();
            assert_eq!(&japan_with(year, equinox("春分の日"), equinox("秋分の日")), days, "{year}");
        }
    }

    #[test]
    fn childrens_day_on_tomb_sweeping_day() {
        // Tuesday: the day before is off.
        assert_eq!(some(&taiwan(2028).unwrap(), "04-01", "04-10"), ["04-03 補假", "04-04 兒童節、清明節"]);
        // Sunday: Friday and Monday, as in 2021.
        assert_eq!(
            some(&taiwan(2032).unwrap(), "03-30", "04-10"),
            ["04-02 補假", "04-04 兒童節、清明節", "04-05 補假"]
        );
        // Monday: Tuesday, since the day before is a Sunday, as in 2016.
        assert_eq!(some(&taiwan(2033).unwrap(), "03-30", "04-10"), ["04-04 兒童節、清明節", "04-05 補假"]);
        // Saturday: Thursday and Friday, as in 2020.
        assert_eq!(
            some(&taiwan(2037).unwrap(), "03-30", "04-10"),
            ["04-02 補假", "04-03 補假", "04-04 兒童節、清明節"]
        );
        // Thursday: the day after, as in 2024.
        assert_eq!(some(&taiwan(2041).unwrap(), "03-30", "04-10"), ["04-04 兒童節、清明節", "04-05 補假"]);
    }

    #[test]
    fn make_up_days_at_special_times() {
        // 28 February 2037 is a Saturday; its day off joins Lunar New Year.
        let days = taiwan(2037).unwrap();
        // (The 18th and 19th are for its own Saturday and Sunday.)
        assert_eq!(some(&days, "02-18", "03-05"), ["02-18 補假", "02-19 補假", "02-20 補假", "02-28 和平紀念日"]);
        // 1 January 2028 is a Saturday: the day off is in 2027.
        assert_eq!(some(&taiwan(2027).unwrap(), "12-26", "12-31"), ["12-31 補假"]);
        assert_eq!(some(&taiwan(2028).unwrap(), "01-01", "01-10"), ["01-01 開國紀念日"]);
        // 1 January 2034 is a Sunday.
        assert_eq!(some(&taiwan(2034).unwrap(), "01-01", "01-10"), ["01-01 開國紀念日", "01-02 補假"]);
        // Two holidays on one day, a Sunday: one make-up day.
        assert_eq!(
            some(&taiwan(2042).unwrap(), "09-26", "09-30"),
            ["09-28 中秋節、孔子誕辰紀念日/教師節", "09-29 補假"]
        );
    }

    /// For comparing with another program: `cargo test print_all -- --ignored --nocapture`.
    #[test]
    #[ignore = "only prints"]
    fn print_all() {
        for year in YEARS {
            for (country, days) in [("TW", taiwan(year).unwrap()), ("JP", japan(year).unwrap())] {
                days.iter().for_each(|(date, name)| println!("{country} {date} {name}"));
            }
        }
    }

    #[test]
    fn every_year_of_the_table_makes_sense() {
        for year in YEARS {
            for (days, least, most) in [(taiwan(year).unwrap(), 17, 26), (japan(year).unwrap(), 16, 19)] {
                assert!((least..=most).contains(&days.len()), "{year}: {} days", days.len());
                assert!(days.windows(2).all(|w| w[0].0 < w[1].0), "{year}: in order, each day once");
                assert!(days.iter().all(|(d, n)| d.starts_with(&year.to_string()) && !n.is_empty()));
                // A make-up day is never on a weekend.
                for (date, name) in days.iter().filter(|(_, n)| n.contains(MAKE_UP)) {
                    assert!(!Day::from_iso(date).unwrap().is_weekend() && name == MAKE_UP, "{date} {name}");
                }
            }
        }
        assert!(taiwan(2025).is_none() && japan(2051).is_none());
    }
}
