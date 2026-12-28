use iced::widget::{button, container};
use iced::{Background, Border, Color, Shadow, Vector};

pub fn hex_to_color(hex: &str) -> Color {
    let clean = hex.trim().trim_start_matches('#');
    if clean.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&clean[0..2], 16),
            u8::from_str_radix(&clean[2..4], 16),
            u8::from_str_radix(&clean[4..6], 16),
        ) {
            return Color::from_rgb8(r, g, b);
        }
    }
    Color::from_rgb8(37, 99, 235) // vibrant indigo-blue
}

pub fn surface_card(_theme: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::WHITE)),
        border: Border {
            color: Color::from_rgba8(226, 232, 240, 0.9),
            width: 1.0,
            radius: 12.0.into(),
        },
        shadow: Shadow {
            color: Color::from_rgba8(15, 23, 42, 0.06),
            offset: Vector::new(0.0, 3.0),
            blur_radius: 10.0,
        },
        text_color: Some(Color::from_rgb8(15, 23, 42)),
    }
}

pub fn column_surface(_theme: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgba8(248, 250, 252, 0.86))),
        border: Border {
            color: Color::from_rgba8(255, 255, 255, 0.65),
            width: 1.2,
            radius: 16.0.into(),
        },
        shadow: Shadow {
            color: Color::from_rgba8(15, 23, 42, 0.14),
            offset: Vector::new(0.0, 8.0),
            blur_radius: 24.0,
        },
        text_color: Some(Color::from_rgb8(15, 23, 42)),
    }
}

pub fn header_bar(_theme: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgba8(15, 23, 42, 0.94))),
        border: Border {
            color: Color::from_rgba8(255, 255, 255, 0.08),
            width: 1.0,
            radius: 0.0.into(),
        },
        shadow: Shadow {
            color: Color::from_rgba8(0, 0, 0, 0.2),
            offset: Vector::new(0.0, 2.0),
            blur_radius: 8.0,
        },
        text_color: Some(Color::WHITE),
    }
}

pub fn sidebar_surface(_theme: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgb8(248, 250, 252))),
        border: Border {
            color: Color::from_rgb8(226, 232, 240),
            width: 1.0,
            radius: 0.0.into(),
        },
        text_color: Some(Color::from_rgb8(15, 23, 42)),
        ..Default::default()
    }
}

pub fn modal_backdrop(_theme: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgba8(15, 23, 42, 0.62))),
        ..Default::default()
    }
}

pub fn modal_card(_theme: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::WHITE)),
        border: Border {
            color: Color::from_rgba8(226, 232, 240, 0.9),
            width: 1.0,
            radius: 18.0.into(),
        },
        shadow: Shadow {
            color: Color::from_rgba8(15, 23, 42, 0.32),
            offset: Vector::new(0.0, 18.0),
            blur_radius: 40.0,
        },
        text_color: Some(Color::from_rgb8(15, 23, 42)),
    }
}

pub fn pill_badge(bg: Color, text: Color) -> impl Fn(&iced::Theme) -> container::Style {
    move |_theme| container::Style {
        background: Some(Background::Color(bg)),
        border: Border {
            radius: 8.0.into(),
            ..Default::default()
        },
        text_color: Some(text),
        ..Default::default()
    }
}

pub fn primary_button(_theme: &iced::Theme, status: button::Status) -> button::Style {
    let base_bg = Color::from_rgb8(37, 99, 235);
    let bg = match status {
        button::Status::Hovered => Color::from_rgb8(29, 78, 216),
        button::Status::Pressed => Color::from_rgb8(30, 64, 175),
        _ => base_bg,
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: Color::WHITE,
        border: Border {
            radius: 10.0.into(),
            ..Default::default()
        },
        shadow: Shadow {
            color: Color::from_rgba8(37, 99, 235, 0.25),
            offset: Vector::new(0.0, 2.0),
            blur_radius: 6.0,
        },
    }
}

pub fn ghost_button(_theme: &iced::Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => Some(Background::Color(Color::from_rgba8(148, 163, 184, 0.16))),
        button::Status::Pressed => Some(Background::Color(Color::from_rgba8(148, 163, 184, 0.26))),
        _ => None,
    };
    button::Style {
        background: bg,
        text_color: Color::from_rgb8(51, 65, 85),
        border: Border {
            radius: 10.0.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

pub fn dark_header_button(active: bool) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let bg = if active {
            Some(Background::Color(Color::from_rgba8(255, 255, 255, 0.22)))
        } else {
            match status {
                button::Status::Hovered => Some(Background::Color(Color::from_rgba8(255, 255, 255, 0.12))),
                button::Status::Pressed => Some(Background::Color(Color::from_rgba8(255, 255, 255, 0.24))),
                _ => Some(Background::Color(Color::from_rgba8(255, 255, 255, 0.04))),
            }
        };
        button::Style {
            background: bg,
            text_color: Color::WHITE,
            border: Border {
                radius: 10.0.into(),
                width: if active { 1.0 } else { 0.0 },
                color: Color::from_rgba8(255, 255, 255, 0.25),
            },
            ..Default::default()
        }
    }
}

pub fn danger_button(_theme: &iced::Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => Color::from_rgb8(185, 28, 28),
        button::Status::Pressed => Color::from_rgb8(153, 27, 27),
        _ => Color::from_rgb8(220, 38, 38),
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: Color::WHITE,
        border: Border {
            radius: 10.0.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}
