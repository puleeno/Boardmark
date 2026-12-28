mod app;
mod avatar;
mod float_layer;
mod i18n;
mod icons;
mod models;
mod search;
mod storage;
mod theme;
mod trello_import;
mod views;
mod window_chrome;

use app::BoardmarkApp;
use iced::{Point, Size};

pub fn main() -> iced::Result {
    let ws = storage::load_window_state();
    let position = match (ws.x, ws.y) {
        (Some(x), Some(y)) => iced::window::Position::Specific(Point::new(x, y)),
        _ => iced::window::Position::Centered,
    };

    iced::application(
        BoardmarkApp::title,
        BoardmarkApp::update,
        BoardmarkApp::view,
    )
    .theme(|app: &BoardmarkApp| {
        if app.data.dark_mode {
            iced::Theme::Dark
        } else {
            iced::Theme::Light
        }
    })
    .subscription(BoardmarkApp::subscription)
    .window({
        let mut settings = iced::window::Settings {
            size: Size::new(ws.width.max(800.0), ws.height.max(600.0)),
            min_size: Some(Size::new(800.0, 600.0)),
            position,
            ..Default::default()
        };
        // macOS: transparent titlebar + content under it = custom chrome with
        // native rounded corners, shadow and traffic-light buttons.
        #[cfg(target_os = "macos")]
        {
            settings.platform_specific = iced::window::settings::PlatformSpecific {
                title_hidden: true,
                titlebar_transparent: true,
                fullsize_content_view: true,
            };
        }
        // Windows: custom titlebar with no decorations and custom controls
        #[cfg(target_os = "windows")]
        {
            settings.decorations = false;
            settings.platform_specific = iced::window::settings::PlatformSpecific {
                undecorated_shadow: true,
                ..Default::default()
            };
        }
        // Other platforms: default decorations
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        {
            // Keep default decorations
        }
        settings
    })
    .run_with(BoardmarkApp::new)
}
