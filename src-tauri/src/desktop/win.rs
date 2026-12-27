//! Windows: keeps the calendar and notes on the desktop.
//!
//! - Tool-window style: no taskbar button and not in Alt+Tab
//!   (`skip_taskbar` alone still leaves them in Alt+Tab). The window
//!   library writes its own styles again whenever a window is shown,
//!   hidden, locked or unlocked, so `make_tool_window` must follow each.
//! - Owned by the desktop window (Progman), so Win+D and "Show desktop"
//!   leave them alone. Backup: when the desktop comes to the front, any
//!   desk window that was minimized or hidden anyway is shown again, and
//!   any that lost its owner (Explorer restarted) is given the new one.
//! - `always_on_bottom` (set when the window is built) keeps them below
//!   every normal window.
//! - WebView2 memory: a desk window that is not in use asks WebView2 for
//!   its low memory target.
//!
//! This file is only compiled on Windows, so it can only be built and
//! tested on the Win10 machine.

use std::sync::{LazyLock, Mutex};

use tauri::utils::platform::WINDOWS_APP_ICON_RESOURCE_ID;
use tauri::{AppHandle, WebviewWindow};
use webview2_com::Microsoft::Web::WebView2::Win32::{
    ICoreWebView2_19, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
};
use windows::core::{w, Interface, HSTRING, PCWSTR};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Accessibility::{SetWinEventHook, HWINEVENTHOOK};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowW, GetClassNameW, GetWindowLongPtrW, IsIconic, IsWindow, IsWindowVisible, MessageBoxIndirectW,
    SetWindowLongPtrW, SetWindowPos, ShowWindow, EVENT_SYSTEM_FOREGROUND, GWLP_HWNDPARENT, GWL_EXSTYLE,
    HWND_BOTTOM, MB_OK, MB_SETFOREGROUND, MB_USERICON, MSGBOXPARAMSW,
    SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SW_SHOWNOACTIVATE,
    WINEVENT_OUTOFCONTEXT, WS_EX_APPWINDOW, WS_EX_TOOLWINDOW,
};

use crate::applog::log_error;

/// The desk windows, as plain numbers (an HWND cannot cross threads).
static DESK: Mutex<Vec<isize>> = Mutex::new(Vec::new());

/// `--spike-no-desktop-owner`: no owner, to compare. An owner in another
/// process (Explorer) ties the two programs' input together; when Explorer
/// restarts, its new desktop window must own ours again (`on_foreground`),
/// and if ours were closed along with the old one they are rebuilt
/// (`window_manager::rebuild_later`).
static USE_OWNER: LazyLock<bool> =
    LazyLock::new(|| !crate::window_manager::has_flag("--spike-no-desktop-owner"));

/// Explorer's desktop window, if Explorer is running.
unsafe fn desktop_window() -> Option<HWND> {
    unsafe { FindWindowW(w!("Progman"), PCWSTR::null()) }.ok().filter(|h| !h.is_invalid())
}

/// Puts a calendar or note window on the desktop (see the file comment).
/// Runs on the main thread, before the window is first shown.
pub fn pin_to_desktop(window: &WebviewWindow) {
    let Ok(hwnd) = window.hwnd() else {
        return;
    };
    let raw = hwnd.0 as isize;
    let _ = window.run_on_main_thread(move || {
        let hwnd = HWND(raw as _);
        // SAFETY: `hwnd` is the live window Tauri just built, and this
        // runs on the thread that owns it.
        unsafe {
            set_tool_window(hwnd);
            // Without an owner, Win+D is handled by `on_foreground` alone.
            if *USE_OWNER {
                if let Some(desktop) = desktop_window() {
                    SetWindowLongPtrW(hwnd, GWLP_HWNDPARENT, desktop.0 as isize);
                }
            }
            let _ = SetWindowPos(hwnd, Some(HWND_BOTTOM), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
        }
        DESK.lock().unwrap().push(raw);
    });
}

/// Keeps a window (the calendar, a note, the hover popup) out of the taskbar
/// and Alt+Tab. Needed again after each change of the window (see the file
/// comment).
pub fn make_tool_window(window: &WebviewWindow) {
    let Ok(hwnd) = window.hwnd() else {
        return;
    };
    let raw = hwnd.0 as isize;
    let _ = window.run_on_main_thread(move || {
        // SAFETY: a live window of ours, on its own thread.
        unsafe { set_tool_window(HWND(raw as _)) };
    });
}

unsafe fn set_tool_window(hwnd: HWND) {
    unsafe {
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let ex = (ex | WS_EX_TOOLWINDOW.0 as isize) & !(WS_EX_APPWINDOW.0 as isize);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex);
        let _ = SetWindowPos(
            hwnd,
            None,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
    }
}

/// The Win+D backup: watches which window comes to the front. Call once,
/// on the main thread (the hook calls back on the thread that set it).
pub fn watch_show_desktop() {
    // SAFETY: an out-of-context hook with a plain function callback.
    unsafe {
        let _ = SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            None,
            Some(on_foreground),
            0,
            0,
            WINEVENT_OUTOFCONTEXT,
        );
    }
}

unsafe extern "system" fn on_foreground(
    _hook: HWINEVENTHOOK,
    _event: u32,
    hwnd: HWND,
    _object: i32,
    _child: i32,
    _thread: u32,
    _time: u32,
) {
    // "Hide all" from the tray is the user's choice: leave it.
    if crate::window_manager::is_hidden() {
        return;
    }
    let mut name = [0u16; 32];
    // SAFETY: `name` is a valid buffer; `hwnd` comes from the system.
    let len = unsafe { GetClassNameW(hwnd, &mut name) };
    let class = String::from_utf16_lossy(&name[..len.max(0) as usize]);
    // The desktop (behind the icons) came to the front: Win+D, "Show
    // desktop", or a click on the wallpaper.
    if class != "WorkerW" && class != "Progman" {
        return;
    }
    // A copy, so the lock is free again below: changing the owner and showing
    // a window can run other work of this thread, such as this function
    // again, and that would wait for the lock forever.
    let desk = {
        let mut desk = DESK.lock().unwrap();
        // SAFETY: only checks the handle; closed windows are dropped.
        desk.retain(|&raw| unsafe { IsWindow(Some(HWND(raw as _))) }.as_bool());
        desk.clone()
    };
    // SAFETY: handles of ours that were just checked, on their own thread;
    // they are only re-owned or shown.
    unsafe {
        let owner = if *USE_OWNER { desktop_window() } else { None };
        for &raw in desk.iter() {
            let hwnd = HWND(raw as _);
            // After Explorer restarts, the desktop window is a new one.
            if let Some(owner) = owner {
                if GetWindowLongPtrW(hwnd, GWLP_HWNDPARENT) != owner.0 as isize {
                    SetWindowLongPtrW(hwnd, GWLP_HWNDPARENT, owner.0 as isize);
                }
            }
            if IsIconic(hwnd).as_bool() || !IsWindowVisible(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            }
        }
    }
}

/// Asks WebView2 to use less memory (`low`) while the window is idle, and
/// the normal amount while it is being used. Older WebView2 runtimes
/// without this setting are left as they are.
pub fn set_low_memory(window: &WebviewWindow, low: bool) {
    let _ = window.with_webview(move |webview| {
        // SAFETY: COM calls on the live WebView2 of this window, on the
        // main thread (where `with_webview` runs).
        unsafe {
            let Ok(core) = webview.controller().CoreWebView2() else {
                return;
            };
            let Ok(core) = core.cast::<ICoreWebView2_19>() else {
                return;
            };
            let level =
                if low { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW } else { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL };
            let _ = core.SetMemoryUsageTargetLevel(level);
        }
    });
}

/// A system dialog with the app's own icon and one button; returns when it
/// is closed, so never call it on the main thread. (The dialog plugin only
/// has the system's icons.)
pub fn show_info(_app: &AppHandle, title: &str, message: &str) {
    let (title, message) = (HSTRING::from(title), HSTRING::from(message));
    // SAFETY: the texts live until the dialog is closed; the icon is the
    // one tauri-build puts into the program, named by its number.
    let answer = unsafe {
        MessageBoxIndirectW(&MSGBOXPARAMSW {
            cbSize: size_of::<MSGBOXPARAMSW>() as u32,
            hInstance: GetModuleHandleW(None).unwrap_or_default().into(),
            lpszText: PCWSTR(message.as_ptr()),
            lpszCaption: PCWSTR(title.as_ptr()),
            dwStyle: MB_OK | MB_USERICON | MB_SETFOREGROUND,
            lpszIcon: PCWSTR(WINDOWS_APP_ICON_RESOURCE_ID as usize as *const u16),
            ..Default::default()
        })
    };
    if answer.0 == 0 {
        log_error!("cannot show a dialog: {}", std::io::Error::last_os_error());
    }
}
