//! Desktop windows: restore them at startup, remember where they are, keep
//! them on a screen, lock and unlock them, add and remove notes.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

use crate::applog::log_error;
use crate::desktop;
use crate::model::{self, Geometry, Note, MIN_WINDOW_SIZE, NOTE_SIZE};
use crate::state::AppState;
use crate::transfer::FoundNote;
use crate::tray::Opacity;

pub const CALENDAR: &str = "calendar";

pub fn note_label(id: &str) -> String {
    format!("note-{id}")
}

fn note_id(label: &str) -> Option<&str> {
    label.strip_prefix("note-")
}

/// The calendar or a note (not the editor or the hover popup).
fn is_desk_window(label: &str) -> bool {
    label == CALENDAR || note_id(label).is_some()
}

/// Held while a window is looked up and, if missing, built. Building waits
/// for the main thread, so without this two threads could both find no
/// window (a double click on a date) and build it twice; it also keeps one
/// WebView from being built in the middle of another. Never taken on the
/// main thread, which would then wait for itself.
pub fn building() -> MutexGuard<'static, ()> {
    static BUILDING: Mutex<()> = Mutex::new(());
    BUILDING.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Opens the calendar and every saved note, moving any window that ended
/// up off-screen (for example after unplugging a display) back into view.
pub fn restore_windows(app: &AppHandle) -> tauri::Result<()> {
    app.manage(GeometrySaver::start(app.clone()));
    rescue_off_screen(app);

    let state = app.state::<AppState>();
    let settings = state.settings.lock().unwrap().clone();
    let notes = state.notes.lock().unwrap().notes.clone();
    create_desk_window(app, CALENDAR, "calendar/index.html", settings.calendar.geometry, settings.locked)?;
    for note in notes {
        create_desk_window(app, &note_label(&note.id), "note/index.html", note.geometry, settings.locked)?;
    }
    Ok(())
}

/// Moves the windows that are off every screen (say, a screen was
/// unplugged) back onto the main one, and saves where they went.
/// Returns the labels of the windows moved, with their new geometry.
fn rescue_off_screen(app: &AppHandle) -> Vec<(String, Geometry)> {
    let state = app.state::<AppState>();
    let screens = Screens::get(app);
    let mut moved = 0;
    let mut changed = Vec::new();

    let calendar = state.settings.lock().unwrap().calendar.geometry;
    let fixed = screens.keep_visible(calendar, &mut moved);
    if fixed != calendar {
        state.update(&state.settings, |s| s.calendar.geometry = fixed);
        changed.push((CALENDAR.to_string(), fixed));
    }

    let notes: Vec<(String, Geometry)> =
        state.notes.lock().unwrap().notes.iter().map(|n| (n.id.clone(), n.geometry)).collect();
    for (id, geometry) in notes {
        let fixed = screens.keep_visible(geometry, &mut moved);
        if fixed != geometry {
            state.update(&state.notes, |file| {
                if let Some(n) = file.notes.iter_mut().find(|n| n.id == id) {
                    n.geometry = fixed;
                }
            });
            changed.push((note_label(&id), fixed));
        }
    }
    changed
}

/// Set when DeskPebble quits, so its windows closing is expected.
static QUITTING: AtomicBool = AtomicBool::new(false);

pub fn set_quitting() {
    QUITTING.store(true, Ordering::SeqCst);
}

/// A desk window destroyed without being deleted or quitting is built
/// again. On Windows this happens when Explorer restarts: the desktop
/// window that owns our windows (see desktop/win.rs) takes them along.
fn rebuild_later(app: &AppHandle, label: String) {
    if QUITTING.load(Ordering::SeqCst) {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        // Give Explorer time to bring the desktop back first.
        std::thread::sleep(Duration::from_secs(2));
        let _one_at_a_time = building();
        if QUITTING.load(Ordering::SeqCst) || app.get_webview_window(&label).is_some() {
            return;
        }
        let state = app.state::<AppState>();
        let locked = state.settings.lock().unwrap().locked;
        let geometry = if label == CALENDAR {
            Some(state.settings.lock().unwrap().calendar.geometry)
        } else {
            let id = note_id(&label).unwrap_or_default();
            // A deleted note is gone from the data: nothing to rebuild.
            state.notes.lock().unwrap().notes.iter().find(|n| n.id == id).map(|n| n.geometry)
        };
        let Some(geometry) = geometry else { return };
        let page = if label == CALENDAR { "calendar/index.html" } else { "note/index.html" };
        match create_desk_window(&app, &label, page, geometry, locked) {
            Ok(window) if is_hidden() => {
                let _ = window.hide();
            }
            Ok(_) => {}
            Err(err) => log_error!("cannot rebuild {label}: {err}"),
        }
    });
}

/// "Hide all" from the tray. Not saved: a restart shows everything.
static HIDDEN: AtomicBool = AtomicBool::new(false);

pub fn is_hidden() -> bool {
    HIDDEN.load(Ordering::SeqCst)
}

/// Hides or shows the calendar and every note. Showing also brings back
/// windows that ended up off every screen.
pub fn set_hidden(app: &AppHandle, hidden: bool) {
    HIDDEN.store(hidden, Ordering::SeqCst);
    crate::popups::hide_popup(app);
    if !hidden {
        for (label, g) in rescue_off_screen(app) {
            if let Some(window) = app.get_webview_window(&label) {
                let _ = desktop::move_window(&window, (g.x, g.y), Screens::get(app).scale_at(&g));
            }
        }
    }
    for (label, window) in app.webview_windows() {
        if is_desk_window(&label) {
            let _ = if hidden { window.hide() } else { show_desk_window(&window) };
        }
    }
    crate::tray::show_hidden(app, hidden);
}

/// Adds a note beside the calendar (see `beside_calendar`) and unlocks, so
/// it can be put in place.
pub fn create_note(app: &AppHandle) -> tauri::Result<()> {
    if is_hidden() {
        set_hidden(app, false);
    }
    let state = app.state::<AppState>();
    let taken: Vec<(i32, i32)> = state.notes.lock().unwrap().notes.iter().map(|n| (n.geometry.x, n.geometry.y)).collect();
    // Without a calendar window (it is being rebuilt), the main screen.
    let geometry = note_by_calendar(app, &taken).unwrap_or_else(|| Screens::get(app).new_note_geometry(&taken));
    let now = model::now_iso();
    let note = Note {
        id: model::new_id(),
        content: String::new(),
        color: model::DEFAULT_NOTE_COLOR.into(),
        hide_from_widget: false,
        geometry,
        created_at: now.clone(),
        updated_at: now,
    };
    state.update(&state.notes, |file| file.notes.push(note.clone()));

    if state.settings.lock().unwrap().locked {
        set_locked(app, false);
    }
    let _one_at_a_time = building();
    let window = create_desk_window(app, &note_label(&note.id), "note/index.html", geometry, false)?;
    window.set_focus()?;
    Ok(())
}

pub fn delete_note(app: &AppHandle, id: &str) {
    let state = app.state::<AppState>();
    state.update(&state.notes, |file| file.notes.retain(|n| n.id != id));
    if let Some(window) = app.get_webview_window(&note_label(id)) {
        let _ = window.destroy();
    }
}

/// Asks the notes to save what was typed in the last half second, and gives
/// them 0.3 s for it. Never on the main thread, which has to answer them.
pub fn flush_notes(app: &AppHandle) {
    let _ = app.emit("flush", ());
    std::thread::sleep(Duration::from_millis(300));
}

/// Finds a place for the imported notes that are not among `here`: where
/// their window was, if a screen has that place; else beside the calendar.
pub fn place_notes(app: &AppHandle, here: &[Note], found: &mut [FoundNote]) {
    let screens = Screens::get(app);
    let mut taken: Vec<(i32, i32)> = here.iter().map(|n| (n.geometry.x, n.geometry.y)).collect();
    let mut moved = 0;
    for FoundNote { note, placed } in found {
        if here.iter().any(|n| n.id == note.id) {
            continue;
        }
        note.geometry = if *placed {
            screens.keep_visible(note.geometry, &mut moved)
        } else {
            note_by_calendar(app, &taken).unwrap_or_else(|| screens.new_note_geometry(&taken))
        };
        taken.push((note.geometry.x, note.geometry.y));
    }
}

/// After an import changed the notes from `before` to `after`: closes, opens
/// and redraws their windows.
pub fn show_notes(app: &AppHandle, before: &[Note], after: &[Note]) {
    if is_hidden() {
        set_hidden(app, false);
    }
    for gone in before.iter().filter(|b| !after.iter().any(|a| a.id == b.id)) {
        if let Some(window) = app.get_webview_window(&note_label(&gone.id)) {
            let _ = window.destroy();
        }
    }
    let locked = app.state::<AppState>().settings.lock().unwrap().locked;
    for note in after {
        let label = note_label(&note.id);
        match before.iter().find(|b| b.id == note.id) {
            Some(old) if old.content == note.content && old.color == note.color => {}
            Some(_) => {
                let _ = app.emit_to(label, "note-replaced", ());
            }
            None => {
                let _one_at_a_time = building();
                if let Err(err) = create_desk_window(app, &label, "note/index.html", note.geometry, locked) {
                    log_error!("cannot open an imported note: {err}");
                }
            }
        }
    }
}

/// Locked: no moving or resizing; dates and notes still work.
pub fn set_locked(app: &AppHandle, locked: bool) {
    let state = app.state::<AppState>();
    state.update(&state.settings, |s| s.locked = locked);
    // Only desk windows: the editor and the popup never resize.
    for (label, window) in app.webview_windows() {
        if is_desk_window(&label) {
            let _ = window.set_resizable(!locked);
            keep_off_taskbar(&window);
        }
    }
    let _ = app.emit("lock-changed", locked);
    crate::tray::show_locked(app, locked);
}

/// Background opacity (0.5 to 1.0) of the calendar or of every note.
pub fn set_opacity(app: &AppHandle, which: Opacity, opacity: f64) {
    let opacity = opacity.clamp(0.5, 1.0);
    let state = app.state::<AppState>();
    state.update(&state.settings, |s| match which {
        Opacity::Calendar => s.calendar.opacity = opacity,
        Opacity::Notes => s.note_opacity = opacity,
    });
    show_opacity(app, which, opacity);
}

/// Shows an opacity that is already in the settings.
pub fn show_opacity(app: &AppHandle, which: Opacity, opacity: f64) {
    let _ = match which {
        Opacity::Calendar => app.emit_to(CALENDAR, "calendar-opacity", opacity),
        Opacity::Notes => app.emit("note-opacity", opacity),
    };
    crate::tray::show_opacity(app, which, opacity);
}

/// A borderless, transparent window pinned to the desktop layer.
/// It is built hidden, placed and pinned, then shown, so it never flashes
/// above other windows or in the wrong place.
fn create_desk_window(
    app: &AppHandle,
    label: &str,
    page: &str,
    geometry: Geometry,
    locked: bool,
) -> tauri::Result<WebviewWindow> {
    let builder = WebviewWindowBuilder::new(app, label, WebviewUrl::App(page.into()))
        .title("DeskPebble")
        .inner_size(geometry.width, geometry.height)
        .min_inner_size(MIN_WINDOW_SIZE.0, MIN_WINDOW_SIZE.1)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .skip_taskbar(true)
        .resizable(!locked)
        // A double click on the drag strip (or, on Windows, a drag to the
        // top of the screen) must not make it fill the screen.
        .maximizable(false)
        .focused(false)
        .visible(false);

    #[cfg(windows)]
    let builder = builder.always_on_bottom(true);

    let builder = if has_flag("--spike-debug") {
        builder.initialization_script(DEBUG_OVERLAY)
    } else {
        builder
    };

    let window = builder.build()?;
    desktop::move_window(&window, (geometry.x, geometry.y), Screens::get(app).scale_at(&geometry))?;
    // `--spike-ime-mouse` keeps WebKit's default routing, for A/B tests.
    if !has_flag("--spike-ime-mouse") {
        desktop::route_mouse_past_input_method(&window);
    }
    if !has_flag("--spike-normal-level") {
        desktop::pin_to_desktop(&window);
    }
    desktop::track_mouse_in_background(&window);
    // Windows: WebView2 uses less memory while a desk window is not in use.
    // `--spike-normal-memory` turns this off, to compare.
    let low_memory = cfg!(windows) && !has_flag("--spike-normal-memory");
    if low_memory {
        desktop::set_low_memory(&window, true);
    }

    let saver = app.state::<GeometrySaver>().sender();
    let name = label.to_string();
    let handle = app.clone();
    window.on_window_event(move |event| match event {
        tauri::WindowEvent::Moved(_) | tauri::WindowEvent::Resized(_) => {
            let _ = saver.send(name.clone());
        }
        tauri::WindowEvent::Focused(focused) if low_memory => {
            if let Some(window) = handle.get_webview_window(&name) {
                desktop::set_low_memory(&window, !focused);
            }
        }
        tauri::WindowEvent::Destroyed => rebuild_later(&handle, name.clone()),
        _ => {}
    });

    show_desk_window(&window)?;
    Ok(window)
}

fn show_desk_window(window: &WebviewWindow) -> tauri::Result<()> {
    window.show()?;
    keep_off_taskbar(window);
    Ok(())
}

/// Windows: sets the tool-window style again, which showing, locking and
/// unlocking a window undo (see desktop/win.rs).
fn keep_off_taskbar(window: &WebviewWindow) {
    if !has_flag("--spike-normal-level") {
        desktop::make_tool_window(window);
    }
}

pub fn has_flag(flag: &str) -> bool {
    std::env::args().any(|a| a == flag)
}

// ---------------------------------------------------------------- position memory

/// Saves a window's position and size 0.5 s after it stops moving, so a
/// drag does not write the file on every step. One thread for all windows.
struct GeometrySaver {
    tx: Mutex<Sender<String>>,
}

const SAVE_DELAY: Duration = Duration::from_millis(500);

impl GeometrySaver {
    fn start(app: AppHandle) -> Self {
        let (tx, rx) = mpsc::channel::<String>();
        std::thread::spawn(move || {
            let mut due: HashMap<String, Instant> = HashMap::new();
            loop {
                let wait = due
                    .values()
                    .min()
                    .map(|t| t.saturating_duration_since(Instant::now()))
                    .unwrap_or(Duration::from_secs(3600));
                match rx.recv_timeout(wait) {
                    Ok(label) => {
                        due.insert(label, Instant::now() + SAVE_DELAY);
                    }
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => return,
                }
                let now = Instant::now();
                let ready: Vec<String> = due.iter().filter(|(_, t)| **t <= now).map(|(l, _)| l.clone()).collect();
                for label in ready {
                    due.remove(&label);
                    save_geometry(&app, &label);
                }
            }
        });
        Self { tx: Mutex::new(tx) }
    }

    fn sender(&self) -> Sender<String> {
        self.tx.lock().unwrap().clone()
    }
}

fn save_geometry(app: &AppHandle, label: &str) {
    let Some(window) = app.get_webview_window(label) else { return };
    // Windows puts a minimized window far off every screen.
    if window.is_minimized().unwrap_or(false) {
        return;
    }
    let (Ok(pos), Ok(size), Ok(scale)) = (window.outer_position(), window.inner_size(), window.scale_factor()) else {
        return;
    };
    let now = Geometry {
        x: pos.x,
        y: pos.y,
        width: (f64::from(size.width) / scale).round(),
        height: (f64::from(size.height) / scale).round(),
    };
    let state = app.state::<AppState>();
    if label == CALENDAR {
        if !same_place(&state.settings.lock().unwrap().calendar.geometry, &now) {
            state.update(&state.settings, |s| s.calendar.geometry = now);
        }
    } else if let Some(id) = note_id(label) {
        let stored = state.notes.lock().unwrap().notes.iter().find(|n| n.id == id).map(|n| n.geometry);
        if stored.is_some_and(|g| !same_place(&g, &now)) {
            state.update(&state.notes, |file| {
                if let Some(n) = file.notes.iter_mut().find(|n| n.id == id) {
                    n.geometry = now;
                }
            });
        }
    }
}

/// Equal up to the rounding of fractional display scales.
fn same_place(a: &Geometry, b: &Geometry) -> bool {
    a.x == b.x && a.y == b.y && (a.width - b.width).abs() < 1.0 && (a.height - b.height).abs() < 1.0
}

// ---------------------------------------------------------------- screens

/// A screen's usable area (without menu bar, Dock or taskbar), physical px.
#[derive(Clone, Copy, Debug)]
struct Area {
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    scale: f64,
}

struct Screens {
    areas: Vec<Area>,
    primary: Option<Area>,
}

impl Screens {
    fn get(app: &AppHandle) -> Self {
        let area = |m: &tauri::Monitor| {
            let wa = m.work_area();
            Area {
                x: wa.position.x,
                y: wa.position.y,
                width: wa.size.width as i32,
                height: wa.size.height as i32,
                scale: m.scale_factor(),
            }
        };
        let areas = app.available_monitors().unwrap_or_default().iter().map(area).collect();
        let primary = app.primary_monitor().ok().flatten().as_ref().map(area);
        Self { areas, primary }
    }

    /// The window's top strip (where it is dragged from) must overlap some
    /// screen by at least 40 px, or the window moves to where new notes go
    /// on the main screen. `moved` counts the moved windows, so they do not
    /// land on each other.
    fn keep_visible(&self, g: Geometry, moved: &mut i32) -> Geometry {
        if self.areas.is_empty() || self.areas.iter().any(|a| strip_visible(&g, a)) {
            return g;
        }
        let Some((x, y)) = self.centred(g.width, *moved) else { return g };
        *moved += 1;
        Geometry { x, y, ..g }
    }

    /// The scale of the screen that a window at `g` is on. The main screen
    /// comes first: on macOS the physical px of two screens with different
    /// scales can overlap, and the saved position does not say which it was.
    fn scale_at(&self, g: &Geometry) -> f64 {
        let on = self.primary.iter().chain(&self.areas).find(|a| strip_visible(g, a));
        on.or(self.primary.as_ref()).map_or(1.0, |a| a.scale)
    }

    /// A new note when there is no calendar window to put it beside:
    /// centred on the main screen, a quarter of the way down;
    /// if a note already sits there, the next spot 30 px lower and to the
    /// right (8 spots, then they repeat).
    fn new_note_geometry(&self, taken: &[(i32, i32)]) -> Geometry {
        let (width, height) = NOTE_SIZE;
        let free = (0..8).filter_map(|k| self.centred(width, k)).find(|&(x, y)| {
            !taken.iter().any(|&(tx, ty)| (tx - x).abs() < 10 && (ty - y).abs() < 10)
        });
        let (x, y) = free.or_else(|| self.centred(width, taken.len() as i32)).unwrap_or((300, 200));
        Geometry { x, y, width, height }
    }

    /// Top-left corner, in physical px, for the `nth` window placed by us.
    fn centred(&self, width: f64, nth: i32) -> Option<(i32, i32)> {
        let p = self.primary.or(self.areas.first().copied())?;
        let offset = (30.0 * f64::from(nth % 8) * p.scale) as i32;
        Some((p.x + (p.width - (width * p.scale) as i32) / 2 + offset, p.y + p.height / 4 + offset))
    }
}

/// A rectangle on screen, physical px.
#[derive(Clone, Copy, Debug)]
struct Rect {
    x: i32,
    y: i32,
    width: i32,
    height: i32,
}

/// A new note beside the calendar window, on the calendar's screen.
fn note_by_calendar(app: &AppHandle, taken: &[(i32, i32)]) -> Option<Geometry> {
    let calendar = app.get_webview_window(CALENDAR)?;
    let pos = calendar.outer_position().ok()?;
    let size = calendar.outer_size().ok()?;
    let monitor = calendar.current_monitor().ok()??;
    let wa = monitor.work_area();
    let area = Area {
        x: wa.position.x,
        y: wa.position.y,
        width: wa.size.width as i32,
        height: wa.size.height as i32,
        scale: monitor.scale_factor(),
    };
    let calendar = Rect { x: pos.x, y: pos.y, width: size.width as i32, height: size.height as i32 };
    let (x, y) = beside_calendar(calendar, &area, taken);
    Some(Geometry { x, y, width: NOTE_SIZE.0, height: NOTE_SIZE.1 })
}

/// Top-left corner, physical px, of a new note: 10 px right of the
/// calendar, top edges lined up; else left of it, below it, above it. A
/// side is used only if the whole note fits on the calendar's screen
/// `area`. A spot where a note already is (within 10 px) moves 30 px down
/// and away from the calendar (up, for the side above), at most 7 times,
/// before the next side is tried; a moved spot stops at the screen's edges.
fn beside_calendar(cal: Rect, area: &Area, taken: &[(i32, i32)]) -> (i32, i32) {
    let s = area.scale;
    let (w, h) = ((NOTE_SIZE.0 * s) as i32, (NOTE_SIZE.1 * s) as i32);
    let gap = (10.0 * s) as i32;
    let step = (30.0 * s) as i32;
    let (right, bottom) = (area.x + area.width, area.y + area.height);
    let keep_x = |x: i32| x.min(right - w).max(area.x);
    let keep_y = |y: i32| y.min(bottom - h).max(area.y);
    let fits = |(x, y): (i32, i32)| x >= area.x && y >= area.y && x + w <= right && y + h <= bottom;
    let free = |(x, y): (i32, i32)| !taken.iter().any(|&(tx, ty)| (tx - x).abs() < 10 && (ty - y).abs() < 10);

    // Each side: the corner (its other axis kept on screen), and which way
    // a taken spot moves.
    let sides = [
        ((cal.x + cal.width + gap, keep_y(cal.y)), (step, step)), // right
        ((cal.x - gap - w, keep_y(cal.y)), (-step, step)),        // left
        ((keep_x(cal.x), cal.y + cal.height + gap), (step, step)), // below
        ((keep_x(cal.x), cal.y - gap - h), (step, -step)),         // above
    ];
    let mut order: Vec<_> = sides.into_iter().filter(|&(corner, _)| fits(corner)).collect();
    if order.is_empty() {
        // The screen is too small for the calendar and a note side by side.
        let ((x, y), dir) = sides[0];
        order.push(((keep_x(x), keep_y(y)), dir));
    }
    for &((x, y), (dx, dy)) in &order {
        for k in 0..8 {
            let spot = (keep_x(x + k * dx), keep_y(y + k * dy));
            if free(spot) {
                return spot;
            }
        }
    }
    // Every spot is taken: the first one again.
    order[0].0
}

fn strip_visible(g: &Geometry, a: &Area) -> bool {
    let width = (g.width * a.scale) as i32;
    let strip = (12.0 * a.scale) as i32;
    let overlap_x = (g.x + width).min(a.x + a.width) - g.x.max(a.x);
    let overlap_y = (g.y + strip).min(a.y + a.height) - g.y.max(a.y);
    overlap_x >= (40.0 * a.scale) as i32 && overlap_y > 0
}

// ---------------------------------------------------------------- diagnostics

/// Diagnostics (`--spike-debug`): shows what WebKit thinks of the page's
/// visibility and how often it paints, handles mouse moves and updates the
/// selection, once per second.
const DEBUG_OVERLAY: &str = r#"
window.addEventListener('DOMContentLoaded', () => {
  const box = document.createElement('div');
  box.style.cssText = 'position:fixed;left:2px;bottom:2px;font:9px monospace;background:rgba(0,0,0,.7);color:#0f0;padding:1px 3px;z-index:99;pointer-events:none;white-space:pre';
  document.body.appendChild(box);
  let raf = 0, mm = 0, sel = 0, gap = 0, lat = 0, last = performance.now();
  let peak = { mm: 0, gap: 0, lat: 0 };
  (function loop(t) {
    raf++;
    if (t) { gap = Math.max(gap, t - last); last = t; }
    requestAnimationFrame(loop);
  })();
  document.addEventListener('mousemove', (e) => {
    mm++;
    lat = Math.max(lat, performance.now() - e.timeStamp);
  }, true);
  document.addEventListener('selectionchange', () => sel++);
  setInterval(() => {
    peak = { mm: Math.max(peak.mm, mm), gap: Math.max(peak.gap, gap), lat: Math.max(peak.lat, lat) };
    box.textContent = `${document.visibilityState} focus=${document.hasFocus()}\nraf=${raf} mm=${mm} sel=${sel} gap=${gap|0}ms lat=${lat|0}ms\npeak mm=${peak.mm} gap=${peak.gap|0}ms lat=${peak.lat|0}ms`;
    raf = mm = sel = gap = lat = 0;
  }, 1000);
});
"#;

#[cfg(test)]
mod tests {
    use super::*;

    fn screens(areas: Vec<Area>) -> Screens {
        Screens { primary: areas.first().copied(), areas }
    }

    const MAIN: Area = Area { x: 0, y: 25, width: 1920, height: 1055, scale: 1.0 };
    const RIGHT: Area = Area { x: 1920, y: 0, width: 2560, height: 1440, scale: 1.0 };

    fn at(x: i32, y: i32) -> Geometry {
        Geometry { x, y, width: 240.0, height: 240.0 }
    }

    #[test]
    fn windows_on_a_screen_stay() {
        let s = screens(vec![MAIN, RIGHT]);
        let mut moved = 0;
        assert_eq!(s.keep_visible(at(100, 100), &mut moved), at(100, 100));
        assert_eq!(s.keep_visible(at(3000, 500), &mut moved), at(3000, 500));
        // Mostly off the left edge, but 60 px of the strip still shows.
        assert_eq!(s.keep_visible(at(-180, 300), &mut moved), at(-180, 300));
        assert_eq!(moved, 0);
    }

    #[test]
    fn windows_off_screen_come_back_staggered() {
        let s = screens(vec![MAIN]);
        let mut moved = 0;
        // Was on the unplugged right screen.
        assert_eq!(s.keep_visible(at(3000, 500), &mut moved), at(840, 288));
        // Only 20 px of the strip visible on the left.
        assert_eq!(s.keep_visible(at(-220, 300), &mut moved), at(870, 318));
        // Strip hidden under the menu bar.
        assert_eq!(s.keep_visible(at(500, 5), &mut moved), at(900, 348));
        assert_eq!(moved, 3);
    }

    #[test]
    fn new_notes_take_the_first_free_spot() {
        let s = screens(vec![MAIN]);
        let first = s.new_note_geometry(&[]);
        assert_eq!((first.x, first.y), (840, 25 + 263));
        let second = s.new_note_geometry(&[(840, 288)]);
        assert_eq!((second.x, second.y), (870, 318));
        // The first note was deleted: its spot is free again, and a note
        // moved by hand elsewhere does not block anything.
        let again = s.new_note_geometry(&[(870, 318), (100, 100)]);
        assert_eq!((again.x, again.y), (840, 288));
        // All 8 spots taken: spots repeat.
        let all: Vec<(i32, i32)> = (0..8).map(|k| (840 + 30 * k, 288 + 30 * k)).collect();
        assert_eq!(s.new_note_geometry(&all), first);
    }

    #[test]
    fn scale_of_the_screen_a_window_is_on() {
        let retina = Area { x: 0, y: 50, width: 2880, height: 1750, scale: 2.0 };
        let right = Area { x: 2880, y: 0, width: 1920, height: 1080, scale: 1.0 };
        let s = screens(vec![retina, right]);
        assert_eq!(s.scale_at(&at(100, 100)), 2.0);
        assert_eq!(s.scale_at(&at(3000, 100)), 1.0);
        // Off every screen: the main one.
        assert_eq!(s.scale_at(&at(9000, 100)), 2.0);
        assert_eq!(screens(vec![]).scale_at(&at(100, 100)), 1.0);
    }

    fn cal(x: i32, y: i32, width: i32, height: i32) -> Rect {
        Rect { x, y, width, height }
    }

    /// MAIN's usable area ends at x 1920, y 1080; a note is 240 × 240.
    #[test]
    fn new_note_goes_right_of_the_calendar() {
        assert_eq!(beside_calendar(cal(40, 60, 260, 250), &MAIN, &[]), (310, 60));
        // Low on the screen: moved up so the whole note shows.
        assert_eq!(beside_calendar(cal(40, 900, 260, 170), &MAIN, &[]), (310, 840));
        // Calendar under the menu bar: the note starts below it.
        assert_eq!(beside_calendar(cal(40, 0, 260, 250), &MAIN, &[]), (310, 25));
    }

    #[test]
    fn new_note_changes_side_when_it_does_not_fit() {
        // No room on the right: left.
        assert_eq!(beside_calendar(cal(1650, 60, 260, 250), &MAIN, &[]), (1400, 60));
        // No room on either side: below, kept on screen.
        assert_eq!(beside_calendar(cal(100, 60, 1700, 250), &MAIN, &[]), (100, 320));
        // Partly off the left edge: below, moved onto the screen.
        assert_eq!(beside_calendar(cal(-100, 60, 1900, 300), &MAIN, &[]), (0, 370));
        // No room below either: above.
        assert_eq!(beside_calendar(cal(100, 700, 1700, 300), &MAIN, &[]), (100, 450));
    }

    #[test]
    fn new_note_stays_on_the_calendars_screen() {
        let left_edge_of_right_screen = cal(1930, 100, 2400, 300);
        // Left of the calendar would be on MAIN: below it instead.
        assert_eq!(beside_calendar(left_edge_of_right_screen, &RIGHT, &[]), (1930, 410));
        assert_eq!(beside_calendar(cal(2000, 100, 260, 250), &RIGHT, &[]), (2270, 100));
        // Right edge of the right screen: left of the calendar.
        assert_eq!(beside_calendar(cal(4200, 100, 260, 250), &RIGHT, &[]), (3950, 100));
    }

    #[test]
    fn new_notes_are_staggered_not_stacked() {
        let c = cal(40, 60, 260, 250);
        assert_eq!(beside_calendar(c, &MAIN, &[(310, 60)]), (340, 90));
        assert_eq!(beside_calendar(c, &MAIN, &[(310, 60), (340, 90), (100, 100)]), (370, 120));
        // A deleted note's spot is free again.
        assert_eq!(beside_calendar(c, &MAIN, &[(340, 90)]), (310, 60));
        // Left side: staggered away from the calendar, to the left.
        let right_edge = cal(1650, 60, 260, 250);
        assert_eq!(beside_calendar(right_edge, &MAIN, &[(1400, 60)]), (1370, 90));
    }

    #[test]
    fn staggered_notes_stop_at_the_screen_edge() {
        // The right side fits with 30 px to spare.
        let c = cal(1380, 60, 260, 250);
        assert_eq!(beside_calendar(c, &MAIN, &[(1650, 60)]), (1680, 90));
        assert_eq!(beside_calendar(c, &MAIN, &[(1650, 60), (1680, 90)]), (1680, 120));
        // All 8 spots on the right taken: the left side.
        let right: Vec<(i32, i32)> = (0..8).map(|k| ((1650 + 30 * k).min(1680), 60 + 30 * k)).collect();
        assert_eq!(beside_calendar(c, &MAIN, &right), (1130, 60));
    }

    #[test]
    fn new_note_on_a_retina_screen() {
        let retina = Area { x: 0, y: 50, width: 2880, height: 1750, scale: 2.0 };
        // Gap 20 physical px; the note is 480 physical px wide.
        assert_eq!(beside_calendar(cal(80, 120, 520, 500), &retina, &[]), (620, 120));
        assert_eq!(beside_calendar(cal(80, 120, 520, 500), &retina, &[(620, 120)]), (680, 180));
        assert_eq!(beside_calendar(cal(2300, 120, 520, 500), &retina, &[]), (1800, 120));
    }

    #[test]
    fn retina_scale_is_respected() {
        let retina = Area { x: 0, y: 50, width: 2880, height: 1750, scale: 2.0 };
        let s = screens(vec![retina]);
        let mut moved = 0;
        // 240 logical = 480 physical wide; 30 physical visible is too little.
        assert_eq!(s.keep_visible(at(-450, 400), &mut moved), at(1200, 487));
        assert_eq!(s.keep_visible(at(-400, 400), &mut moved), at(-400, 400));
    }
}
