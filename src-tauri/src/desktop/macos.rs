use std::cell::Cell;
use std::mem::transmute;
use std::sync::Once;

use objc2::runtime::{AnyClass, AnyObject, Imp, Sel};
use objc2::{ffi, msg_send, sel, AnyThread, MainThreadMarker};
use objc2_app_kit::{NSTrackingArea, NSTrackingAreaOptions, NSView, NSWindow, NSWindowCollectionBehavior};
use objc2_core_foundation::{
    kCFUserNotificationPlainAlertLevel, CFString, CFUserNotification, CFURL,
};
use objc2_foundation::NSRect;
use tauri::{AppHandle, Manager, WebviewWindow};

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGWindowLevelForKey(key: i32) -> i32;
}

/// `kCGDesktopIconWindowLevelKey` in CGWindowLevel.h.
const DESKTOP_ICON_LEVEL_KEY: i32 = 18;

/// Puts the window one level above the Finder's desktop icons, on every
/// Space, and keeps it in place during Mission Control and "click wallpaper
/// to reveal desktop".
pub fn pin_to_desktop(window: &WebviewWindow) {
    let Ok(ptr) = window.ns_window() else {
        return;
    };
    let addr = ptr as usize;
    let apply = move || {
        // SAFETY: `addr` is the live NSWindow behind this Tauri window, and
        // this closure runs on the main thread.
        let ns_window = unsafe { &*(addr as *const NSWindow) };
        let level = unsafe { CGWindowLevelForKey(DESKTOP_ICON_LEVEL_KEY) } as isize + 1;
        ns_window.setLevel(level);
        ns_window.setCollectionBehavior(
            NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::Stationary
                | NSWindowCollectionBehavior::IgnoresCycle,
        );
    };

    if MainThreadMarker::new().is_some() {
        apply();
    } else {
        let _ = window.run_on_main_thread(apply);
    }
}

thread_local! {
    /// Set while one of our mouse handlers runs, so `inputContext` answers nil.
    static SKIP_INPUT_METHOD: Cell<bool> = const { Cell::new(false) };
    /// Time of the last mouse move passed on (see `track_mouse_in_background`).
    static LAST_MOVE: Cell<f64> = const { Cell::new(-1.0) };
}

/// Stops WebKit from handing every mouse event in an editable page to the
/// input method first.
///
/// WebKit asks the view's `inputContext` for each mouse event and, in an
/// editable page, sends the event to the input method
/// (`-[NSTextInputContext handleEvent:completionHandler:]`), holding the
/// page's events until it answers. With a 1000 Hz mouse and a third-party
/// input method that answers slowly, the queue grows to seconds of lag.
/// The input method only needs mouse events while text is being composed,
/// so outside of that our handlers make `inputContext` answer nil for the
/// duration of the call, and WebKit sends the event straight to the page.
pub fn route_mouse_past_input_method(window: &WebviewWindow) {
    let _ = window.with_webview(|webview| {
        static ONCE: Once = Once::new();
        let view = webview.inner() as *const AnyObject;
        if view.is_null() {
            return;
        }
        // SAFETY: `view` is the live WKWebView subclass wry made for this
        // window. The type encodings match WebKit's `-inputContext` (returns
        // an object) and the NSResponder mouse handlers (one NSEvent, void).
        ONCE.call_once(|| unsafe {
            // wry's subclass; its runtime name includes the wry version.
            let class = (*view).class() as *const AnyClass as *mut AnyClass;
            type Getter = unsafe extern "C-unwind" fn(&AnyObject, Sel) -> *mut AnyObject;
            type Handler = unsafe extern "C-unwind" fn(&AnyObject, Sel, *mut AnyObject);
            let input_context = transmute::<Getter, Imp>(input_context);
            ffi::class_addMethod(class, sel!(inputContext), input_context, c"@@:".as_ptr());
            let mouse = transmute::<Handler, Imp>(mouse_event);
            for name in [sel!(mouseMoved:), sel!(mouseDragged:), sel!(mouseDown:), sel!(mouseUp:)] {
                ffi::class_addMethod(class, name, mouse, c"v@:@".as_ptr());
            }
        });
    });
}

/// Hover while DeskPebble is in the background.
///
/// WebKit tracks the mouse in a window that is not the key window only
/// while the system shows classic scroll bars (a mouse is connected). With
/// overlay scroll bars (trackpad only) hover stops as soon as the window
/// is not key, and DeskPebble's windows almost never are. This adds a
/// tracking area that is always active. When both report the same move,
/// `mouse_event` passes it on once.
pub fn track_mouse_in_background(window: &WebviewWindow) {
    let _ = window.with_webview(|webview| {
        let view = webview.inner() as *const NSView;
        if view.is_null() {
            return;
        }
        // SAFETY: `view` is the live WKWebView of this window (an NSView),
        // and `with_webview` runs this on the main thread.
        unsafe {
            let view = &*view;
            let area = NSTrackingArea::initWithRect_options_owner_userInfo(
                NSTrackingArea::alloc(),
                NSRect::ZERO,
                NSTrackingAreaOptions::MouseEnteredAndExited
                    | NSTrackingAreaOptions::MouseMoved
                    | NSTrackingAreaOptions::ActiveAlways
                    | NSTrackingAreaOptions::InVisibleRect,
                Some(view),
                None,
            );
            view.addTrackingArea(&area);
        }
    });
}

/// The WKWebView implementation of `cmd`, which our added methods override.
unsafe fn web_view_imp(cmd: Sel) -> Option<Imp> {
    let method = AnyClass::get(c"WKWebView")?.instance_method(cmd)?;
    Some(method.implementation())
}

unsafe extern "C-unwind" fn input_context(this: &AnyObject, cmd: Sel) -> *mut AnyObject {
    if SKIP_INPUT_METHOD.get() {
        return std::ptr::null_mut();
    }
    match unsafe { web_view_imp(cmd) } {
        Some(imp) => {
            let imp: unsafe extern "C-unwind" fn(&AnyObject, Sel) -> *mut AnyObject =
                unsafe { transmute(imp) };
            unsafe { imp(this, cmd) }
        }
        None => std::ptr::null_mut(),
    }
}

unsafe extern "C-unwind" fn mouse_event(this: &AnyObject, cmd: Sel, event: *mut AnyObject) {
    let Some(imp) = (unsafe { web_view_imp(cmd) }) else {
        return;
    };
    let imp: unsafe extern "C-unwind" fn(&AnyObject, Sel, *mut AnyObject) = unsafe { transmute(imp) };
    // The same move from WebKit's tracking area and ours: pass it on once.
    if cmd == sel!(mouseMoved:) && !event.is_null() {
        let time: f64 = unsafe { msg_send![event, timestamp] };
        if LAST_MOVE.replace(time) == time {
            return;
        }
    }
    // While composing, clicks must still reach the input method (to commit).
    let composing: bool = unsafe { msg_send![this, hasMarkedText] };
    SKIP_INPUT_METHOD.set(!composing);
    unsafe { imp(this, cmd, event) };
    SKIP_INPUT_METHOD.set(false);
}

/// A system dialog with the app's own icon and one button; returns when it
/// is closed, so never call it on the main thread. (The dialog plugin only
/// has the system's icons, such as an exclamation mark.)
pub fn show_info(app: &AppHandle, title: &str, message: &str) {
    // The icon file of the app bundle; there is none under `tauri dev`.
    let icon = app.path().resource_dir().ok().map(|dir| dir.join("icon.icns"));
    let icon = icon.filter(|path| path.is_file()).and_then(CFURL::from_file_path);
    let text = CFString::from_str;
    let mut response = 0;
    // SAFETY: every argument is a live object of the right type, or null
    // where the function allows it.
    unsafe {
        CFUserNotification::display_alert(
            0.0, // no time limit
            kCFUserNotificationPlainAlertLevel,
            icon.as_deref(),
            None,
            None,
            Some(&text(title)),
            Some(&text(message)),
            Some(&text("確定")),
            None,
            None,
            &mut response,
        );
    }
}
