//! Platform-specific code that keeps windows on the desktop layer:
//! above the desktop icons, below every normal window.

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::{pin_to_desktop, route_mouse_past_input_method, track_mouse_in_background};

/// Windows support is Phase 5 (`desktop/win.rs`): tool-window style and
/// surviving Win+D. Until then `always_on_bottom` is the only measure.
#[cfg(not(target_os = "macos"))]
pub fn pin_to_desktop(_window: &tauri::WebviewWindow) {}

#[cfg(not(target_os = "macos"))]
pub fn route_mouse_past_input_method(_window: &tauri::WebviewWindow) {}

#[cfg(not(target_os = "macos"))]
pub fn track_mouse_in_background(_window: &tauri::WebviewWindow) {}
