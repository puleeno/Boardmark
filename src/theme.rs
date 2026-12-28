use iced::widget::{button, container, text_editor, text_input};
use iced::{Background, Border, Color, Shadow, Vector};

// ---------- palette ----------

pub fn bg_base() -> Color {
    Color::from_rgb8(7, 11, 20) // #070B14
}

pub fn bg_raised() -> Color {
    Color::from_rgb8(12, 18, 32) // #0C1220
}

pub fn surface() -> Color {
    Color::from_rgba8(255, 255, 255, 0.05)
}

pub fn surface_strong() -> Color {
    Color::from_rgba8(255, 255, 255, 0.09)
}

pub fn border() -> Color {
    Color::from_rgba8(255, 255, 255, 0.09)
}

pub fn border_strong() -> Color {
    Color::from_rgba8(255, 255, 255, 0.16)
}

pub fn accent() -> Color {
    Color::from_rgb8(139, 124, 255) // #8B7CFF
}

pub fn accent_soft() -> Color {
    Color::from_rgba8(139, 124, 255, 0.16)
}

pub fn accent_text() -> Color {
    Color::from_rgb8(196, 184, 255)
}

pub fn cyan() -> Color {
    Color::from_rgb8(56, 205, 255)
}

pub fn text_primary() -> Color {
    Color::from_rgb8(240, 244, 255)
}

pub fn text_secondary() -> Color {
    Color::from_rgb8(154, 168, 199)
}

pub fn text_muted() -> Color {
    Color::from_rgb8(98, 112, 145)
}

pub fn danger() -> Color {
    Color::from_rgb8(251, 113, 133)
}

pub fn success() -> Color {
    Color::from_rgb8(74, 222, 128)
}

pub fn warning() -> Color {
    Color::from_rgb8(251, 191, 36)
}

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
    accent()
}

fn soft_shadow(alpha: f32, y: f32, blur: f32) -> Shadow {
    Shadow {
        color: Color::from_rgba8(0, 0, 0, alpha),
        offset: Vector::new(0.0, y),
        blur_radius: blur,
    }
}

fn radius(r: f32) -> iced::Border {
    Border {
        color: border(),
        width: 1.0,
        radius: r.into(),
    }
}

// ---------- surfaces ----------

pub fn app_background(_theme: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(bg_base())),
        ..Default::default()
    }
}

pub fn glass_card(_theme: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(surface())),
        border: radius(16.0),
        shadow: soft_shadow(0.28, 8.0, 24.0),
        text_color: Some(text_primary()),
    }
}

pub fn surface_card(_theme: &iced::Theme) -> container::Style {
    glass_card(_theme)
}

pub fn column_surface(_theme: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgba8(10, 15, 28, 0.62))),
        border: Border {
            color: border(),
            width: 1.0,
            radius: 18.0.into(),
        },
        shadow: soft_shadow(0.35, 10.0, 30.0),
        text_color: Some(text_primary()),
    }
}

pub fn sidebar_surface(_theme: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgba8(10, 15, 28, 0.85))),
        border: Border {
            color: Color::from_rgba8(255, 255, 255, 0.06),
            width: 1.0,
            radius: 0.0.into(),
        },
        text_color: Some(text_primary()),
        ..Default::default()
    }
}

pub fn header_bar(_theme: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgba8(7, 11, 20, 0.88))),
        border: Border {
            color: Color::from_rgba8(255, 255, 255, 0.07),
            width: 1.0,
            radius: 0.0.into(),
        },
        shadow: soft_shadow(0.3, 4.0, 14.0),
        text_color: Some(text_primary()),
    }
}

pub fn status_bar(_theme: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgba8(7, 11, 20, 0.96))),
        border: Border {
            color: Color::from_rgba8(255, 255, 255, 0.07),
            width: 1.0,
            radius: 0.0.into(),
        },
        text_color: Some(text_primary()),
        ..Default::default()
    }
}

pub fn modal_backdrop(_theme: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgba8(3, 5, 10, 0.72))),
        ..Default::default()
    }
}

pub fn modal_card(_theme: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(bg_raised())),
        border: Border {
            color: border_strong(),
            width: 1.0,
            radius: 20.0.into(),
        },
        shadow: soft_shadow(0.55, 24.0, 60.0),
        text_color: Some(text_primary()),
    }
}

pub fn empty_state(_theme: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(surface())),
        border: Border {
            color: border(),
            width: 1.0,
            radius: 16.0.into(),
        },
        ..Default::default()
    }
}

// ---------- badges / chips ----------

pub fn pill_badge(bg: Color, text: Color) -> impl Fn(&iced::Theme) -> container::Style {
    move |_theme| container::Style {
        background: Some(Background::Color(bg)),
        border: Border {
            radius: 999.0.into(),
            ..Default::default()
        },
        text_color: Some(text),
        ..Default::default()
    }
}

// ---------- buttons ----------

pub fn primary_button(_theme: &iced::Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => Color::from_rgb8(154, 140, 255),
        button::Status::Pressed => Color::from_rgb8(109, 92, 246),
        _ => accent(),
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: Color::WHITE,
        border: Border {
            radius: 11.0.into(),
            ..Default::default()
        },
        shadow: Shadow {
            color: Color::from_rgba8(139, 124, 255, 0.35),
            offset: Vector::new(0.0, 4.0),
            blur_radius: 14.0,
        },
    }
}

pub fn ghost_button(_theme: &iced::Theme, status: button::Status) -> button::Style {
    let (bg, text) = match status {
        button::Status::Hovered => (
            Some(Background::Color(Color::from_rgba8(255, 255, 255, 0.08))),
            text_primary(),
        ),
        button::Status::Pressed => (
            Some(Background::Color(Color::from_rgba8(255, 255, 255, 0.13))),
            text_primary(),
        ),
        _ => (None, text_secondary()),
    };
    button::Style {
        background: bg,
        text_color: text,
        border: Border {
            radius: 10.0.into(),
            ..Default::default()
        },
        shadow: Shadow::default(),
    }
}

pub fn danger_button(_theme: &iced::Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => Color::from_rgb8(251, 113, 133),
        button::Status::Pressed => Color::from_rgb8(225, 29, 72),
        _ => Color::from_rgb8(244, 63, 94),
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: Color::WHITE,
        border: Border {
            radius: 10.0.into(),
            ..Default::default()
        },
        shadow: Shadow::default(),
    }
}

/// Top navigation pill (header).
pub fn nav_button(active: bool) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let (bg, border_color, text) = if active {
            (
                Some(Background::Color(accent_soft())),
                accent(),
                accent_text(),
            )
        } else {
            match status {
                button::Status::Hovered => (
                    Some(Background::Color(Color::from_rgba8(255, 255, 255, 0.08))),
                    Color::from_rgba8(255, 255, 255, 0.0),
                    text_primary(),
                ),
                button::Status::Pressed => (
                    Some(Background::Color(Color::from_rgba8(255, 255, 255, 0.13))),
                    Color::from_rgba8(255, 255, 255, 0.0),
                    text_primary(),
                ),
                _ => (
                    Some(Background::Color(Color::from_rgba8(255, 255, 255, 0.03))),
                    Color::from_rgba8(255, 255, 255, 0.0),
                    text_secondary(),
                ),
            }
        };
        button::Style {
            background: bg,
            text_color: text,
            border: Border {
                color: border_color,
                width: if active { 1.0 } else { 0.0 },
                radius: 10.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

/// Selectable chip used for option pickers inside modals (priority, labels, colors...).
pub fn chip(active: bool) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let (bg, border_color, text) = if active {
            (
                Some(Background::Color(accent_soft())),
                accent(),
                accent_text(),
            )
        } else {
            match status {
                button::Status::Hovered => (
                    Some(Background::Color(surface_strong())),
                    border_strong(),
                    text_primary(),
                ),
                _ => (
                    Some(Background::Color(surface())),
                    border(),
                    text_secondary(),
                ),
            }
        };
        button::Style {
            background: bg,
            text_color: text,
            border: Border {
                color: border_color,
                width: 1.0,
                radius: 9.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

/// Chip when selected, ghost button when not — for toggle pickers.
pub fn chip_or_ghost(active: bool) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    move |t, s| {
        if active {
            chip(true)(t, s)
        } else {
            ghost_button(t, s)
        }
    }
}

/// Accent-outlined button ("add column" style).
pub fn outline_accent(_theme: &iced::Theme, status: button::Status) -> button::Style {
    let (bg, border_color, text) = match status {
        button::Status::Hovered => (
            Some(Background::Color(accent_soft())),
            accent(),
            accent_text(),
        ),
        button::Status::Pressed => (
            Some(Background::Color(Color::from_rgba8(139, 124, 255, 0.26))),
            accent(),
            accent_text(),
        ),
        _ => (
            Some(Background::Color(Color::from_rgba8(139, 124, 255, 0.07))),
            Color::from_rgba8(139, 124, 255, 0.4),
            accent_text(),
        ),
    };
    button::Style {
        background: bg,
        text_color: text,
        border: Border {
            color: border_color,
            width: 1.0,
            radius: 13.0.into(),
        },
        shadow: Shadow::default(),
    }
}

/// Small solid color button (calendar due pills, color pickers).
pub fn solid_chip(bg: Color) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let color = match status {
            button::Status::Hovered => Color {
                r: (bg.r + 0.08).min(1.0),
                g: (bg.g + 0.08).min(1.0),
                b: (bg.b + 0.08).min(1.0),
                a: bg.a,
            },
            button::Status::Pressed => Color {
                r: (bg.r * 0.85).max(0.0),
                g: (bg.g * 0.85).max(0.0),
                b: (bg.b * 0.85).max(0.0),
                a: bg.a,
            },
            _ => bg,
        };
        button::Style {
            background: Some(Background::Color(color)),
            text_color: Color::WHITE,
            border: Border {
                radius: 8.0.into(),
                ..Default::default()
            },
            shadow: Shadow::default(),
        }
    }
}

// ---------- inputs ----------

pub fn input(_theme: &iced::Theme, status: text_input::Status) -> text_input::Style {
    let border_color = match status {
        text_input::Status::Focused => accent(),
        text_input::Status::Hovered => border_strong(),
        _ => border(),
    };
    text_input::Style {
        background: Background::Color(Color::from_rgba8(255, 255, 255, 0.05)),
        border: Border {
            color: border_color,
            width: 1.0,
            radius: 10.0.into(),
        },
        icon: text_muted(),
        placeholder: text_muted(),
        value: text_primary(),
        selection: Color::from_rgba8(139, 124, 255, 0.35),
    }
}

pub fn editor(_theme: &iced::Theme, status: text_editor::Status) -> text_editor::Style {
    let border_color = match status {
        text_editor::Status::Focused => accent(),
        text_editor::Status::Hovered => border_strong(),
        _ => border(),
    };
    text_editor::Style {
        background: Background::Color(Color::from_rgba8(255, 255, 255, 0.04)),
        border: Border {
            color: border_color,
            width: 1.0,
            radius: 12.0.into(),
        },
        icon: text_muted(),
        placeholder: text_muted(),
        value: text_primary(),
        selection: Color::from_rgba8(139, 124, 255, 0.35),
    }
}

pub fn scrollable(
    _theme: &iced::Theme,
    _status: iced::widget::scrollable::Status,
) -> iced::widget::scrollable::Style {
    let rail = || iced::widget::scrollable::Rail {
        background: Some(Background::Color(Color::from_rgba8(255, 255, 255, 0.04))),
        border: Border {
            radius: 4.0.into(),
            ..Default::default()
        },
        scroller: iced::widget::scrollable::Scroller {
            color: Color::from_rgba8(255, 255, 255, 0.22),
            border: Border {
                radius: 4.0.into(),
                ..Default::default()
            },
        },
    };
    iced::widget::scrollable::Style {
        container: container::Style {
            text_color: None,
            background: None,
            border: Border::default(),
            shadow: Shadow::default(),
        },
        vertical_rail: rail(),
        horizontal_rail: rail(),
        gap: None,
    }
}
