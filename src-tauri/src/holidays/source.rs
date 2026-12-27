//! The governments' holiday files: fetching them, reading them, and
//! refusing anything that does not look the way it should.
//!
//! This is the only place where DeskPebble uses the network, and `download`
//! the only function that does. It goes online in two cases (`Why`) and to
//! three sites (`SITES`); see "Resources" in doc/project.md.

use std::collections::BTreeMap;
use std::io::Read;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use encoding_rs::{Encoding, BIG5, SHIFT_JIS};
use serde::Deserialize;

use super::rules::{Day, Days};
use super::Country;

/// The only sites DeskPebble may fetch from. With the slash at the end, so
/// that nothing can be added to the name of the site.
const SITES: [&str; 3] = ["https://data.gov.tw/", "https://www.dgpa.gov.tw/", "https://www8.cao.go.jp/"];

/// Taiwan: the list of the yearly office calendars (dataset 14718 of the
/// Directorate-General of Personnel Administration).
const TAIWAN_LIST: &str = "https://data.gov.tw/api/v2/rest/dataset/14718";
/// Japan: every holiday since 1955, from the Cabinet Office.
const JAPAN_FILE: &str = "https://www8.cao.go.jp/chosei/shukujitsu/syukujitsu.csv";

/// From this month on, the next year's holidays must be out. Taiwan: by
/// its own rule at the latest on 31 August. Japan: in February.
const TAIWAN_NEXT_YEAR_FROM: u32 = 9;
const JAPAN_NEXT_YEAR_FROM: u32 = 3;

/// The real files have 6 to 22 KB.
const MAX_BYTES: usize = 2_000_000;

/// Days off by year.
pub type Years = BTreeMap<u32, Days>;

/// Why DeskPebble goes online: there are only these two reasons.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Why {
    /// "立即更新" in the menu.
    UserAsked,
    /// One of the update days in November and December.
    UpdateDay,
}

/// Why there is no data.
#[derive(Clone, Debug, PartialEq)]
pub enum Problem {
    /// No network, or the site is down: it may work later. For the log.
    NoConnection(String),
    /// curl does not start. For the log.
    NoCurl(String),
    /// The data is fine, but `holidays.json` cannot be written.
    NotSaved,
    /// The site answered with something else than expected: DeskPebble
    /// probably needs a change. Shown to the user, so in Chinese.
    Unexpected(String),
}

/// The official days off of this year and the next one (when it is out).
/// `today`: `YYYY-MM-DD`; `get` fetches an address.
pub fn fetch(
    country: Country,
    today: &str,
    get: &dyn Fn(&str) -> Result<Vec<u8>, Problem>,
) -> Result<Years, Problem> {
    let number = |range| today.get(range).and_then(|s: &str| s.parse::<u32>().ok()).unwrap_or(0);
    let (year, month) = (number(0..4), number(5..7));
    let next_from = if country == Country::Taiwan { TAIWAN_NEXT_YEAR_FROM } else { JAPAN_NEXT_YEAR_FROM };

    let mut found = Years::new();
    let mut files = BTreeMap::new();
    match country {
        Country::Taiwan => files = read_taiwan_list(&get(TAIWAN_LIST)?).map_err(Problem::Unexpected)?,
        Country::Japan => found = read_japan(&get(JAPAN_FILE)?).map_err(Problem::Unexpected)?,
    }
    found.retain(|y, _| (year..=year + 1).contains(y));
    for wanted in [year, year + 1] {
        if let Some(url) = files.get(&wanted) {
            let days = read_taiwan(&get(url)?, wanted).map_err(Problem::Unexpected)?;
            found.insert(wanted, days);
        }
        if !found.contains_key(&wanted) && (wanted == year || month >= next_from) {
            return Err(Problem::Unexpected(format!("找不到 {wanted} 年的資料")));
        }
    }
    Ok(found)
}

// ---------------------------------------------------------------- Taiwan

/// The addresses of the office calendars, by year.
fn read_taiwan_list(bytes: &[u8]) -> Result<BTreeMap<u32, String>, String> {
    #[derive(Deserialize)]
    struct Answer {
        result: Dataset,
    }
    #[derive(Deserialize)]
    struct Dataset {
        distribution: Vec<File>,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct File {
        resource_description: String,
        resource_download_url: String,
    }
    let answer: Answer = serde_json::from_slice(bytes).map_err(|_| "看不懂檔案清單")?;
    let mut files = BTreeMap::new();
    for file in answer.result.distribution {
        // "116年中華民國政府行政機關辦公日曆表", also with a remark such as
        // "(1141020更新)" behind it: a corrected file, listed later than the
        // first one, so the last one counts. The files for a calendar app
        // have another format.
        let name = file.resource_description;
        let Some((year, rest)) = name.split_once('年') else { continue };
        let Some(year) = year.trim().parse::<u32>().ok().filter(|y| (100..1000).contains(y)) else { continue };
        if rest.contains("辦公日曆表") && !rest.contains("行事曆專用") {
            files.insert(year + 1911, encode(&file.resource_download_url));
        }
    }
    if files.is_empty() {
        return Err("檔案清單裡找不到辦公日曆表".into());
    }
    Ok(files)
}

/// The address with everything but printable ASCII percent-encoded.
fn encode(url: &str) -> String {
    url.bytes().map(|b| if b.is_ascii_graphic() { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

/// One year's office calendar: a line for every day of the year,
/// `20270101,五,2,開國紀念日`. 2 is a day off, 0 a working day. Weekends are
/// left out, except those that are holidays.
pub fn read_taiwan(bytes: &[u8], year: u32) -> Result<Days, String> {
    let text = decode(bytes, BIG5)?;
    let mut lines = rows(&text);
    if lines.next().as_deref() != Some(&["西元日期", "星期", "是否放假", "備註"][..]) {
        return Err(format!("{year} 年的檔案欄位和以前不同"));
    }
    let mut days = Days::new();
    let mut days_off = 0;
    let mut expected = Day::new(year, 1, 1);
    for row in lines {
        let wrong = || format!("{year} 年的檔案有看不懂的一行：{}", short(&row.join(",")));
        let [date, weekday, off, name] = row[..] else { return Err(wrong()) };
        let iso = expected.iso();
        // Every day once and in order, so no half file gets through.
        if date != iso.replace('-', "") || Some(weekday) != WEEKDAYS.get(expected.weekday() as usize).copied() {
            return Err(wrong());
        }
        match off {
            "0" => {}
            "2" => {
                days_off += 1;
                if !name.is_empty() {
                    days.push((iso, checked_name(name).ok_or_else(wrong)?));
                } else if !expected.is_weekend() {
                    days.push((iso, "放假".into()));
                }
            }
            _ => return Err(wrong()),
        }
        expected = expected.plus(1);
    }
    if expected != Day::new(year + 1, 1, 1) {
        return Err(format!("{year} 年的檔案不完整"));
    }
    // 115 to 121 from 2017 to 2027.
    let fixed = ["01-01", "02-28", "10-10"].map(|day| format!("{year}-{day}"));
    if !(105..=135).contains(&days_off) || !fixed.iter().all(|f| days.iter().any(|(d, _)| d == f)) {
        return Err(format!("{year} 年的放假日不合理"));
    }
    Ok(days)
}

const WEEKDAYS: [&str; 7] = ["日", "一", "二", "三", "四", "五", "六"];

// ---------------------------------------------------------------- Japan

/// Every holiday since 1955, a line each: `2027/1/1,元日`.
pub fn read_japan(bytes: &[u8]) -> Result<Years, String> {
    let text = decode(bytes, SHIFT_JIS)?;
    let mut lines = rows(&text);
    if lines.next().as_deref() != Some(&["国民の祝日・休日月日", "国民の祝日・休日名称"][..]) {
        return Err("檔案欄位和以前不同".into());
    }
    let mut years = Years::new();
    let mut last = String::new();
    for row in lines {
        let wrong = || format!("檔案有看不懂的一行：{}", short(&row.join(",")));
        let [date, name] = row[..] else { return Err(wrong()) };
        let numbers: Option<Vec<u32>> = date.split('/').map(|n| n.parse().ok()).collect();
        let [y, m, d] = numbers.ok_or_else(wrong)?[..] else { return Err(wrong()) };
        let iso = format!("{y:04}-{m:02}-{d:02}");
        if !crate::model::is_date(&iso) || iso <= last {
            return Err(wrong());
        }
        years.entry(y).or_default().push((iso.clone(), checked_name(name).ok_or_else(wrong)?));
        last = iso;
    }
    // 16 to 18 a year under the present law. Earlier years had fewer, and
    // are not used.
    for (year, days) in years.range(2022..) {
        if days[0].0 != format!("{year}-01-01") || !(15..=25).contains(&days.len()) {
            return Err(format!("{year} 年的假日不合理"));
        }
    }
    Ok(years)
}

// ---------------------------------------------------------------- text

/// UTF-8, or the country's older encoding. Taiwan has used both.
fn decode(bytes: &[u8], older: &'static Encoding) -> Result<String, String> {
    let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    if let Ok(text) = std::str::from_utf8(bytes) {
        return Ok(text.into());
    }
    let text = older.decode_without_bom_handling_and_without_replacement(bytes);
    text.map(Into::into).ok_or_else(|| "檔案的文字編碼和以前不同".into())
}

/// The fields of each line, without empty lines.
fn rows(text: &str) -> impl Iterator<Item = Vec<&str>> {
    text.lines()
        .map(|line| line.split(',').map(str::trim).collect::<Vec<_>>())
        .filter(|row| row.iter().any(|field| !field.is_empty()))
}

/// A holiday's name, if it can be one.
fn checked_name(name: &str) -> Option<String> {
    let fine = !name.is_empty() && name.chars().count() <= 40 && !name.chars().any(char::is_control);
    fine.then(|| name.to_string())
}

/// The start of a line, for a message.
fn short(line: &str) -> String {
    line.chars().filter(|c| !c.is_control()).take(30).collect()
}

// ---------------------------------------------------------------- network

/// Whether DeskPebble may fetch this address now.
fn allowed(url: &str, why: Why, today: &str) -> Result<(), Problem> {
    if !SITES.iter().any(|site| url.starts_with(site)) {
        // Taiwan's list names another site: the files have moved.
        return Err(Problem::Unexpected(format!("檔案換到了別的網站：{}", short(url))));
    }
    if why == Why::UpdateDay && !super::in_update_season(today) {
        return Err(Problem::NoConnection(format!("{today} is not an update day")));
    }
    Ok(())
}

/// Fetches one address with the `curl` that is part of macOS and Windows
/// 10: nothing stays in memory afterwards, and the system checks the site's
/// certificate. Takes at most 30 s, so never on the main thread.
pub fn download(url: &str, why: Why, today: &str) -> Result<Vec<u8>, Problem> {
    allowed(url, why, today)?;
    let failed = |err: std::io::Error| Problem::NoCurl(err.to_string());
    let mut command = Command::new(curl());
    command
        // First: not the user's own curl settings.
        .arg("-q")
        // The address as it is; quiet, but with errors.
        .args(["--globoff", "--silent", "--show-error"])
        // Only https. Redirects are not followed (that would take `-L`), so
        // it stays on the site.
        .args(["--proto", "=https"])
        .args(["--connect-timeout", "10", "--max-time", "30"])
        .args(["--max-filesize", &MAX_BYTES.to_string()])
        // The status goes behind the content.
        .args(["--write-out", "%{http_code}", "--url", url])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = command.spawn().map_err(failed)?;
    // curl knows the size only if the site tells it, so count here too.
    let mut answer = Vec::new();
    let read = match child.stdout.take() {
        Some(out) => out.take(MAX_BYTES as u64 + 4).read_to_end(&mut answer),
        None => Ok(0),
    };
    let too_big = answer.len() > MAX_BYTES + 3;
    if too_big || read.is_err() {
        let _ = child.kill();
    }
    let done = child.wait_with_output().map_err(failed)?;
    read.map_err(failed)?;
    /// curl's exit code for `--max-filesize`.
    const FILESIZE_EXCEEDED: i32 = 63;
    if too_big || done.status.code() == Some(FILESIZE_EXCEEDED) {
        return Err(Problem::Unexpected("檔案比以前大很多".into()));
    }
    if !done.status.success() {
        return Err(Problem::NoConnection(String::from_utf8_lossy(&done.stderr).trim().into()));
    }
    let status = answer.split_off(answer.len().saturating_sub(3));
    check_status(&String::from_utf8_lossy(&status)).map(|()| answer)
}

/// 200 is the only good answer. Trouble on the site's side may pass; any
/// other answer (a redirect, "not found") means that the file has moved.
fn check_status(status: &str) -> Result<(), Problem> {
    match status {
        "200" => Ok(()),
        "408" | "429" => Err(Problem::NoConnection(format!("the site answered {status}"))),
        s if s.starts_with('5') => Err(Problem::NoConnection(format!("the site answered {status}"))),
        _ => Err(Problem::Unexpected(format!("檔案不在原來的網址（{status}）"))),
    }
}

/// The system's own copy, by its full path: never another program of that
/// name that happens to come first.
fn curl() -> PathBuf {
    if cfg!(windows) {
        let windows = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
        PathBuf::from(windows).join("System32").join("curl.exe")
    } else {
        "/usr/bin/curl".into()
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// The real answer, shortened to the fields that are read, and without a
    /// product's name in the names of the files for calendar apps.
    const LIST: &[u8] = include_bytes!("data/test/tw-list.json");
    const TW_2026: &[u8] = include_bytes!("data/tw-2026.csv");
    const TW_2027: &[u8] = include_bytes!("data/tw-2027.csv");
    const JAPAN: &[u8] = include_bytes!("data/jp.csv");

    /// The files as they were on 26 December 2026.
    pub fn saved(url: &str) -> Result<Vec<u8>, Problem> {
        let list = read_taiwan_list(LIST).unwrap();
        Ok(match url {
            TAIWAN_LIST => LIST,
            JAPAN_FILE => JAPAN,
            url if url == list[&2026] => TW_2026,
            url if url == list[&2027] => TW_2027,
            _ => panic!("nothing should fetch {url}"),
        }
        .to_vec())
    }

    fn unexpected<T: std::fmt::Debug>(result: Result<T, Problem>) -> String {
        match result {
            Err(Problem::Unexpected(text)) => text,
            other => panic!("not refused: {other:?}"),
        }
    }

    fn name_on<'a>(days: &'a Days, date: &str) -> Option<&'a str> {
        days.iter().find(|(d, _)| d == date).map(|(_, name)| name.as_str())
    }

    #[test]
    fn taiwans_list() {
        let files = read_taiwan_list(LIST).unwrap();
        assert_eq!(files.keys().copied().collect::<Vec<_>>(), (2017..=2027).collect::<Vec<_>>());
        // The corrected file of 2025, not the first one.
        assert!(files[&2025].contains("/202510/"), "{}", files[&2025]);
        assert!(files.values().all(|url| url.is_ascii() && allowed(url, Why::UserAsked, "2026-12-26").is_ok()));
        assert!(read_taiwan_list(b"<!doctype html>").is_err());
        assert!(read_taiwan_list(br#"{"result":{"distribution":[]}}"#).is_err());
    }

    #[test]
    fn both_encodings_of_taiwan() {
        // Big5, with the days off that were added during the year.
        let days = read_taiwan(include_bytes!("data/test/tw-2025-big5.csv"), 2025).unwrap();
        assert_eq!(name_on(&days, "2025-10-25"), Some("臺灣光復暨金門古寧頭大捷紀念日"));
        assert_eq!(name_on(&days, "2025-09-29"), Some("補假"));
        assert_eq!(name_on(&days, "2025-02-08"), None, "a Saturday to work on");
        // UTF-8.
        let days = read_taiwan(TW_2027, 2027).unwrap();
        assert_eq!(days.len(), 24);
        assert_eq!(name_on(&days, "2027-02-06"), Some("春節"));
        assert_eq!(name_on(&days, "2027-02-13"), None, "a plain weekend");
    }

    #[test]
    fn japans_file() {
        let years = read_japan(JAPAN).unwrap();
        assert_eq!((years.len(), years[&2027].len()), (73, 17));
        assert_eq!(name_on(&years[&2027], "2027-03-22"), Some("休日"));
        assert_eq!(name_on(&years[&2027], "2027-09-20"), Some("敬老の日"));
    }

    #[test]
    fn damaged_files_are_refused() {
        let good = String::from_utf8(TW_2027.to_vec()).unwrap();
        let refused = |text: String| read_taiwan(text.as_bytes(), 2027).unwrap_err();
        assert!(refused("<html>維護中</html>".into()).contains("欄位"));
        assert!(refused(String::new()).contains("欄位"));
        assert!(refused(good.replace("是否放假", "放假")).contains("欄位"));
        assert!(refused(good.lines().take(200).collect::<Vec<_>>().join("\n")).contains("不完整"));
        assert!(refused(good.replace("20270704,", "20270705,")).contains("20270705"));
        assert!(refused(good.replace("20270101,五", "20270101,四")).contains("20270101"));
        assert!(refused(good.replace("20270101,五,2", "20270101,五,Y")).contains("20270101"));
        assert!(refused(good.replace("20270101,五,2", "20270101,五,0")).contains("不合理"));
        assert!(refused(good.replace(",0,", ",2,")).contains("不合理"));
        assert!(refused(good.replace("端午節", "端午節,x")).contains("20270609"));
        assert!(read_taiwan(TW_2027, 2026).is_err(), "another year's file");
        assert!(read_taiwan(b"\xff\xff\xff", 2027).unwrap_err().contains("編碼"));

        let good = decode(JAPAN, SHIFT_JIS).unwrap();
        let refused = |text: String| read_japan(text.as_bytes()).unwrap_err();
        assert!(refused("<html></html>".into()).contains("欄位"));
        assert!(refused(good.replace("2027/1/1,", "2027/1/32,")).contains("2027/1/32"));
        assert!(refused(good.replace("2027/1/1,", "2027-01-01,")).contains("2027-01-01"));
        assert!(refused(good.replace("2027/1/1,", "2027/x/1/1,")).contains("2027/x/1/1"));
        assert!(refused(good.replace("2027/1/11,", "2026/1/11,")).contains("2026/1/11"));
        let half = good.split("2027/5/3").next().unwrap();
        assert!(refused(half.into()).contains("不合理"));
    }

    /// Release builds stop at the first panic, so whatever a site sends must
    /// be refused, never crash DeskPebble.
    #[test]
    fn no_file_can_crash_the_app() {
        let mut random = 1_u64;
        let mut next = |below: usize| {
            random ^= random << 13;
            random ^= random >> 7;
            random ^= random << 17;
            (random % below as u64) as usize
        };
        let pieces: [&[u8]; 9] =
            [b",", b"\r\n", b"", b"0", b"99999999999", "年".as_bytes(), b"\xff", b"\"", b"2027/13/1,x\n"];
        for file in [LIST, TW_2027, JAPAN, include_bytes!("data/test/tw-2025-big5.csv")] {
            for _ in 0..300 {
                let mut bytes = file.to_vec();
                for _ in 0..=next(4) {
                    let at = next(bytes.len());
                    let end = (at + next(12)).min(bytes.len());
                    bytes.splice(at..end, pieces[next(pieces.len())].iter().copied());
                }
                if next(3) == 0 {
                    bytes.truncate(next(bytes.len()));
                }
                let _ = (read_taiwan_list(&bytes), read_taiwan(&bytes, 2027), read_japan(&bytes));
            }
        }
        let odd = r#"{"result":{"distribution":[{"resourceDescription":"4294967295年辦公日曆表","resourceDownloadUrl":""}]}}"#;
        assert!(read_taiwan_list(odd.as_bytes()).is_err());
    }

    #[test]
    fn this_year_and_the_next() {
        for country in [Country::Taiwan, Country::Japan] {
            let years = |today| fetch(country, today, &saved).map(|y| y.into_keys().collect::<Vec<_>>());
            assert_eq!(years("2026-11-01"), Ok(vec![2026, 2027]));
            // 2028 is not out yet in January 2027. That is no problem ...
            assert_eq!(years("2027-01-05"), Ok(vec![2027]));
            // ... but by November it has to be there, and this year always.
            assert_eq!(unexpected(years("2027-11-01")), "找不到 2028 年的資料");
            assert_eq!(unexpected(years("2028-01-05")), "找不到 2028 年的資料");
        }
        // Japan's is out in February, Taiwan's by the end of August.
        assert!(fetch(Country::Japan, "2027-03-01", &saved).is_err());
        assert!(fetch(Country::Taiwan, "2027-08-31", &saved).is_ok());
        assert!(fetch(Country::Taiwan, "2027-09-01", &saved).is_err());
    }

    #[test]
    fn only_the_listed_sites_and_only_when_allowed() {
        let ask = |url| allowed(url, Why::UserAsked, "2026-07-01");
        for url in [TAIWAN_LIST, JAPAN_FILE, "https://www.dgpa.gov.tw/FileConversion?filename=a.csv"] {
            assert_eq!(ask(url), Ok(()));
        }
        for url in [
            "http://data.gov.tw/api",
            "https://data.gov.tw.example.com/",
            "https://data.gov.tw@example.com/",
            "https://example.com/https://data.gov.tw/",
            "https://dgpa.gov.tw/a.csv",
            "file:///etc/hosts",
            "-o/tmp/x",
            "",
        ] {
            unexpected(ask(url));
        }
        // By itself only in November and December.
        assert_eq!(allowed(JAPAN_FILE, Why::UpdateDay, "2026-11-01"), Ok(()));
        assert!(allowed(JAPAN_FILE, Why::UpdateDay, "2026-10-31").is_err());
        assert!(allowed(JAPAN_FILE, Why::UpdateDay, "2027-01-01").is_err());
    }

    #[test]
    fn answers_of_the_sites() {
        assert_eq!(check_status("200"), Ok(()));
        for moved in ["301", "302", "403", "404", "000", ""] {
            unexpected(check_status(moved));
        }
        for later in ["500", "503", "429"] {
            assert!(matches!(check_status(later), Err(Problem::NoConnection(_))));
        }
    }

    /// The real sites. Run by hand: `cargo test -- --ignored`.
    #[test]
    #[ignore = "uses the network"]
    fn the_real_sites() {
        let today = crate::model::today_in_taiwan();
        for country in [Country::Taiwan, Country::Japan] {
            let years = fetch(country, &today, &|url| download(url, Why::UserAsked, &today)).unwrap();
            println!("{country:?}: {:?}", years.iter().map(|(y, days)| (y, days.len())).collect::<Vec<_>>());
        }
        unexpected(download("https://data.gov.tw/no-such-page", Why::UserAsked, &today));
    }
}
