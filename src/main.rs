mod app;
mod models;
mod storage;
mod theme;
mod views;

use app::BoardmarkApp;

pub fn main() -> iced::Result {
    iced::application(BoardmarkApp::title, BoardmarkApp::update, BoardmarkApp::view)
        .window_size((1280.0, 820.0))
        .run_with(BoardmarkApp::new)
}
