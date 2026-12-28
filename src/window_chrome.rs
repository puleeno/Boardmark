//! Native window-chrome helpers for the custom titlebar.
//! Real implementations on macOS, no-ops elsewhere.

#[cfg(target_os = "macos")]
mod imp {
    use objc2::rc::Retained;
    use objc2::{msg_send, MainThreadMarker};
    use objc2_app_kit::{NSApp, NSEvent, NSEventType, NSWindow};

    fn app() -> Retained<objc2_app_kit::NSApplication> {
        // SAFETY: only called from the iced event loop on the main thread.
        let mtm = unsafe { MainThreadMarker::new_unchecked() };
        NSApp(mtm)
    }

    fn main_window() -> Option<Retained<NSWindow>> {
        let app = app();
        app.mainWindow().or_else(|| app.keyWindow())
    }

    /// One-time styling for the borderless window: shadow + rounded corners.
    pub fn ensure_window_style() {
        use std::sync::atomic::{AtomicBool, Ordering};
        static DONE: AtomicBool = AtomicBool::new(false);
        if DONE.swap(true, Ordering::Relaxed) {
            return;
        }
        if let Some(win) = main_window() {
            win.setHasShadow(true);
            // `cornerRadius` is missing from the generated bindings; set it dynamically.
            unsafe {
                let _: () = msg_send![&*win, setCornerRadius: 14.0f64];
            }
        }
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

    /// 0 = close, 1 = minimize, 2 = zoom.
    pub fn window_control(action: u8) {
        let Some(win) = main_window() else {
            return;
        };
        match action {
            0 => win.performClose(None),
            1 => win.miniaturize(None),
            2 => win.zoom(None),
            _ => {}
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod imp {
    pub fn ensure_window_style() {}
    pub fn drag_window() {}
    pub fn window_control(_action: u8) {}
}

pub use imp::{drag_window, ensure_window_style, window_control};
