use std::ffi::c_void;

use objc2::runtime::{AnyClass, AnyObject, Bool, Sel};
use objc2::{ClassType, MainThreadMarker, msg_send, sel};
use objc2_app_kit::{NSPanel, NSScreen, NSWindowCollectionBehavior, NSWindowStyleMask};
use objc2_foundation::{NSPoint, NSRect, NSSize};
use serde::Serialize;

unsafe extern "C" {
    fn object_setClass(obj: *mut c_void, cls: *const AnyClass) -> *const AnyClass;
}

const WIDTH: f64 = 600.0;
const HEIGHT: f64 = 320.0;
// Above the main menu (24) and status items (25), so the island can sit over the menu bar.
const LEVEL: isize = 26;

#[derive(Clone, Copy, Serialize)]
pub struct Metrics {
    pub notch: bool,
    pub notch_w: f64,
    pub top_h: f64,
}

#[allow(unused_unsafe)]
pub fn setup(window: &tauri::WebviewWindow) -> Metrics {
    let mtm = MainThreadMarker::new().expect("setup must run on the main thread");
    let screens = NSScreen::screens(mtm);
    // The first screen is the one holding the menu bar.
    let screen = screens.firstObject().expect("no screen");

    let frame = screen.frame();
    let visible = screen.visibleFrame();
    let insets = unsafe { screen.safeAreaInsets() };
    let notch = insets.top > 0.0;
    let menu_h = (frame.origin.y + frame.size.height) - (visible.origin.y + visible.size.height);
    let notch_w = if notch {
        let left = unsafe { screen.auxiliaryTopLeftArea() };
        let right = unsafe { screen.auxiliaryTopRightArea() };
        frame.size.width - left.size.width - right.size.width
    } else {
        0.0
    };

    let ptr = window.ns_window().expect("no NSWindow");
    let ns = unsafe { into_panel(ptr) };
    unsafe {
        ns.setLevel(LEVEL);
        ns.setHasShadow(false);
        ns.setCollectionBehavior(
            NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::Stationary
                | NSWindowCollectionBehavior::FullScreenAuxiliary
                | NSWindowCollectionBehavior::IgnoresCycle,
        );
        let origin = NSPoint::new(
            frame.origin.x + (frame.size.width - WIDTH) / 2.0,
            frame.origin.y + frame.size.height - HEIGHT,
        );
        ns.setFrame_display(NSRect::new(origin, NSSize::new(WIDTH, HEIGHT)), true);
    }

    Metrics {
        notch,
        notch_w,
        top_h: if notch { insets.top } else { menu_h.max(24.0) },
    }
}

// Only a non-activating NSPanel is drawn over other apps' fullscreen Spaces; a plain
// NSWindow stays behind even with FullScreenAuxiliary. NSPanel adds no ivars to NSWindow,
// so swapping the class of tao's window in place is safe (the same trick tauri-nspanel uses).
#[allow(unused_unsafe)]
unsafe fn into_panel<'a>(ptr: *mut c_void) -> &'a NSPanel {
    unsafe {
        object_setClass(ptr, NSPanel::class());
        let panel = &*(ptr as *const NSPanel);
        panel.setStyleMask(panel.styleMask() | NSWindowStyleMask::NonactivatingPanel);
        panel.setFloatingPanel(true);
        panel.setBecomesKeyOnlyIfNeeded(true);
        panel.setHidesOnDeactivate(false);

        // Setting NonactivatingPanel after creation leaves the WindowServer tag stale,
        // so clicks would still activate the app; this private setter refreshes it.
        let obj = &*(ptr as *const AnyObject);
        let prevents: Sel = sel!(_setPreventsActivation:);
        let responds: Bool = msg_send![obj, respondsToSelector: prevents];
        if responds.as_bool() {
            let _: () = msg_send![obj, _setPreventsActivation: Bool::YES];
        }
        panel
    }
}
