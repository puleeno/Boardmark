use iced::widget::{button, column, container, row, scrollable, text};
use iced::{Alignment, Color, Element, Length};

use crate::app::{ActiveModal, BoardmarkApp, Message};
use crate::theme;

pub fn view(app: &BoardmarkApp) -> Element<'_, Message> {
    let boards_header = row![
        text("Bảng Kanban").size(20).color(Color::from_rgb8(15, 23, 42)),
        iced::widget::horizontal_space(),
        button(text("Import Trello").size(13))
            .style(theme::ghost_button)
            .padding([8, 14])
            .on_press(Message::OpenModal(ActiveModal::TrelloImport)),
        button(text("+ Tạo bảng mới").size(13))
            .style(theme::primary_button)
            .padding([8, 14])
            .on_press(Message::OpenModal(ActiveModal::BoardSettings(None))),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    let mut board_cards = row![].spacing(16);
    for board in app.data.boards.iter().filter(|b| !b.archived) {
        let is_active = board.id == app.active_board_id;
        let star_label = if board.starred { "★" } else { "☆" };
        let card_content = column![
            row![
                text(&board.title).size(16).color(Color::from_rgb8(15, 23, 42)),
                iced::widget::horizontal_space(),
                button(text(star_label).size(15))
                    .style(theme::ghost_button)
                    .padding([2, 6])
                    .on_press(Message::ToggleBoardStar(board.id.clone())),
            ]
            .align_y(Alignment::Center),
            text(&board.description)
                .size(13)
                .color(Color::from_rgb8(100, 116, 139)),
            row![
                button(text(if is_active { "Đang mở" } else { "Mở bảng" }).size(13))
                    .style(theme::primary_button)
                    .padding([6, 12])
                    .on_press(Message::SelectBoard(board.id.clone())),
                button(text("Cài đặt").size(13))
                    .style(theme::ghost_button)
                    .padding([6, 12])
                    .on_press(Message::OpenModal(ActiveModal::BoardSettings(Some(board.id.clone())))),
            ]
            .spacing(8),
        ]
        .spacing(10)
        .padding(16);

        board_cards = board_cards.push(
            container(card_content)
                .width(Length::Fixed(300.0))
                .style(theme::surface_card),
        );
    }

    let projects_header = row![
        text("Dự án").size(20).color(Color::from_rgb8(15, 23, 42)),
        iced::widget::horizontal_space(),
        button(text("+ Tạo dự án").size(13))
            .style(theme::primary_button)
            .padding([8, 14])
            .on_press(Message::OpenModal(ActiveModal::ProjectForm(None))),
    ]
    .align_y(Alignment::Center);

    let mut project_cards = row![].spacing(16);
    for proj in app.data.projects.iter().filter(|p| !p.archived) {
        let color = theme::hex_to_color(&proj.color);
        let card_count = app
            .data
            .cards
            .iter()
            .filter(|c| c.project_id == proj.id && !c.archived)
            .count();

        let p_content = column![
            row![
                container(text(" ").size(10))
                    .width(Length::Fixed(12.0))
                    .height(Length::Fixed(12.0))
                    .style(theme::pill_badge(color, Color::WHITE)),
                text(&proj.name).size(16).color(Color::from_rgb8(15, 23, 42)),
                iced::widget::horizontal_space(),
                container(text(format!("{} thẻ", card_count)).size(12))
                    .padding([2, 8])
                    .style(theme::pill_badge(
                        Color::from_rgb8(241, 245, 249),
                        Color::from_rgb8(71, 85, 105),
                    )),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            text(&proj.description)
                .size(13)
                .color(Color::from_rgb8(100, 116, 139)),
            row![
                button(text("Chỉnh sửa").size(13))
                    .style(theme::ghost_button)
                    .padding([6, 12])
                    .on_press(Message::OpenModal(ActiveModal::ProjectForm(Some(proj.id.clone())))),
            ]
            .spacing(8),
        ]
        .spacing(10)
        .padding(16);

        project_cards = project_cards.push(
            container(p_content)
                .width(Length::Fixed(300.0))
                .style(theme::surface_card),
        );
    }

    let content = column![
        boards_header,
        board_cards.wrap(),
        projects_header,
        project_cards.wrap()
    ]
        .spacing(20)
        .padding(24);

    container(scrollable(content))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|_t| container::Style {
            background: Some(iced::Background::Color(Color::from_rgb8(248, 250, 252))),
            ..Default::default()
        })
        .into()
}
