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
        let settings = iced::window::Settings {
            size: Size::new(ws.width.max(800.0), ws.height.max(600.0)),
            min_size: Some(Size::new(800.0, 600.0)),
            position,
            ..Default::default()
        };
        // Windows: keep decorations for now, add custom controls in UI
        #[cfg(target_os = "windows")]
        {
            // Keep decorations to ensure window is visible
            // Custom controls will be rendered in the UI
        }
        // Other platforms: default decorations with native titlebar
        #[cfg(not(target_os = "windows"))]
        {
            // Keep default decorations
        }
        settings
    })
    .run_with(BoardmarkApp::new)
}
