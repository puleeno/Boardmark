//! Native window-chrome helpers for the custom titlebar.
//! Real implementations on macOS and Windows, no-ops elsewhere.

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

    /// Close the window (not used on macOS, uses native red button).
    #[allow(dead_code)]
    pub fn close_window() {
        // macOS uses native window controls
    }

    /// Minimize the window (not used on macOS, uses native yellow button).
    #[allow(dead_code)]
    pub fn minimize_window() {
        // macOS uses native window controls
    }
}

#[cfg(target_os = "windows")]
mod imp {
    use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetWindowPlacement, SendMessageW, SC_CLOSE, SC_MAXIMIZE, SC_MINIMIZE,
        SC_RESTORE, WINDOWPLACEMENT, WM_NCLBUTTONDOWN, WM_SYSCOMMAND, HTCAPTION,
    };

    /// Begin a native window drag (call while handling a mouse press).
    pub fn drag_window() {
        unsafe {
            if let Some(hwnd) = get_hwnd() {
                SendMessageW(hwnd, WM_NCLBUTTONDOWN, WPARAM(HTCAPTION as usize), LPARAM(0));
            }
        }
    }

    /// Toggle maximize/restore window.
    pub fn zoom_window() {
        unsafe {
            if let Some(hwnd) = get_hwnd() {
                let placement = get_window_placement(hwnd);
                let is_maximized = placement.showCmd == 3; // SW_MAXIMIZE

                if is_maximized {
                    SendMessageW(hwnd, WM_SYSCOMMAND, WPARAM(SC_RESTORE as usize), LPARAM(0));
                } else {
                    SendMessageW(hwnd, WM_SYSCOMMAND, WPARAM(SC_MAXIMIZE as usize), LPARAM(0));
                }
            }
        }
    }

    /// Close the window.
    pub fn close_window() {
        unsafe {
            if let Some(hwnd) = get_hwnd() {
                SendMessageW(hwnd, WM_SYSCOMMAND, WPARAM(SC_CLOSE as usize), LPARAM(0));
            }
        }
    }

    /// Minimize the window.
    pub fn minimize_window() {
        unsafe {
            if let Some(hwnd) = get_hwnd() {
                SendMessageW(hwnd, WM_SYSCOMMAND, WPARAM(SC_MINIMIZE as usize), LPARAM(0));
            }
        }
    }

    /// Get the HWND of the foreground window.
    unsafe fn get_hwnd() -> Option<HWND> {
        let hwnd = GetForegroundWindow();
        if hwnd.is_invalid() {
            None
        } else {
            Some(hwnd)
        }
    }

    /// Get window placement to check if maximized.
    unsafe fn get_window_placement(hwnd: HWND) -> WINDOWPLACEMENT {
        let mut placement = WINDOWPLACEMENT {
            length: std::mem::size_of::<WINDOWPLACEMENT>() as u32,
            ..Default::default()
        };
        GetWindowPlacement(hwnd, &mut placement).ok();
        placement
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
mod imp {
    pub fn drag_window() {}
    pub fn zoom_window() {}
    #[allow(dead_code)]
    pub fn close_window() {}
    #[allow(dead_code)]
    pub fn minimize_window() {}
}

pub use imp::{drag_window, zoom_window};
#[cfg(target_os = "windows")]
pub use imp::{close_window, minimize_window};
