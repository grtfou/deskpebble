use tauri::{AppHandle, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

/// Phase 0: one calendar-like and one note-like window to validate the
/// desktop-layer behaviour. Phase 1 replaces this with restored windows.
/// `--spike-notes=N` opens N note windows (default 1) for memory tests.
pub fn open_spike_windows(app: &AppHandle) -> tauri::Result<()> {
    let notes = std::env::args()
        .find_map(|a| a.strip_prefix("--spike-notes=").and_then(|n| n.parse::<usize>().ok()))
        .unwrap_or(1);

    // `--spike-note-at=X,Y` moves the first note, for tests in a free screen area.
    let note_at = std::env::args().find_map(|a| {
        let (x, y) = a.strip_prefix("--spike-note-at=")?.split_once(',')?;
        Some((x.parse::<f64>().ok()?, y.parse::<f64>().ok()?))
    });

    create_desk_window(app, "calendar", "calendar/index.html", (40.0, 60.0), (260.0, 250.0))?;
    for i in 0..notes {
        let x = 330.0 + 260.0 * (i % 4) as f64;
        let y = 60.0 + 260.0 * (i / 4) as f64;
        let (x, y) = if i == 0 { note_at.unwrap_or((x, y)) } else { (x, y) };
        create_desk_window(app, &format!("note-spike{i}"), "note/index.html", (x, y), (240.0, 240.0))?;
    }
    Ok(())
}

/// A borderless, transparent window pinned to the desktop layer.
/// It is built hidden, pinned, then shown, so it never flashes above
/// other windows.
pub fn create_desk_window(
    app: &AppHandle,
    label: &str,
    page: &str,
    position: (f64, f64),
    size: (f64, f64),
) -> tauri::Result<WebviewWindow> {
    let builder = WebviewWindowBuilder::new(app, label, WebviewUrl::App(page.into()))
        .title("DeskPebble")
        .inner_size(size.0, size.1)
        .min_inner_size(160.0, 120.0)
        .position(position.0, position.1)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .skip_taskbar(true)
        .resizable(true)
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
    // `--spike-ime-mouse` keeps WebKit's default routing, for A/B tests.
    if !has_flag("--spike-ime-mouse") {
        crate::desktop::route_mouse_past_input_method(&window);
    }
    if !has_flag("--spike-normal-level") {
        crate::desktop::pin_to_desktop(&window);
    }
    window.show()?;
    Ok(window)
}

fn has_flag(flag: &str) -> bool {
    std::env::args().any(|a| a == flag)
}

/// Phase 0 diagnostics (`--spike-debug`): shows what WebKit thinks of the
/// page's visibility and how often it paints, handles mouse moves and
/// updates the selection, once per second.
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
