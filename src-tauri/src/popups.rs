//! Windows that come and go above the desktop layer, where the calendar
//! and the notes are:
//! - the event editor: made when a date is clicked, destroyed when closed;
//! - the event overview: made from the menu, destroyed when closed; an
//!   ordinary window, so other windows can cover it;
//! - export and import: the same;
//! - the hover popup: made on the first hover (or toast), then hidden and
//!   reused; it also shows the toast after an event is added, changed or
//!   deleted.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

use crate::desktop;
use crate::holidays::{self, Holiday};
use crate::occurrences::{self, Occurrence};
use crate::stall::StallWatch;
use crate::state::AppState;
use crate::transfer;
use crate::window_manager::{building, CALENDAR};

pub const EDITOR: &str = "editor";
pub const OVERVIEW: &str = "overview";
pub const TRANSFER: &str = "transfer";
pub const TOOLTIP: &str = "tooltip";

/// Inner sizes, logical px. The title bar adds about 28 px.
/// The editor is lower on a screen without that much room; its page scrolls.
const EDITOR_SIZE: (f64, f64) = (320.0, 660.0);
const OVERVIEW_SIZE: (f64, f64) = (340.0, 420.0);
const OVERVIEW_MIN_SIZE: (f64, f64) = (240.0, 160.0);
const TRANSFER_SIZE: (f64, f64) = (340.0, 380.0);
const TITLE_BAR: f64 = 28.0;

// ---------------------------------------------------------------- editor

/// What the editor page shows: a day, and the event in the form (none: a
/// new one).
#[derive(Clone, Serialize)]
pub struct EditorTarget {
    date: String,
    id: Option<String>,
}

/// The last target asked for; the editor's page asks for it once it has
/// loaded, so a date clicked while it loads is not lost.
#[derive(Default)]
pub struct Editor(Mutex<Option<EditorTarget>>);

pub fn editor_target(app: &AppHandle) -> Option<EditorTarget> {
    app.state::<Editor>().0.lock().unwrap().clone()
}

pub fn editor_shows(app: &AppHandle, date: &str) -> tauri::Result<()> {
    app.get_webview_window(EDITOR).map_or(Ok(()), |window| window.set_title(&editor_title(date)))
}

/// Opens the editor for `date`, or, if it is already open, asks its page to
/// show `date` and brings it forward; the page first asks about text not
/// yet saved, so the title changes only when it does (`editor_shows`).
/// It goes next to the calendar; for an event picked in the overview (`id`),
/// next to the overview.
pub fn open_editor(app: &AppHandle, date: String, id: Option<String>) -> tauri::Result<()> {
    hide_hover(app);
    let title = editor_title(&date);
    let anchor = if id.is_some() { OVERVIEW } else { CALENDAR };
    let target = EditorTarget { date, id };
    *app.state::<Editor>().0.lock().unwrap() = Some(target.clone());
    let switch_open_one = || -> tauri::Result<bool> {
        let Some(window) = app.get_webview_window(EDITOR) else { return Ok(false) };
        app.emit_to(EDITOR, "editor-open", &target)?;
        window.set_focus()?;
        Ok(true)
    };
    if switch_open_one()? {
        return Ok(());
    }

    let watch = StallWatch::start("open the editor", "waiting for another window to be built");
    let _one_at_a_time = building();
    // The second click of a double click: the first one has built it by now.
    if switch_open_one()? {
        return Ok(());
    }
    watch.step("reading the screen size");
    let size = (EDITOR_SIZE.0, editor_height(app, anchor));
    watch.step("building the window");
    let window = WebviewWindowBuilder::new(app, EDITOR, WebviewUrl::App("editor/index.html".into()))
        .title(title)
        .inner_size(size.0, size.1)
        .resizable(false)
        .minimizable(false)
        .maximizable(false)
        .always_on_top(true)
        .visible(false)
        .build()?;
    watch.step("placing the window");
    if let Some((corner, scale)) = position_beside(app, anchor, size) {
        desktop::move_window(&window, corner, scale)?;
    }
    window.show()?;
    window.set_focus()?;
    watch.until_main_thread_is_free(&window);
    Ok(())
}

/// The editor's inner height on the screen of the window `label`.
fn editor_height(app: &AppHandle, label: &str) -> f64 {
    let monitor = app.get_webview_window(label).and_then(|w| w.current_monitor().ok().flatten());
    monitor.map_or(EDITOR_SIZE.1, |m| fitting_height(EDITOR_SIZE.1, &Area::of(&m), m.scale_factor()))
}

/// `height` (logical px), or less so that it fits in `area` with a title bar.
fn fitting_height(height: f64, area: &Area, scale: f64) -> f64 {
    height.min(f64::from(area.bottom - area.y) / scale - TITLE_BAR).max(200.0)
}

/// "2026 年 12 月 14 日的事件"
fn editor_title(date: &str) -> String {
    let mut parts = date.split('-').map(|p| p.trim_start_matches('0'));
    match (parts.next(), parts.next(), parts.next()) {
        (Some(y), Some(m), Some(d)) => format!("{y} 年 {m} 月 {d} 日的事件"),
        _ => "事件".into(),
    }
}

/// Where a window of inner size `size` goes beside the window `label`: on
/// its right, or on its left when the right side of the screen has no
/// room; kept inside the screen. With the scale of that screen.
fn position_beside(app: &AppHandle, label: &str, size: (f64, f64)) -> Option<((i32, i32), f64)> {
    let window = app.get_webview_window(label)?;
    let pos = window.outer_position().ok()?;
    let outer = window.outer_size().ok()?;
    let monitor = window.current_monitor().ok()??;
    let scale = monitor.scale_factor();
    let area = Area::of(&monitor);
    let size = ((size.0 * scale) as i32, ((size.1 + TITLE_BAR) * scale) as i32);
    let gap = (10.0 * scale) as i32;
    let anchor = Anchor { x: pos.x, y: pos.y, width: outer.width as i32, height: outer.height as i32 };
    Some((beside(&anchor, size, &area, gap), scale))
}

// ---------------------------------------------------------------- overview

/// Opens the list of all events next to the calendar, or brings it
/// forward if it is already open.
pub fn open_overview(app: &AppHandle) -> tauri::Result<()> {
    let _one_at_a_time = building();
    if let Some(window) = app.get_webview_window(OVERVIEW) {
        return window.set_focus();
    }
    let window = WebviewWindowBuilder::new(app, OVERVIEW, WebviewUrl::App("overview/index.html".into()))
        .title("事件總覽")
        .inner_size(OVERVIEW_SIZE.0, OVERVIEW_SIZE.1)
        .min_inner_size(OVERVIEW_MIN_SIZE.0, OVERVIEW_MIN_SIZE.1)
        .minimizable(false)
        .maximizable(false)
        .visible(false)
        .build()?;
    if let Some((corner, scale)) = position_beside(app, CALENDAR, OVERVIEW_SIZE) {
        desktop::move_window(&window, corner, scale)?;
    }
    window.show()?;
    window.set_focus()
}

// ---------------------------------------------------------------- export and import

/// Opens "匯出與匯入" next to the calendar, or brings it forward if it is
/// already open.
pub fn open_transfer(app: &AppHandle) -> tauri::Result<()> {
    let _one_at_a_time = building();
    if let Some(window) = app.get_webview_window(TRANSFER) {
        return window.set_focus();
    }
    let window = WebviewWindowBuilder::new(app, TRANSFER, WebviewUrl::App("transfer/index.html".into()))
        .title("匯出與匯入")
        .inner_size(TRANSFER_SIZE.0, TRANSFER_SIZE.1)
        .resizable(false)
        .minimizable(false)
        .maximizable(false)
        .visible(false)
        .build()?;
    let handle = app.clone();
    window.on_window_event(move |event| {
        if matches!(event, tauri::WindowEvent::Destroyed) {
            transfer::forget_import(&handle);
        }
    });
    if let Some((corner, scale)) = position_beside(app, CALENDAR, TRANSFER_SIZE) {
        desktop::move_window(&window, corner, scale)?;
    }
    window.show()?;
    window.set_focus()
}

// ---------------------------------------------------------------- hover popup and toast

/// A date cell in the calendar page, in CSS px of that window.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct CellRect {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

#[derive(Clone, Debug, Serialize)]
pub struct TooltipContent {
    seq: u64,
    date: String,
    holidays: Vec<Holiday>,
    events: Vec<Occurrence>,
}

/// A short message in the middle of a window, such as "已新增事件".
#[derive(Clone, Debug, Serialize)]
pub struct ToastContent {
    seq: u64,
    text: String,
}

/// What the popup window shows: a day's holidays and events below a calendar
/// cell, or a toast. The page tells them apart by `kind`.
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum PopupContent {
    Hover(TooltipContent),
    Toast(ToastContent),
}

impl PopupContent {
    fn seq(&self) -> u64 {
        match self {
            PopupContent::Hover(c) => c.seq,
            PopupContent::Toast(c) => c.seq,
        }
    }
}

/// How long a toast may stay after it shows, if its page never says it
/// has faded out.
const TOAST_FALLBACK: Duration = Duration::from_secs(3);

/// Each show or hide gets a new number, so a late answer from the popup
/// page about an older show is ignored. With the content goes where it is
/// placed.
#[derive(Default)]
pub struct Tooltip {
    seq: AtomicU64,
    current: Mutex<Option<(PopupContent, Place)>>,
}

/// The calendar cell (hover) or the window to be centered on (toast), and
/// the screen it is on.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Place {
    anchor: Anchor,
    screen: Screen,
}

impl Tooltip {
    /// Makes the next show current; `make` gets its number.
    fn begin(&self, make: impl FnOnce(u64) -> PopupContent, place: Place) -> PopupContent {
        // Locked before counting: of two shows at once, the later number stays.
        let mut current = self.current.lock().unwrap();
        let seq = self.seq.fetch_add(1, Ordering::SeqCst) + 1;
        let content = make(seq);
        *current = Some((content.clone(), place));
        content
    }

    /// Forgets whatever shows.
    fn clear(&self) {
        let mut current = self.current.lock().unwrap();
        self.seq.fetch_add(1, Ordering::SeqCst);
        *current = None;
    }

    /// Forgets a hover popup, but not a toast; true if the window should
    /// be hidden.
    fn clear_hover(&self) -> bool {
        let mut current = self.current.lock().unwrap();
        if matches!(&*current, Some((PopupContent::Toast(_), _))) {
            return false;
        }
        self.seq.fetch_add(1, Ordering::SeqCst);
        *current = None;
        true
    }

    /// Forgets show number `seq` if it is still current; true if it was.
    fn clear_if(&self, seq: u64) -> bool {
        let mut current = self.current.lock().unwrap();
        if current.as_ref().is_none_or(|(content, _)| content.seq() != seq) {
            return false;
        }
        self.seq.fetch_add(1, Ordering::SeqCst);
        *current = None;
        true
    }

    /// Where show number `seq` goes, if it is still current.
    fn placement(&self, seq: u64) -> Option<(bool, Place)> {
        match &*self.current.lock().unwrap() {
            Some((content, place)) if content.seq() == seq => {
                Some((matches!(content, PopupContent::Toast(_)), *place))
            }
            _ => None,
        }
    }

    fn is_current(&self, seq: u64) -> bool {
        self.seq.load(Ordering::SeqCst) == seq
    }
}

/// Flow: Rust sends the content → the page lays it out and reports its
/// size (`place_tooltip`) → Rust sizes, places and shows the window.
pub fn show_tooltip(app: &AppHandle, date: &str, cell: CellRect) -> tauri::Result<()> {
    let state = app.state::<AppState>();
    let events = occurrences::between(&state.events.lock().unwrap().events, date, date);
    let show = state.settings.lock().unwrap().holidays;
    let holidays = holidays::between(&state.holidays.lock().unwrap(), show, date, date);
    if events.is_empty() && holidays.is_empty() {
        hide_hover(app);
        return Ok(());
    }
    let Some(calendar) = app.get_webview_window(CALENDAR) else { return Ok(()) };
    let pos = calendar.inner_position()?;
    let scale = calendar.scale_factor()?;
    let anchor = Anchor {
        x: pos.x + (cell.x * scale) as i32,
        y: pos.y + (cell.y * scale) as i32,
        width: (cell.width * scale) as i32,
        height: (cell.height * scale) as i32,
    };
    let Some(screen) = screen_of(&calendar, &anchor)? else { return Ok(()) };
    let date = date.to_string();
    let content = app
        .state::<Tooltip>()
        .begin(|seq| PopupContent::Hover(TooltipContent { seq, date, holidays, events }), Place { anchor, screen });
    send_popup(app, content)
}

/// Shows `text` in the middle of the window `caller` (the editor or the
/// overview), where the user is looking. It takes no clicks and no focus,
/// and the page hides it when it has faded out (`toast_done`).
pub fn show_toast(app: &AppHandle, caller: &WebviewWindow, text: &str) -> tauri::Result<()> {
    let (pos, size) = (caller.inner_position()?, caller.inner_size()?);
    let anchor = Anchor { x: pos.x, y: pos.y, width: size.width as i32, height: size.height as i32 };
    let Some(screen) = screen_of(caller, &anchor)? else { return Ok(()) };
    let text = text.to_string();
    let content =
        app.state::<Tooltip>().begin(|seq| PopupContent::Toast(ToastContent { seq, text }), Place { anchor, screen });
    send_popup(app, content)
}

/// Gives the popup page its new content, or makes the popup window: the
/// new page asks for the content itself (`tooltip_ready`) once it has
/// loaded, so nothing is sent before it can listen.
fn send_popup(app: &AppHandle, content: PopupContent) -> tauri::Result<()> {
    if app.get_webview_window(TOOLTIP).is_some() {
        return app.emit_to(TOOLTIP, "popup-show", content);
    }
    let watch = StallWatch::start("open the popup", "waiting for another window to be built");
    let _one_at_a_time = building();
    if app.get_webview_window(TOOLTIP).is_some() {
        return app.emit_to(TOOLTIP, "popup-show", content);
    }
    watch.step("building the window");
    let window = WebviewWindowBuilder::new(app, TOOLTIP, WebviewUrl::App("tooltip/index.html".into()))
        .title("DeskPebble")
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_top(true)
        // Like the calendar, on every Space.
        .visible_on_all_workspaces(true)
        .skip_taskbar(true)
        .resizable(false)
        .focused(false)
        .focusable(false)
        .visible(false)
        .inner_size(300.0, 200.0)
        .build()?;
    // Clicks and hovering go through to whatever is below.
    window.set_ignore_cursor_events(true)?;
    // Windows: not in the taskbar or Alt+Tab.
    desktop::make_tool_window(&window);
    watch.until_main_thread_is_free(&window);
    Ok(())
}

/// What the popup should show right now, for a page that just loaded.
pub fn tooltip_ready(app: &AppHandle) -> Option<PopupContent> {
    app.state::<Tooltip>().current.lock().unwrap().as_ref().map(|(content, _)| content.clone())
}

/// The page laid out show number `seq` at `width` × `height` CSS px.
pub fn place_tooltip(app: &AppHandle, seq: u64, width: f64, height: f64) -> tauri::Result<()> {
    let tooltip = app.state::<Tooltip>();
    let Some((toast, Place { anchor, screen: Screen { area, scale, .. } })) = tooltip.placement(seq) else {
        return Ok(());
    };
    let Some(window) = app.get_webview_window(TOOLTIP) else { return Ok(()) };
    let size = ((width * scale).ceil() as i32, (height * scale).ceil() as i32);
    let corner = if toast { centered(&anchor, size, &area) } else { below(&anchor, size, &area, (4.0 * scale) as i32) };
    window.set_size(LogicalSize::new(width, height))?;
    desktop::move_window(&window, corner, scale)?;
    // A late place must not bring back a popup hidden in the meantime.
    if tooltip.is_current(seq) {
        window.show()?;
        // Showing it has undone this.
        desktop::make_tool_window(&window);
        if toast {
            // In case the page never reports the end of the fade. Counted
            // from now, not from the request: the first toast may wait for
            // the popup window to be built.
            let app = app.clone();
            std::thread::spawn(move || {
                std::thread::sleep(TOAST_FALLBACK);
                toast_done(&app, seq);
            });
        }
    }
    Ok(())
}

/// Hides the hover popup; a toast stays until it has faded out.
pub fn hide_hover(app: &AppHandle) {
    if app.try_state::<Tooltip>().is_some_and(|t| t.clear_hover()) {
        hide_window(app);
    }
}

/// Hides whatever the popup window shows ("Hide all").
pub fn hide_popup(app: &AppHandle) {
    if let Some(tooltip) = app.try_state::<Tooltip>() {
        tooltip.clear();
    }
    hide_window(app);
}

/// Toast number `seq` has faded out: hidden, unless something newer shows.
pub fn toast_done(app: &AppHandle, seq: u64) {
    if app.try_state::<Tooltip>().is_some_and(|t| t.clear_if(seq)) {
        hide_window(app);
    }
}

fn hide_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(TOOLTIP) {
        let _ = window.hide();
    }
}

// ---------------------------------------------------------------- geometry

/// A rectangle on screen, physical px.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Anchor {
    x: i32,
    y: i32,
    width: i32,
    height: i32,
}

/// A part of the desktop, physical px: a screen, or its usable area
/// (without menu bar, Dock or taskbar).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Area {
    x: i32,
    y: i32,
    right: i32,
    bottom: i32,
}

impl Area {
    /// The usable area.
    fn of(monitor: &tauri::Monitor) -> Self {
        let wa = monitor.work_area();
        Area::new(&wa.position, &wa.size)
    }

    fn new(corner: &PhysicalPosition<i32>, size: &PhysicalSize<u32>) -> Self {
        Area { x: corner.x, y: corner.y, right: corner.x + size.width as i32, bottom: corner.y + size.height as i32 }
    }

    fn contains(&self, (x, y): (i32, i32)) -> bool {
        x >= self.x && x < self.right && y >= self.y && y < self.bottom
    }

    /// Moves a box of `size` at `(x, y)` fully inside the area if it fits.
    fn clamp(&self, (x, y): (i32, i32), (w, h): (i32, i32)) -> (i32, i32) {
        (x.min(self.right - w).max(self.x), y.min(self.bottom - h).max(self.y))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Screen {
    /// All of it: something under the taskbar is still on this screen.
    bounds: Area,
    /// The usable area.
    area: Area,
    scale: f64,
}

impl Screen {
    fn of(monitor: &tauri::Monitor) -> Self {
        Screen {
            bounds: Area::new(monitor.position(), monitor.size()),
            area: Area::of(monitor),
            scale: monitor.scale_factor(),
        }
    }
}

/// The screen that `part` of `window` is on; none if there is no screen.
fn screen_of(window: &WebviewWindow, part: &Anchor) -> tauri::Result<Option<Screen>> {
    let home = window.current_monitor()?.as_ref().map(Screen::of);
    let all: Vec<Screen> = window.available_monitors()?.iter().map(Screen::of).collect();
    Ok(pick_screen(home, &all, part))
}

/// The screen with the middle of `part`: `home`, the one its window is
/// mostly on, or else another one. `home` comes first because on macOS the
/// physical px of two screens with different scales can overlap. A middle
/// that is off every screen counts as on `home`.
fn pick_screen(home: Option<Screen>, all: &[Screen], part: &Anchor) -> Option<Screen> {
    let middle = (part.x + part.width / 2, part.y + part.height / 2);
    let mut screens = home.iter().chain(all);
    screens.find(|s| s.bounds.contains(middle)).copied().or(home).or(all.first().copied())
}

/// The popup's corner: below the cell, starting at its middle; flipped
/// to the left or above when it would leave the screen.
fn below(cell: &Anchor, (w, h): (i32, i32), area: &Area, gap: i32) -> (i32, i32) {
    let mid = cell.x + cell.width / 2;
    let x = if mid + w <= area.right { mid } else { mid - w };
    let y = if cell.y + cell.height + gap + h <= area.bottom { cell.y + cell.height + gap } else { cell.y - gap - h };
    area.clamp((x, y), (w, h))
}

/// The toast's corner: in the middle of the window `over`, kept on the
/// screen.
fn centered(over: &Anchor, (w, h): (i32, i32), area: &Area) -> (i32, i32) {
    area.clamp((over.x + (over.width - w) / 2, over.y + (over.height - h) / 2), (w, h))
}

/// The corner of the editor or the overview: right of `anchor`, or left.
fn beside(anchor: &Anchor, (w, h): (i32, i32), area: &Area, gap: i32) -> (i32, i32) {
    let right = anchor.x + anchor.width + gap;
    let x = if right + w <= area.right { right } else { anchor.x - gap - w };
    area.clamp((x, anchor.y), (w, h))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Area = Area { x: 0, y: 25, right: 1920, bottom: 985 };

    fn cell(x: i32, y: i32) -> Anchor {
        Anchor { x, y, width: 30, height: 30 }
    }

    /// A 1920 × 1080 screen at `x`, with a 25 px menu bar and a 95 px Dock.
    fn screen(x: i32) -> Screen {
        Screen {
            bounds: Area { x, y: 0, right: x + 1920, bottom: 1080 },
            area: Area { x, y: 25, right: x + 1920, bottom: 985 },
            scale: 1.0,
        }
    }

    #[test]
    fn a_cell_under_the_dock_is_still_on_its_screen() {
        let all = [screen(0), screen(1920)];
        // The calendar's last row is under the Dock of the second screen.
        let low = cell(2000, 1000);
        assert_eq!(pick_screen(Some(all[1]), &all, &low), Some(all[1]));
        assert_eq!(pick_screen(None, &all, &low), Some(all[1]));
        assert_eq!(below(&low, (200, 80), &all[1].area, 4), (2015, 905));
    }

    #[test]
    fn a_window_across_two_screens() {
        let all = [screen(0), screen(1920)];
        // Mostly on the first screen, but this cell is on the second one.
        assert_eq!(pick_screen(Some(all[0]), &all, &cell(1930, 100)), Some(all[1]));
        // Off every screen: the one its window is mostly on.
        assert_eq!(pick_screen(Some(all[1]), &all, &cell(2000, 1200)), Some(all[1]));
        assert_eq!(pick_screen(None, &all, &cell(2000, 1200)), Some(all[0]));
        assert_eq!(pick_screen(None, &[], &cell(0, 0)), None);
    }

    #[test]
    fn screens_whose_pixels_overlap() {
        // macOS, a 1440 × 900 screen at 200% and one at 100% right of it.
        let retina = Screen { bounds: Area { x: 0, y: 0, right: 2880, bottom: 1800 }, scale: 2.0, ..screen(0) };
        let right = screen(1440);
        let all = [retina, right];
        assert_eq!(pick_screen(Some(right), &all, &cell(1500, 100)), Some(right));
        assert_eq!(pick_screen(Some(retina), &all, &cell(1500, 100)), Some(retina));
    }

    #[test]
    fn popup_goes_below_and_right_of_the_cell() {
        assert_eq!(below(&cell(100, 100), (200, 80), &SCREEN, 4), (115, 134));
    }

    #[test]
    fn popup_flips_left_and_up_near_the_edges() {
        assert_eq!(below(&cell(1800, 100), (200, 80), &SCREEN, 4), (1615, 134));
        assert_eq!(below(&cell(100, 940), (200, 80), &SCREEN, 4), (115, 856));
    }

    #[test]
    fn popup_stays_on_screen_when_it_fits_nowhere_else() {
        // Taller than the space above and below: pinned to the top.
        assert_eq!(below(&cell(100, 400), (200, 900), &SCREEN, 4).1, 25);
    }

    #[test]
    fn toast_goes_in_the_middle_of_the_window() {
        // The editor, 320 × 660, beside the calendar.
        let editor = Anchor { x: 240, y: 88, width: 320, height: 660 };
        assert_eq!(centered(&editor, (120, 88), &SCREEN), (340, 374));
        // On a second screen on the left, at 200%.
        let left = Anchor { x: -2000, y: 200, width: 640, height: 1320 };
        let area = Area { x: -2880, y: 50, right: 0, bottom: 1800 };
        assert_eq!(centered(&left, (240, 176), &area), (-1800, 772));
    }

    #[test]
    fn toast_stays_on_screen_for_a_window_partly_off_it() {
        let editor = Anchor { x: 1850, y: 900, width: 320, height: 660 };
        assert_eq!(centered(&editor, (120, 88), &SCREEN), (1800, 897));
    }

    fn place() -> Place {
        Place { anchor: cell(0, 0), screen: screen(0) }
    }

    fn toast(seq: u64) -> PopupContent {
        PopupContent::Toast(ToastContent { seq, text: "已新增事件".into() })
    }

    fn hover(seq: u64) -> PopupContent {
        PopupContent::Hover(TooltipContent { seq, date: "2026-12-21".into(), holidays: vec![], events: vec![] })
    }

    #[test]
    fn leaving_the_calendar_does_not_hide_a_toast() {
        let tooltip = Tooltip::default();
        let seq = tooltip.begin(toast, place()).seq();
        assert!(!tooltip.clear_hover());
        assert!(tooltip.is_current(seq));
        assert_eq!(tooltip.placement(seq).map(|(is_toast, _)| is_toast), Some(true));
        // A hover popup is hidden.
        let seq = tooltip.begin(hover, place()).seq();
        assert!(tooltip.clear_hover());
        assert_eq!(tooltip.placement(seq), None);
    }

    #[test]
    fn a_late_answer_about_an_older_show_does_nothing() {
        let tooltip = Tooltip::default();
        let old = tooltip.begin(toast, place()).seq();
        let new = tooltip.begin(toast, place()).seq();
        assert_eq!(tooltip.placement(old), None);
        assert!(!tooltip.clear_if(old), "the old toast's fade must not hide the new one");
        assert!(tooltip.is_current(new));
        // A hover replaces the toast; the toast's end then does nothing.
        let hovered = tooltip.begin(hover, place()).seq();
        assert!(!tooltip.clear_if(new));
        assert!(tooltip.is_current(hovered));
        assert!(tooltip.clear_if(hovered));
        assert!(!tooltip.is_current(hovered));
    }

    #[test]
    fn editor_goes_beside_the_calendar() {
        let calendar = Anchor { x: 40, y: 60, width: 260, height: 250 };
        assert_eq!(beside(&calendar, (320, 458), &SCREEN, 10), (310, 60));
        let right_edge = Anchor { x: 1600, y: 600, width: 260, height: 250 };
        assert_eq!(beside(&right_edge, (320, 458), &SCREEN, 10), (1270, 527));
    }

    #[test]
    fn editor_is_lower_on_a_low_screen() {
        assert_eq!(fitting_height(660.0, &SCREEN, 1.0), 660.0);
        // 1366 × 768 at 125%, with a 50 px taskbar.
        let low = Area { x: 0, y: 0, right: 1366, bottom: 718 };
        let height = fitting_height(660.0, &low, 1.25);
        assert!(height < 660.0 && (height + TITLE_BAR) * 1.25 <= 718.5, "{height}");
    }

    #[test]
    fn editor_titles() {
        assert_eq!(editor_title("2026-12-14"), "2026 年 12 月 14 日的事件");
        assert_eq!(editor_title("2027-01-05"), "2027 年 1 月 5 日的事件");
    }
}
