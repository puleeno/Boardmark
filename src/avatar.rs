use iced::widget::{container, text};
use iced::{Background, Border, Color, Element, Length, Shadow, Vector};

use crate::app::Message;
use crate::icons;
use crate::models::kanban::get_initials;
use crate::theme;

/// Round gradient avatar: initials when a name exists, person glyph otherwise.
pub fn avatar<'a>(name: &str, size: f32) -> Element<'a, Message> {
    let trimmed = name.trim();
    let inner: Element<'a, Message> = if trimmed.is_empty() {
        icons::user(size * 0.55, Color::WHITE).into()
    } else {
        text(get_initials(trimmed))
            .size(size * 0.38)
            .color(Color::WHITE)
            .into()
    };

    container(inner)
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .align_x(iced::alignment::Horizontal::Center)
        .align_y(iced::alignment::Vertical::Center)
        .style(move |_t| container::Style {
            background: Some(Background::Color(theme::accent())),
            border: Border {
                color: Color::from_rgba8(255, 255, 255, 0.22),
                width: 1.0,
                radius: (size / 2.0).into(),
            },
            shadow: Shadow {
                color: Color::from_rgba8(139, 124, 255, 0.4),
                offset: Vector::new(0.0, 2.0),
                blur_radius: 8.0,
            },
            text_color: None,
        })
        .into()
}
