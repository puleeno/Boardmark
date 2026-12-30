#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod app;
mod attachments;
mod avatar;
mod crypto;
mod emoji;
mod float_layer;
mod i18n;
mod icons;
mod models;
mod platform;
mod search;
mod storage;
mod theme;
mod trello_import;
mod views;
mod window_chrome;

use app::BoardmarkApp;
use iced::{Point, Size};
use std::process::ExitCode;

#[cfg(target_os = "windows")]
fn window_icon() -> Option<iced::window::Icon> {
    let ico_bytes = include_bytes!("../assets/images/Appicon.ico");
    image::load_from_memory_with_format(ico_bytes, image::ImageFormat::Ico)
        .ok()
        .and_then(|img| {
            let rgba = img.to_rgba8();
            let (w, h) = rgba.dimensions();
            iced::window::Icon::from_rgba(rgba.into_raw(), w, h).ok()
        })
}

#[cfg(not(target_os = "windows"))]
fn window_icon() -> Option<iced::window::Icon> {
    None
}

fn main() -> ExitCode {
    platform::init();

    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            platform::report_error(&format!("{err:?}"));
            ExitCode::FAILURE
        }
    }
}

fn run() -> iced::Result {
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
            icon: window_icon(),
            ..Default::default()
        };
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