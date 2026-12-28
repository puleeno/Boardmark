use iced::widget::{button, container, text_editor, text_input};
use iced::{Background, Border, Color, Shadow, Vector};
use std::sync::atomic::{AtomicBool, Ordering};

// ---------- mode ----------

static IS_DARK: AtomicBool = AtomicBool::new(true);

pub fn set_dark(dark: bool) {
    IS_DARK.store(dark, Ordering::Relaxed);
}

pub fn is_dark() -> bool {
    IS_DARK.load(Ordering::Relaxed)
}

// ---------- palette ----------

pub fn bg_base() -> Color {
    if is_dark() {
        Color::from_rgb8(7, 11, 20) // #070B14
    } else {
        Color::from_rgb8(238, 241, 248) // #EEF1F8
    }
}

pub fn bg_raised() -> Color {
    if is_dark() {
        Color::from_rgb8(12, 18, 32) // #0C1220
    } else {
        Color::from_rgb8(255, 255, 255)
    }
}

pub fn surface() -> Color {
    if is_dark() {
        Color::from_rgba8(255, 255, 255, 0.05)
    } else {
        Color::from_rgba8(255, 255, 255, 0.82)
    }
}

pub fn surface_strong() -> Color {
    if is_dark() {
        Color::from_rgba8(255, 255, 255, 0.09)
    } else {
        Color::from_rgba8(15, 23, 42, 0.07)
    }
}

/// Neutral overlay for hover/pressed states — white in dark, ink in light.
pub fn overlay(alpha: f32) -> Color {
    if is_dark() {
        Color::from_rgba(1.0, 1.0, 1.0, alpha)
    } else {
        Color::from_rgba(0.12, 0.16, 0.28, alpha)
    }
}

/// Card/modal fill at arbitrary opacity.
pub fn fill(alpha: f32) -> Color {
    if is_dark() {
        Color::from_rgba(0.07, 0.10, 0.18, alpha)
    } else {
        Color::from_rgba(1.0, 1.0, 1.0, alpha)
    }
}

pub fn border() -> Color {
    if is_dark() {
        Color::from_rgba8(255, 255, 255, 0.09)
    } else {
        Color::from_rgba8(15, 23, 42, 0.10)
    }
}

pub fn border_strong() -> Color {
    if is_dark() {
        Color::from_rgba8(255, 255, 255, 0.16)
    } else {
        Color::from_rgba8(15, 23, 42, 0.20)
    }
}

pub fn accent() -> Color {
    Color::from_rgb8(139, 124, 255) // #8B7CFF
}

pub fn accent_soft() -> Color {
    if is_dark() {
        Color::from_rgba8(139, 124, 255, 0.16)
    } else {
        Color::from_rgba8(109, 92, 246, 0.12)
    }
}

pub fn accent_text() -> Color {
    if is_dark() {
        Color::from_rgb8(196, 184, 255)
    } else {
        Color::from_rgb8(109, 92, 246)
    }
}

pub fn text_primary() -> Color {
    if is_dark() {
        Color::from_rgb8(240, 244, 255)
    } else {
        Color::from_rgb8(22, 29, 51) // #161D33
    }
}

pub fn text_secondary() -> Color {
    if is_dark() {
        Color::from_rgb8(154, 168, 199)
    } else {
        Color::from_rgb8(78, 91, 122) // #4E5B7A
    }
}

pub fn text_muted() -> Color {
    if is_dark() {
        Color::from_rgb8(98, 112, 145)
    } else {
        Color::from_rgb8(132, 144, 172) // #8490AC
    }
}

pub fn danger() -> Color {
    if is_dark() {
        Color::from_rgb8(251, 113, 133)
    } else {
        Color::from_rgb8(225, 29, 72) // #E11D48
    }
}

pub fn success() -> Color {
    if is_dark() {
        Color::from_rgb8(74, 222, 128)
    } else {
        Color::from_rgb8(22, 163, 74) // #16A34A
    }
}

pub fn warning() -> Color {
    if is_dark() {
        Color::from_rgb8(251, 191, 36)
    } else {
        Color::from_rgb8(217, 119, 6) // #D97706
    }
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

fn field_bg() -> Color {
    if is_dark() {
        Color::from_rgba8(255, 255, 255, 0.05)
    } else {
        Color::from_rgba8(15, 23, 42, 0.05)
    }
}

// ---------- surfaces ----------

pub fn app_background(_theme: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(if is_dark() {
            bg_base()
        } else {
            Color::from_rgb8(238, 241, 248)
        })),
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

pub fn column_surface(_theme: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(if is_dark() {
            Color::from_rgba8(10, 15, 28, 0.62)
        } else {
            Color::from_rgba8(255, 255, 255, 0.78)
        })),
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
        background: Some(Background::Color(if is_dark() {
            Color::from_rgba8(10, 15, 28, 0.85)
        } else {
            Color::from_rgba8(255, 255, 255, 0.85)
        })),
        border: Border {
            color: border(),
            width: 1.0,
            radius: 0.0.into(),
        },
        text_color: Some(text_primary()),
        ..Default::default()
    }
}

pub fn header_bar(_theme: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(if is_dark() {
            Color::from_rgba8(7, 11, 20, 0.88)
        } else {
            Color::from_rgba8(255, 255, 255, 0.88)
        })),
        border: Border {
            color: border(),
            width: 1.0,
            radius: 0.0.into(),
        },
        shadow: soft_shadow(0.3, 4.0, 14.0),
        text_color: Some(text_primary()),
    }
}

pub fn status_bar(_theme: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(if is_dark() {
            Color::from_rgba8(7, 11, 20, 0.96)
        } else {
            Color::from_rgba8(255, 255, 255, 0.95)
        })),
        border: Border {
            color: border(),
            width: 1.0,
            radius: 0.0.into(),
        },
        text_color: Some(text_primary()),
        ..Default::default()
    }
}

pub fn modal_backdrop(_theme: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(if is_dark() {
            Color::from_rgba8(3, 5, 10, 0.72)
        } else {
            Color::from_rgba8(30, 41, 80, 0.35)
        })),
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
            Some(Background::Color(overlay(0.08))),
            text_primary(),
        ),
        button::Status::Pressed => (
            Some(Background::Color(overlay(0.14))),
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
                    Some(Background::Color(overlay(0.08))),
                    Color::TRANSPARENT,
                    text_primary(),
                ),
                button::Status::Pressed => (
                    Some(Background::Color(overlay(0.14))),
                    Color::TRANSPARENT,
                    text_primary(),
                ),
                _ => (
                    Some(Background::Color(overlay(0.04))),
                    Color::TRANSPARENT,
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
        background: Background::Color(field_bg()),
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
        background: Background::Color(field_bg()),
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
        background: Some(Background::Color(overlay(0.05))),
        border: Border {
            radius: 4.0.into(),
            ..Default::default()
        },
        scroller: iced::widget::scrollable::Scroller {
            color: overlay(0.28),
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
