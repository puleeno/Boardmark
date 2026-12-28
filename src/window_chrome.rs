//! Native window-chrome helpers for the custom titlebar.
//! Real implementations on macOS, no-ops elsewhere.

#[cfg(target_os = "macos")]
mod imp {
    use objc2::rc::Retained;
    use objc2::MainThreadMarker;
    use objc2_app_kit::{
        NSApp, NSEvent, NSEventType, NSWindow, NSWindowStyleMask,
    };

    fn app() -> Retained<objc2_app_kit::NSApplication> {
        // SAFETY: only called from the iced event loop on the main thread.
        let mtm = unsafe { MainThreadMarker::new_unchecked() };
        NSApp(mtm)
    }

    fn main_window() -> Option<Retained<NSWindow>> {
        let app = app();
        app.mainWindow().or_else(|| app.keyWindow())
    }

    /// Begin a native window drag (call while handling a mouse press).
    pub fn drag_window() {
        let Some(win) = main_window() else {
            return;
        };
        let event = app().currentEvent().or_else(|| synthesize_mouse_down(&win));
        if let Some(ev) = event {
            win.performWindowDragWithEvent(&ev);
        }
    }

    /// Fallback drag event when `currentEvent` is unavailable (winit dispatch).
    fn synthesize_mouse_down(win: &NSWindow) -> Option<Retained<NSEvent>> {
        let location = win.convertPointFromScreen(NSEvent::mouseLocation());
        let flags = objc2_app_kit::NSEventModifierFlags::empty();
        let uptime = objc2_foundation::NSProcessInfo::processInfo().systemUptime();
        NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
            NSEventType::LeftMouseDown,
            location,
            flags,
            uptime,
            win.windowNumber(),
            None,
            0,
            1,
            1.0,
        )
    }

    /// Green-button behavior: zoom, or leave fullscreen when fullscreen.
    pub fn zoom_window() {
        let Some(win) = main_window() else {
            return;
        };
        if win.styleMask().contains(NSWindowStyleMask::FullScreen) {
            win.toggleFullScreen(None);
        } else {
            win.zoom(None);
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod imp {
    pub fn drag_window() {}
    pub fn zoom_window() {}
}

pub use imp::{drag_window, zoom_window};
