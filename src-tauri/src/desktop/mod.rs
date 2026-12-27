//! Platform-specific code that keeps windows on the desktop layer:
//! above the desktop icons, below every normal window. Also the system
//! dialog with the app's own icon.

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::{pin_to_desktop, route_mouse_past_input_method, show_info, track_mouse_in_background};

#[cfg(windows)]
mod win;
#[cfg(windows)]
pub use win::{make_tool_window, pin_to_desktop, set_low_memory, show_info, watch_show_desktop};

#[cfg(not(any(target_os = "macos", windows)))]
pub fn pin_to_desktop(_window: &tauri::WebviewWindow) {}

#[cfg(not(any(target_os = "macos", windows)))]
pub fn show_info(_app: &tauri::AppHandle, _title: &str, _message: &str) {}

/// Moves a window to `corner`: physical px of a screen with this `scale`.
///
/// macOS itself works in logical px, and `set_position` would convert with
/// the scale of the screen the window is on now, not of the one it goes to.
pub fn move_window(window: &tauri::WebviewWindow, (x, y): (i32, i32), scale: f64) -> tauri::Result<()> {
    if cfg!(target_os = "macos") {
        window.set_position(tauri::LogicalPosition::new(f64::from(x) / scale, f64::from(y) / scale))
    } else {
        window.set_position(tauri::PhysicalPosition::new(x, y))
    }
}

// macOS only: WebKit's input method and mouse tracking (see macos.rs).
#[cfg(not(target_os = "macos"))]
pub fn route_mouse_past_input_method(_window: &tauri::WebviewWindow) {}

#[cfg(not(target_os = "macos"))]
pub fn track_mouse_in_background(_window: &tauri::WebviewWindow) {}

// Windows only: tool-window style, Win+D, WebView2 memory (see win.rs).
#[cfg(not(windows))]
pub fn make_tool_window(_window: &tauri::WebviewWindow) {}

#[cfg(not(windows))]
pub fn watch_show_desktop() {}

#[cfg(not(windows))]
pub fn set_low_memory(_window: &tauri::WebviewWindow, _low: bool) {}
