mod app;
mod avatar;
mod icons;
mod models;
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
    .window(iced::window::Settings {
        size: Size::new(ws.width.max(800.0), ws.height.max(600.0)),
        min_size: Some(Size::new(800.0, 600.0)),
        position,
        decorations: false,
        ..Default::default()
    })
    .run_with(BoardmarkApp::new)
}
