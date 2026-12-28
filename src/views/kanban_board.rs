use iced::widget::{
    button, column, container, image, row, scrollable, stack, text, text_input,
};
use iced::{Alignment, Color, Element, Length};

use crate::app::{ActiveModal, BoardmarkApp, Message};
use crate::models::kanban::{
    find_label, format_short_date_vi, get_due_state, get_initials, BackgroundType, BoardCard,
    CardPriority, DueState, ViewMode,
};
use crate::theme;

pub fn view(app: &BoardmarkApp) -> Element<'_, Message> {
    let board = app
        .data
        .boards
        .iter()
        .find(|b| b.id == app.active_board_id);

    let board_title = board.map(|b| b.title.as_str()).unwrap_or("Bảng Kanban");

    // Toolbar
    let toolbar = row![
        text(board_title).size(18).color(Color::WHITE),
        iced::widget::horizontal_space(),
        text_input("Tìm thẻ...", &app.filters.query)
            .on_input(Message::FilterQueryChanged)
            .padding([6, 10])
            .width(Length::Fixed(180.0))
            .size(13),
        button(
            row![crate::icons::kanban(14.0, Color::WHITE), text("Bảng").size(13)]
                .spacing(6)
                .align_y(Alignment::Center),
        )
        .style(theme::dark_header_button(app.view_mode == ViewMode::Board))
        .padding([6, 12])
        .on_press(Message::SwitchViewMode(ViewMode::Board)),
        button(
            row![crate::icons::calendar(14.0, Color::WHITE), text("Lịch").size(13)]
                .spacing(6)
                .align_y(Alignment::Center),
        )
        .style(theme::dark_header_button(app.view_mode == ViewMode::Calendar))
        .padding([6, 12])
        .on_press(Message::SwitchViewMode(ViewMode::Calendar)),
        button(
            row![crate::icons::settings(14.0, Color::WHITE), text("Cài đặt bảng").size(13)]
                .spacing(6)
                .align_y(Alignment::Center),
        )
        .style(theme::dark_header_button(false))
        .padding([6, 12])
        .on_press(Message::OpenModal(ActiveModal::BoardSettings(
            board.map(|b| b.id.clone()),
        ))),
    ]
    .spacing(10)
    .align_y(Alignment::Center)
    .padding([10, 20]);

    let toolbar_container = container(toolbar)
        .width(Length::Fill)
        .style(|_t| container::Style {
            background: Some(iced::Background::Color(Color::from_rgba8(15, 23, 42, 0.45))),
            ..Default::default()
        });

    // Columns
    let mut lists: Vec<_> = app
        .data
        .lists
        .iter()
        .filter(|l| l.board_id == app.active_board_id && !l.archived)
        .collect();
    lists.sort_by_key(|l| l.position);

    let filtered_cards = app.filtered_cards();

    let mut cols_row = row![].spacing(16).padding([16, 20]).align_y(Alignment::Start);

    for list in &lists {
        let mut cards: Vec<&BoardCard> = filtered_cards
            .iter()
            .copied()
            .filter(|c| c.list_id == list.id)
            .collect();
        cards.sort_by_key(|c| c.position);

        let count_label = if list.wip_limit > 0 {
            format!("{}/{}", cards.len(), list.wip_limit)
        } else {
            format!("{}", cards.len())
        };

        let list_header = row![
            text(&list.title).size(15).color(Color::from_rgb8(15, 23, 42)),
            iced::widget::horizontal_space(),
            container(text(count_label).size(12))
                .padding([2, 8])
                .style(theme::pill_badge(
                    Color::from_rgb8(226, 232, 240),
                    Color::from_rgb8(71, 85, 105),
                )),
            button(text("×").size(14))
                .style(theme::ghost_button)
                .padding([2, 6])
                .on_press(Message::DeleteList(list.id.clone())),
        ]
        .spacing(6)
        .align_y(Alignment::Center);

        let mut cards_col = column![].spacing(10);
        for card in cards {
            cards_col = cards_col.push(view_card_item(app, card));
        }

        let add_card_area: Element<'_, Message> =
            if app.adding_card_list_id.as_deref() == Some(list.id.as_str()) {
                column![
                    text_input("Nhập tiêu đề thẻ...", &app.new_card_title)
                        .on_input(Message::NewCardTitleChanged)
                        .on_submit(Message::SubmitAddCard(list.id.clone()))
                        .padding(8)
                        .size(13),
                    row![
                        button(text("Thêm thẻ").size(13))
                            .style(theme::primary_button)
                            .padding([6, 12])
                            .on_press(Message::SubmitAddCard(list.id.clone())),
                        button(text("Hủy").size(13))
                            .style(theme::ghost_button)
                            .padding([6, 10])
                            .on_press(Message::CancelAddCard),
                    ]
                    .spacing(8),
                ]
                .spacing(8)
                .into()
            } else {
                button(text("+ Thêm thẻ").size(13))
                    .style(theme::ghost_button)
                    .width(Length::Fill)
                    .padding([8, 10])
                    .on_press(Message::StartAddCard(list.id.clone()))
                    .into()
            };

        let col_box = container(
            column![
                list_header,
                scrollable(cards_col).height(Length::Shrink),
                add_card_area,
            ]
            .spacing(14)
            .padding(16),
        )
        .width(Length::Fixed(316.0))
        .style(theme::column_surface);

        cols_row = cols_row.push(col_box);
    }

    // Add List column
    let add_list_box: Element<'_, Message> = if app.adding_list {
        container(
            column![
                text_input("Tên danh sách...", &app.new_list_title)
                    .on_input(Message::NewListTitleChanged)
                    .on_submit(Message::SubmitAddList)
                    .padding(8)
                    .size(13),
                row![
                    button(text("Thêm danh sách").size(13))
                        .style(theme::primary_button)
                        .padding([6, 12])
                        .on_press(Message::SubmitAddList),
                    button(text("Hủy").size(13))
                        .style(theme::ghost_button)
                        .padding([6, 10])
                        .on_press(Message::CancelAddList),
                ]
                .spacing(8),
            ]
            .spacing(8)
            .padding(12),
        )
        .width(Length::Fixed(280.0))
        .style(theme::column_surface)
        .into()
    } else {
        button(text("+ Thêm danh sách").size(14).color(Color::WHITE))
            .style(theme::dark_header_button(false))
            .width(Length::Fixed(260.0))
            .padding([12, 16])
            .on_press(Message::StartAddList)
            .into()
    };

    cols_row = cols_row.push(add_list_box);

    let board_scroll = scrollable(cols_row)
        .direction(scrollable::Direction::Horizontal(
            scrollable::Scrollbar::default(),
        ))
        .width(Length::Fill)
        .height(Length::Fill);

    let foreground = column![toolbar_container, board_scroll]
        .width(Length::Fill)
        .height(Length::Fill);

    if let Some(b) = board {
        match b.background_type {
            BackgroundType::Image => {
                let bg_img = image(b.background_value.as_str())
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .content_fit(iced::ContentFit::Cover);
                stack![bg_img, foreground].into()
            }
            BackgroundType::Color | BackgroundType::Gradient => {
                let bg_color = theme::hex_to_color(&b.background_value);
                container(foreground)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .style(move |_t| container::Style {
                        background: Some(iced::Background::Color(bg_color)),
                        ..Default::default()
                    })
                    .into()
            }
        }
    } else {
        foreground.into()
    }
}

fn view_card_item<'a>(app: &'a BoardmarkApp, card: &'a BoardCard) -> Element<'a, Message> {
    let mut inner = column![].spacing(6);

    if !card.cover_color.is_empty() {
        let c = theme::hex_to_color(&card.cover_color);
        inner = inner.push(
            container(text(" ").size(4))
                .width(Length::Fill)
                .height(Length::Fixed(6.0))
                .style(theme::pill_badge(c, Color::WHITE)),
        );
    }

    if !card.label_ids.is_empty() {
        let mut labels_row = row![].spacing(4);
        for lid in &card.label_ids {
            if let Some(def) = find_label(lid) {
                let lc = theme::hex_to_color(def.color);
                labels_row = labels_row.push(
                    container(text(def.name).size(10))
                        .padding([2, 6])
                        .style(theme::pill_badge(lc, Color::WHITE)),
                );
            }
        }
        inner = inner.push(labels_row.wrap());
    }

    let title_color = if card.is_completed {
        Color::from_rgb8(148, 163, 184)
    } else {
        Color::from_rgb8(15, 23, 42)
    };
    inner = inner.push(text(&card.title).size(14).color(title_color));

    // Meta row: priority, due date, checklist, comments, initials
    let mut meta_row = row![].spacing(6).align_y(Alignment::Center);

    if card.priority != CardPriority::Medium {
        let pc = theme::hex_to_color(card.priority.color_hex());
        meta_row = meta_row.push(
            container(text(card.priority.label()).size(10))
                .padding([2, 6])
                .style(theme::pill_badge(pc, Color::WHITE)),
        );
    }

    if !card.due_date.is_empty() {
        let state = get_due_state(&card.due_date, card.is_completed);
        let (bg, fg) = match state {
            DueState::Completed => (Color::from_rgb8(220, 252, 231), Color::from_rgb8(21, 128, 61)),
            DueState::Overdue => (Color::from_rgb8(254, 226, 226), Color::from_rgb8(185, 28, 28)),
            DueState::Today => (Color::from_rgb8(254, 243, 199), Color::from_rgb8(180, 83, 9)),
            _ => (Color::from_rgb8(241, 245, 249), Color::from_rgb8(71, 85, 105)),
        };
        meta_row = meta_row.push(
            container(text(format_short_date_vi(&card.due_date)).size(11))
                .padding([2, 6])
                .style(theme::pill_badge(bg, fg)),
        );
    }

    if card.checklist_total > 0 {
        meta_row = meta_row.push(
            text(format!("☑ {}/{}", card.checklist_done, card.checklist_total))
                .size(11)
                .color(Color::from_rgb8(100, 116, 139)),
        );
    }

    if card.comment_count > 0 {
        meta_row = meta_row.push(
            text(format!("💬 {}", card.comment_count))
                .size(11)
                .color(Color::from_rgb8(100, 116, 139)),
        );
    }

    if !card.assignee_name.is_empty() {
        meta_row = meta_row.push(
            container(text(get_initials(&card.assignee_name)).size(10))
                .padding([2, 6])
                .style(theme::pill_badge(
                    Color::from_rgb8(226, 232, 240),
                    Color::from_rgb8(51, 65, 85),
                )),
        );
    }

    inner = inner.push(meta_row.wrap());

    // Quick move buttons to adjacent lists if needed
    let mut lists: Vec<_> = app
        .data
        .lists
        .iter()
        .filter(|l| l.board_id == app.active_board_id && !l.archived)
        .collect();
    lists.sort_by_key(|l| l.position);

    let card_btn = button(inner)
        .style(|_t, status| {
            let (border_color, shadow_alpha) = match status {
                button::Status::Hovered => (Color::from_rgb8(37, 99, 235), 0.14),
                _ => (Color::from_rgba8(226, 232, 240, 0.9), 0.06),
            };
            button::Style {
                background: Some(iced::Background::Color(Color::WHITE)),
                border: iced::Border {
                    color: border_color,
                    width: 1.0,
                    radius: 12.0.into(),
                },
                shadow: iced::Shadow {
                    color: Color::from_rgba8(15, 23, 42, shadow_alpha),
                    offset: iced::Vector::new(0.0, 3.0),
                    blur_radius: 10.0,
                },
                text_color: Color::from_rgb8(15, 23, 42),
            }
        })
        .width(Length::Fill)
        .padding(14)
        .on_press(Message::OpenCardDetail(card.id.clone()));

    card_btn.into()
}
