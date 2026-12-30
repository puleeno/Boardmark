use iced::widget::{button, column, container, image, row, stack, text, text_input};
use iced::{Alignment, Color, Element, Length};

use crate::app::{BoardmarkApp, Message};
use crate::i18n;
use crate::theme;

pub fn view(app: &BoardmarkApp) -> Element<'_, Message> {
    let lang = app.lang();
    // Left hero panel: nhúng bytes vào binary để app cài đặt không phụ thuộc cwd.
    static HERO_HANDLE: std::sync::OnceLock<iced::widget::image::Handle> =
        std::sync::OnceLock::new();
    let hero_handle = HERO_HANDLE.get_or_init(|| {
        iced::widget::image::Handle::from_bytes(
            &include_bytes!("../../assets/images/login_workspace_hero_1798332411619.jpg")[..],
        )
    });
    let hero_img = image(hero_handle.clone())
        .width(Length::Fill)
        .height(Length::Fill)
        .content_fit(iced::ContentFit::Cover);

    let dim = container(text(" ").size(1))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|_t| container::Style {
            background: Some(iced::Background::Color(Color::from_rgba8(5, 8, 16, 0.45))),
            ..Default::default()
        });

    let hero_content = column![
        row![
            container(crate::icons::logo(20.0, Color::WHITE))
                .width(Length::Fixed(44.0))
                .height(Length::Fixed(44.0))
                .align_x(Alignment::Center)
                .align_y(Alignment::Center)
                .style(|_t| container::Style {
                background: Some(iced::Background::Color(theme::accent())),
                border: iced::Border {
                    radius: 12.0.into(),
                    ..Default::default()
                },
                shadow: iced::Shadow {
                    color: Color::from_rgba8(139, 124, 255, 0.5),
                    offset: iced::Vector::new(0.0, 6.0),
                    blur_radius: 20.0,
                },
                text_color: None,
            }),
            column![
                text("Boardmark").size(22).color(Color::WHITE),
                text("Workspaces that flow").size(12).color(Color::from_rgba8(255, 255, 255, 0.6)),
            ]
            .spacing(2),
        ]
        .spacing(12)
        .align_y(Alignment::Center),
        iced::widget::vertical_space().height(Length::Fill),
        column![
            text(i18n::tr(lang, "Kanban, Bookmarks,"))
                .size(30)
                .color(Color::WHITE),
            text(i18n::tr(lang, "Notes & Calendar."))
                .size(30)
                .color(theme::accent_text()),
            text(i18n::tr(
                lang,
                "Kanban, bookmarks, notes & calendar — all in one beautiful, fast native workspace.",
            ))
            .size(14)
            .color(Color::from_rgba8(255, 255, 255, 0.65)),
        ]
        .spacing(10),
    ]
    .spacing(20)
    .padding(40);

    let hero_panel = container(stack![hero_img, dim, hero_content])
        .width(Length::Fixed(460.0))
        .height(Length::Fill)
        .style(|_t| container::Style {
            background: Some(iced::Background::Color(theme::bg_base())),
            ..Default::default()
        });

    // Right form panel
    let form = column![
        text(i18n::tr(lang, "Welcome back")).size(26).color(theme::text_primary()),
        text(i18n::tr(lang, "Sign in to continue to your workspace."))
            .size(13)
            .color(theme::text_secondary()),
        column![
            text(i18n::tr(lang, "Display name")).size(12).color(theme::text_muted()),
            text_input(&i18n::tr(lang, "Enter your name..."), &app.auth_name_input)
                .on_input(Message::AuthNameChanged)
                .padding(11)
                .size(14)
                .style(theme::input),
        ]
        .spacing(7)
        .width(Length::Fill),
        column![
            text("Email").size(12).color(theme::text_muted()),
            text_input("local@boardmark.app", &app.auth_email_input)
                .on_input(Message::AuthEmailChanged)
                .padding(11)
                .size(14)
                .style(theme::input),
        ]
        .spacing(7)
        .width(Length::Fill),
        button(
            row![
                text(i18n::tr(lang, "Enter workspace")).size(15).color(Color::WHITE),
                crate::icons::arrow_right(16.0, Color::WHITE),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .style(theme::primary_button)
        .padding([13, 20])
        .width(Length::Fill)
        .on_press(Message::SignInLocal),
        text(i18n::tr(lang, "Data is stored locally and synced via Turso."))
            .size(11)
            .color(theme::text_muted()),
    ]
    .spacing(16)
    .padding(36);

    let form_panel = container(
        row![form].align_y(Alignment::Center).width(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .align_x(Alignment::Center)
    .style(theme::app_background);

    row![hero_panel, form_panel]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}
