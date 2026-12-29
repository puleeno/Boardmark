mod app;
mod emoji;
mod attachments;
mod avatar;
mod crypto;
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

    let emoji_bytes: Vec<std::borrow::Cow<'static, [u8]>> = {
        #[cfg(target_os = "macos")]
        {
            std::fs::read("/System/Library/Fonts/Apple Color Emoji.ttc")
                .map(|b| vec![std::borrow::Cow::Owned(b)])
                .unwrap_or_default()
        }
        #[cfg(not(target_os = "macos"))]
        {
            Vec::new()
        }
    };

    iced::application(
        BoardmarkApp::title,
        BoardmarkApp::update,
        BoardmarkApp::view,
    )
    .settings(iced::Settings {
        fonts: emoji_bytes,
        ..Default::default()
    })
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
        settings
    })
    .run_with(BoardmarkApp::new)
}
