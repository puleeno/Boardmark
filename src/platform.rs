trait Platform {
    fn init(&self);
    fn report_error(&self, message: &str);
    fn sanitize_window_position(
        &self,
        x: &mut Option<f32>,
        y: &mut Option<f32>,
        width: f32,
        height: f32,
    );
}

#[cfg(target_os = "windows")]
mod imp {
    use super::Platform;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Mutex;
    use std::time::{SystemTime, UNIX_EPOCH};

    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetSystemMetrics, MessageBoxW, MB_ICONERROR, MB_OK, MB_SETFOREGROUND, MB_TOPMOST,
        SM_CYVIRTUALSCREEN, SM_CXVIRTUALSCREEN, SM_YVIRTUALSCREEN, SM_XVIRTUALSCREEN,
    };
    use windows::core::HSTRING;

    pub struct WindowsPlatform;

    static ERROR_SHOWN: AtomicBool = AtomicBool::new(false);
    static LOG_LOCK: Mutex<()> = Mutex::new(());

    fn log_path() -> std::path::PathBuf {
        let base = std::env::var_os("LOCALAPPDATA")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        let dir = base.join("Boardmark");
        let _ = std::fs::create_dir_all(&dir);
        dir.join("boardmark-error.log")
    }

    fn write_log(message: &str) {
        let Ok(lock) = LOG_LOCK.try_lock() else {
            return;
        };
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let entry = format!(
            "[{ts}] {message}\n{}\n",
            std::backtrace::Backtrace::force_capture()
        );
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(log_path())
        {
            use std::io::Write;
            let _ = file.write_all(entry.as_bytes());
        }
        drop(lock);
    }

    fn show_error(message: &str) {
        if ERROR_SHOWN.swap(true, Ordering::SeqCst) {
            return;
        }
        let log = log_path().display().to_string();
        let body = format!("Boardmark đã gặp lỗi.\n\n{message}\n\nChi tiết: {log}");
        let _ = unsafe {
            MessageBoxW(
                HWND::default(),
                &HSTRING::from(body),
                &HSTRING::from("Boardmark"),
                MB_ICONERROR | MB_OK | MB_TOPMOST | MB_SETFOREGROUND,
            )
        };
    }

    impl Platform for WindowsPlatform {
        fn init(&self) {
            std::panic::set_hook(Box::new(|info| {
                let message = if let Some(text) = info.payload().downcast_ref::<&str>() {
                    (*text).to_string()
                } else if let Some(text) = info.payload().downcast_ref::<String>() {
                    text.clone()
                } else {
                    "unknown panic".to_string()
                };
                let location = info
                    .location()
                    .map(|l| format!("{} at {}:{}", l.file(), l.line(), l.column()))
                    .unwrap_or_default();
                let text = format!("panic: {message}\n{location}");
                write_log(&text);
                show_error(&text);
            }));
        }

        fn report_error(&self, message: &str) {
            write_log(message);
            show_error(message);
        }

        fn sanitize_window_position(
            &self,
            x: &mut Option<f32>,
            y: &mut Option<f32>,
            width: f32,
            height: f32,
        ) {
            let (Some(x), Some(y)) = (x.as_mut(), y.as_mut()) else {
                return;
            };
            unsafe {
                let vx = GetSystemMetrics(SM_XVIRTUALSCREEN) as f32;
                let vy = GetSystemMetrics(SM_YVIRTUALSCREEN) as f32;
                let vw = GetSystemMetrics(SM_CXVIRTUALSCREEN) as f32;
                let vh = GetSystemMetrics(SM_CYVIRTUALSCREEN) as f32;
                if vw <= 0.0 || vh <= 0.0 {
                    return;
                }
                let right = *x + width;
                let bottom = *y + height;
                let intersects = right > vx && *x < vx + vw && bottom > vy && *y < vy + vh;
                if !intersects {
                    *x = vx + vw / 2.0 - width / 2.0;
                    *y = vy + vh / 2.0 - height / 2.0;
                }
            }
        }
    }
}

#[cfg(not(target_os = "windows"))]
mod imp {
    use super::Platform;

    pub struct DefaultPlatform;

    impl Platform for DefaultPlatform {
        fn init(&self) {}

        fn report_error(&self, message: &str) {
            eprintln!("Error: {message}");
        }

        fn sanitize_window_position(
            &self,
            _x: &mut Option<f32>,
            _y: &mut Option<f32>,
            _width: f32,
            _height: f32,
        ) {
        }
    }
}

#[cfg(target_os = "windows")]
static PLATFORM: imp::WindowsPlatform = imp::WindowsPlatform;

#[cfg(not(target_os = "windows"))]
static PLATFORM: imp::DefaultPlatform = imp::DefaultPlatform;

pub fn init() {
    PLATFORM.init();
}

pub fn report_error(message: &str) {
    PLATFORM.report_error(message);
}

pub fn sanitize_window_position(x: &mut Option<f32>, y: &mut Option<f32>, width: f32, height: f32) {
    PLATFORM.sanitize_window_position(x, y, width, height);
}