use iced::widget::{button, column, container, image, row, text, text_input};
use iced::{Alignment, Color, Element, Length};

use crate::app::{BoardmarkApp, Message};
use crate::theme;

pub fn view(app: &BoardmarkApp) -> Element<'_, Message> {
    let hero_img = image("assets/images/login_workspace_hero_1798332411619.jpg")
        .width(Length::Fill)
        .height(Length::Fixed(180.0))
        .content_fit(iced::ContentFit::Cover);

    let form = column![
        text("Chào mừng đến với Boardmark").size(24).color(Color::from_rgb8(15, 23, 42)),
        text("Không gian làm việc Kanban, Dấu trang & Lịch biểu hiệu năng cao.")
            .size(14)
            .color(Color::from_rgb8(100, 116, 139)),
        column![
            text("Tên hiển thị").size(13).color(Color::from_rgb8(51, 65, 85)),
            text_input("Nhập tên của bạn...", &app.auth_name_input)
                .on_input(Message::AuthNameChanged)
                .padding(10)
                .size(14),
        ]
        .spacing(6),
        column![
            text("Email").size(13).color(Color::from_rgb8(51, 65, 85)),
            text_input("local@boardmark.app", &app.auth_email_input)
                .on_input(Message::AuthEmailChanged)
                .padding(10)
                .size(14),
        ]
        .spacing(6),
        button(
            text("Vào không gian làm việc")
                .size(15)
                .width(Length::Fill)
                .align_x(Alignment::Center)
        )
        .style(theme::primary_button)
        .padding([12, 20])
        .width(Length::Fill)
        .on_press(Message::SignInLocal),
    ]
    .spacing(16)
    .padding(28);

    let card = container(column![hero_img, form])
        .width(Length::Fixed(440.0))
        .style(theme::modal_card);

    container(row![card].align_y(Alignment::Center))
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .style(|_t| container::Style {
            background: Some(iced::Background::Color(Color::from_rgb8(241, 245, 249))),
            ..Default::default()
        })
        .into()
}
