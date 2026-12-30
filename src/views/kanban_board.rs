use iced::widget::{
    button, column, container, image, mouse_area, row, scrollable, stack, text, text_input,
};
use iced::{Alignment, Color, Element, Length};

use crate::app::{ActiveModal, BoardmarkApp, Message};
use crate::i18n;
use crate::models::kanban::{
    get_due_state, BackgroundType, BoardCard, BoardList, CardPriority, DueState, ViewMode,
};
use crate::theme;

pub fn view(app: &BoardmarkApp) -> Element<'_, Message> {
    let lang = app.lang();
    let board = app.data.boards.first();

    let board_title = board
        .map(|b| b.title.as_str())
        .unwrap_or("Kanban board");
    let total_cards = app
        .filtered_cards()
        .iter()
        .filter(|c| if app.show_archived { c.archived } else { !c.archived })
        .filter(|c| !c.is_completed)
        .count();

    // Toolbar
    let search = text_input(&i18n::tr(lang, "Search cards..."), &app.filters.query)
        .on_input(Message::FilterQueryChanged)
        .padding([7, 12])
        .width(Length::Fixed(200.0))
        .size(13)
        .style(theme::input);

    let view_toggle = row![
        button(
            row![crate::icons::kanban(13.0, theme::text_secondary()), text(i18n::tr(lang, "Board")).size(12)]
                .spacing(6)
                .align_y(Alignment::Center),
        )
        .style(theme::chip(app.view_mode == ViewMode::Board))
        .padding([6, 12])
        .on_press(Message::SwitchViewMode(ViewMode::Board)),
        button(
            row![
                crate::icons::calendar(13.0, theme::text_secondary()),
                text(i18n::tr(lang, "Calendar")).size(12),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .style(theme::chip(app.view_mode == ViewMode::Calendar))
        .padding([6, 12])
        .on_press(Message::SwitchViewMode(ViewMode::Calendar)),
    ]
    .spacing(8);

    let archived_count = app
        .data
        .cards
        .iter()
        .filter(|c| c.archived && c.board_id == app.active_board_id)
        .count()
        + app
            .data
            .lists
            .iter()
            .filter(|l| l.archived && l.board_id == app.active_board_id)
            .count();
    let archive_btn = button(
        row![
            crate::icons::archive(14.0, theme::text_secondary()),
            text(format!("{} ({})", i18n::tr(lang, "Archived"), archived_count))
                .size(12)
                .color(theme::text_secondary()),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .style(theme::ghost_button)
    .padding([7, 12])
    .on_press(Message::ToggleShowArchived);

    let labels_btn = button(
        row![
            crate::icons::tags(13.0, theme::text_secondary()),
            text(i18n::tr(lang, "Tags")).size(12).color(theme::text_secondary()),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .style(theme::ghost_button)
    .padding([7, 12])
    .on_press(Message::OpenLabelManager);

    let settings_btn = button(
        row![
            crate::icons::settings(14.0, theme::text_secondary()),
            text(i18n::tr(lang, "Customize")).size(12).color(theme::text_secondary()),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .style(theme::ghost_button)
    .padding([7, 12])
    .on_press(Message::OpenModal(ActiveModal::BoardSettings));

    let toolbar = row![
        column![
            text(board_title).size(17).color(theme::text_primary()),
            text(i18n::trf(lang, "{0} open cards", &[&total_cards.to_string()]))
                .size(11)
                .color(theme::text_muted()),
        ]
        .spacing(2),
        iced::widget::horizontal_space(),
        search,
        view_toggle,
        archive_btn,
        labels_btn,
        settings_btn,
    ]
    .spacing(12)
    .align_y(Alignment::Center)
    .padding([14, 24]);

    let toolbar_container = container(toolbar)
        .width(Length::Fill)
        .style(|_t| container::Style {
            background: Some(iced::Background::Color(theme::fill(0.72))),
            border: iced::Border {
                color: theme::border(),
                width: 1.0,
                radius: 0.0.into(),
            },
            ..Default::default()
        });

    // Columns
    let mut lists: Vec<_> = app
        .data
        .lists
        .iter()
        .filter(|l| l.board_id == app.active_board_id && if app.show_archived { l.archived } else { !l.archived })
        .collect();
    lists.sort_by_key(|l| l.position);

    let filtered_cards = app.filtered_cards();

    let mut cols_row = row![].spacing(16).padding([18, 24]).align_y(Alignment::Start);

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

        let list_dragging = app.drag_list_id.as_deref() == Some(list.id.as_str());
        let handle = mouse_area(
            container(crate::icons::grip(
                14.0,
                if list_dragging {
                    theme::accent()
                } else {
                    theme::text_muted()
                },
            ))
            .width(Length::Fixed(28.0))
            .height(Length::Fixed(28.0)),
        )
        .on_press(Message::ListPress(list.id.clone()));

        let list_header = row![
            handle,
            text(&list.title).size(14).color(theme::text_primary()),
            iced::widget::horizontal_space(),
            container(text(count_label).size(11).color(theme::text_secondary()))
                .padding([2, 9])
                .style(theme::pill_badge(
                    theme::surface_strong(),
                    theme::text_secondary(),
                )),
            button(crate::icons::pencil(13.0, theme::text_muted()))
                .style(theme::ghost_button)
                .padding(5)
                .on_press(Message::OpenModal(ActiveModal::ListForm(list.id.clone()))),
            button(crate::icons::x(13.0, theme::text_muted()))
                .style(theme::ghost_button)
                .padding(5)
                .on_press(Message::DeleteList(list.id.clone())),
        ]
        .spacing(6)
        .align_y(Alignment::Center);

        // Cap số card render mỗi cột — list hàng nghìn card vẫn scroll mượt;
        // "Show more" tăng dần theo list_card_limits.
        let limit = app
            .list_card_limits
            .get(&list.id)
            .copied()
            .unwrap_or(100);
        let total = cards.len();
        let visible = &cards[..total.min(limit)];

        let mut cards_col = column![].spacing(10);
        for &card in visible {
            cards_col = cards_col.push(view_card_item(app, card));
        }
        if total > limit {
            let remaining = total - limit;
            cards_col = cards_col.push(
                button(
                    text(i18n::trf(lang, "Show {0} more", &[&remaining.to_string()]))
                        .size(12)
                        .color(theme::accent_text()),
                )
                .style(theme::ghost_button)
                .width(Length::Fill)
                .padding([8, 12])
                .on_press(Message::ShowMoreListCards(list.id.clone())),
            );
        }

        let add_card_area: Element<'_, Message> =
            if app.adding_card_list_id.as_deref() == Some(list.id.as_str()) {
                column![
                    text_input(&i18n::tr(lang, "Card title..."), &app.new_card_title)
                        .on_input(Message::NewCardTitleChanged)
                        .on_submit(Message::SubmitAddCard(list.id.clone()))
                        .padding(9)
                        .size(13)
                        .style(theme::input),
                    row![
                        button(text(i18n::tr(lang, "Add card")).size(12))
                            .style(theme::primary_button)
                            .padding([7, 13])
                            .on_press(Message::SubmitAddCard(list.id.clone())),
                        button(text(i18n::tr(lang, "Cancel")).size(12).color(theme::text_secondary()))
                            .style(theme::ghost_button)
                            .padding([7, 11])
                            .on_press(Message::CancelAddCard),
                    ]
                    .spacing(8),
                ]
                .spacing(8)
                .into()
            } else {
                button(
                    row![
                        crate::icons::plus(13.0, theme::accent_text()),
                        text(i18n::tr(lang, "Add card")).size(12).color(theme::accent_text()),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .style(theme::ghost_button)
                .width(Length::Fill)
                .padding([9, 12])
                .on_press(Message::StartAddCard(list.id.clone()))
                .into()
            };


        let is_drop_target = app.drag_hover_list.as_deref() == Some(list.id.as_str());
        let list_target = app.drag_list_id.is_some()
            && !list_dragging
            && app.list_hover.as_ref().map(|(id, _)| id.as_str()) == Some(list.id.as_str());
        let col_header = container(list_header)
            .width(Length::Fixed(316.0))
            .padding(14);
        let col_body = mouse_area(
            container(
                column![
                    scrollable(cards_col).style(theme::scrollable).height(Length::Shrink),
                    add_card_area,
                ]
                .spacing(14)
                .padding(14),
            )
            .width(Length::Fixed(316.0))
            .style(move |_t| {
                let mut s = theme::column_surface(_t);
                if list_target {
                    s.border.color = theme::accent();
                    s.border.width = 2.0;
                } else if is_drop_target {
                    s.border.color = theme::accent();
                    s.border.width = 2.0;
                }
                s
            }),
        )
        .on_enter(Message::ListDragEnter(list.id.clone()))
        .on_exit(Message::ListDragExit)
        .on_release(Message::ColumnRelease(list.id.clone()))
        .on_move(|p| Message::ListColumnMove(list.id.clone(), p.x));
        let col_box = container(column![col_header, col_body].spacing(0))
            .width(Length::Fixed(316.0))
            .style(|_t| container::Style {
                background: None,
                border: iced::Border {
                    color: theme::border(),
                    width: 0.0,
                    radius: 0.0.into(),
                },
                ..Default::default()
            });
        let col_full = mouse_area(col_box)
            .on_enter(Message::ListDragEnter(list.id.clone()))
            .on_exit(Message::ListDragExit)
            .on_move(|p| Message::ListColumnMove(list.id.clone(), p.x))
            .interaction(if app.drag_active || app.drag_list_id.is_some() {
                iced::mouse::Interaction::Grabbing
            } else {
                iced::mouse::Interaction::None
            });
        cols_row = cols_row.push(col_full);
    }

    // Add List column
    let add_list_box: Element<'_, Message> = if app.adding_list {
        container(
            column![
                text_input(&i18n::tr(lang, "List name..."), &app.new_list_title)
                    .on_input(Message::NewListTitleChanged)
                    .on_submit(Message::SubmitAddList)
                    .padding(9)
                    .size(13)
                    .style(theme::input),
                row![
                    button(text(i18n::tr(lang, "Add list")).size(12))
                        .style(theme::primary_button)
                        .padding([7, 13])
                        .on_press(Message::SubmitAddList),
                    button(text(i18n::tr(lang, "Cancel")).size(12).color(theme::text_secondary()))
                        .style(theme::ghost_button)
                        .padding([7, 11])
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
        button(
            row![
                crate::icons::plus(14.0, theme::accent_text()),
                text(i18n::tr(lang, "Add list")).size(13).color(theme::accent_text()),
            ]
            .spacing(7)
            .align_y(Alignment::Center),
        )
        .style(theme::outline_accent)
        .width(Length::Fixed(240.0))
        .padding([12, 16])
        .on_press(Message::StartAddList)
        .into()
    };

    cols_row = cols_row.push(add_list_box);

    let board_scroll = scrollable(cols_row)
        .style(theme::scrollable)
        .direction(scrollable::Direction::Horizontal(
            scrollable::Scrollbar::default(),
        ))
        .id(iced::widget::scrollable::Id::new("board_scroll"))
        .on_scroll(|vp| Message::BoardScrollChanged(vp.absolute_offset().x))
        .width(Length::Fill)
        .height(Length::Fill);

    let foreground = column![toolbar_container, board_scroll]
        .width(Length::Fill)
        .height(Length::Fill);

    // Floating drag ghost: a copy of the dragged card/list that follows the cursor.
    let card_ghost: Element<'_, Message> = match (app.drag_card_id.as_ref(), app.drag_cursor) {
        (Some(card_id), Some(cursor)) if app.drag_active => {
            if let Some(card) = app.data.cards.iter().find(|c| &c.id == card_id) {
                // Center the ghost horizontally on the cursor, slightly above it.
                let pos = iced::Point::new(cursor.x - 144.0, cursor.y - 28.0);
                crate::float_layer::FloatAt::new(pos, 288.0, card_visual(app, card, true)).into()
            } else {
                container(text("")).into()
            }
        }
        _ => container(text("")).into(),
    };

    let list_ghost: Element<'_, Message> = match (app.drag_list_id.as_ref(), app.drag_cursor) {
        (Some(list_id), Some(cursor)) if app.drag_list_moved => {
            if let Some(list) = app.data.lists.iter().find(|l| &l.id == list_id) {
                let pos = iced::Point::new(cursor.x - 158.0, cursor.y - 30.0);
                crate::float_layer::FloatAt::new(pos, 316.0, list_ghost_visual(app, list)).into()
            } else {
                container(text("")).into()
            }
        }
        _ => container(text("")).into(),
    };

    let ghost_layer: Element<'_, Message> = if app.drag_active || app.drag_list_moved {
        stack![card_ghost, list_ghost].into()
    } else {
        container(text("")).into()
    };

    // Track the cursor continuously so CardPress can tell a click from a drag.
    let board_area = mouse_area(
        stack![foreground, ghost_layer]
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .on_move(|p| Message::DragCursorMove(p))
    .interaction(if app.drag_active || app.drag_list_id.is_some() {
        iced::mouse::Interaction::Grabbing
    } else {
        iced::mouse::Interaction::None
    });

    if let Some(b) = board {
        match b.background_type {
            BackgroundType::Image => {
                // Chỉ vẽ ảnh nền khi handle chắc chắn giải mã được. Ảnh lỗi
                // (URL không tải được, file thiếu) làm iced_wgpu lệch batch ảnh
                // và icon của modal dính lại trên board.
                let bg_handle = background_image_handle(app, &b.background_value);
                if let Some(handle) = bg_handle {
                    let bg_img = image(handle)
                        .width(Length::Fill)
                        .height(Length::Fill)
                        .content_fit(iced::ContentFit::Cover);
                    let dim = container(text(" ").size(1))
                        .width(Length::Fill)
                        .height(Length::Fill)
                        .style(|_t| container::Style {
                            background: Some(iced::Background::Color(Color::from_rgba8(
                                5, 8, 16, 0.55,
                            ))),
                            ..Default::default()
                        });
                    stack![bg_img, dim, board_area].into()
                } else {
                    container(board_area)
                        .width(Length::Fill)
                        .height(Length::Fill)
                        .style(|_t| container::Style {
                            background: Some(iced::Background::Color(Color::from_rgb8(
                                10, 14, 24,
                            ))),
                            ..Default::default()
                        })
                        .into()
                }
            }
            BackgroundType::Color | BackgroundType::Gradient => {
                let bg_color = theme::hex_to_color(&b.background_value);
                container(board_area)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .style(move |_t| {
                        let adj = |v: f32| {
                            if theme::is_dark() {
                                (v * 0.35).max(0.02)
                            } else {
                                v + (1.0 - v) * 0.78
                            }
                        };
                        container::Style {
                            background: Some(iced::Background::Color(Color {
                                r: adj(bg_color.r),
                                g: adj(bg_color.g),
                                b: adj(bg_color.b),
                                a: 1.0,
                            })),
                            ..Default::default()
                        }
                    })
                    .into()
            }
        }
    } else {
        board_area.into()
    }
}

/// Invisible top/bottom halves of a card used to detect whether the drag
/// cursor is in the upper or lower half for precise drop positioning.
fn drop_zone<'a>(card_id: &str, top: bool) -> Element<'a, Message> {
    container(
        mouse_area(container(text(" ")).width(Length::Fill).height(Length::Fill))
            .on_enter(Message::DropZoneEnter(card_id.to_string(), top))
            .on_exit(Message::DropZoneExit(card_id.to_string(), top)),
    )
    .width(Length::Fill)
    .height(Length::FillPortion(1))
    .into()
}

/// Trả về handle ảnh nền hợp lệ cho board, hoặc None để dùng nền màu.
fn background_image_handle(
    app: &BoardmarkApp,
    value: &str,
) -> Option<iced::widget::image::Handle> {
    use crate::app::AttachmentImageState;
    use std::sync::OnceLock;

    if value.starts_with("http://") || value.starts_with("https://") {
        return match app.attachment_images.get(value) {
            Some(AttachmentImageState::Ready(handle)) => Some(handle.clone()),
            _ => None,
        };
    }

    // Preset nhúng sẵn trong binary để chạy được từ mọi thư mục (app cài đặt).
    let bundled: Option<&OnceLock<iced::widget::image::Handle>> = match value {
        "assets/images/board_cover_mountain_mist_1798332410293.jpg" => {
            static H: OnceLock<iced::widget::image::Handle> = OnceLock::new();
            Some(&H)
        }
        "assets/images/board_cover_slate_horizon_1798332412763.jpg" => {
            static H: OnceLock<iced::widget::image::Handle> = OnceLock::new();
            Some(&H)
        }
        "assets/images/board_cover_stone_geometry_1798332413702.jpg" => {
            static H: OnceLock<iced::widget::image::Handle> = OnceLock::new();
            Some(&H)
        }
        "assets/images/board_cover_sage_shadow_1798332413968.jpg" => {
            static H: OnceLock<iced::widget::image::Handle> = OnceLock::new();
            Some(&H)
        }
        _ => None,
    };
    if let Some(cell) = bundled {
        let handle = cell.get_or_init(|| {
            let bytes: &'static [u8] = match value {
                "assets/images/board_cover_mountain_mist_1798332410293.jpg" => {
                    include_bytes!("../../assets/images/board_cover_mountain_mist_1798332410293.jpg")
                }
                "assets/images/board_cover_slate_horizon_1798332412763.jpg" => {
                    include_bytes!("../../assets/images/board_cover_slate_horizon_1798332412763.jpg")
                }
                "assets/images/board_cover_stone_geometry_1798332413702.jpg" => {
                    include_bytes!("../../assets/images/board_cover_stone_geometry_1798332413702.jpg")
                }
                _ => include_bytes!("../../assets/images/board_cover_sage_shadow_1798332413968.jpg"),
            };
            iced::widget::image::Handle::from_bytes(bytes)
        });
        return Some(handle.clone());
    }

    if std::path::Path::new(value).exists() {
        Some(iced::widget::image::Handle::from_path(value))
    } else {
        None
    }
}

fn list_ghost_visual<'a>(app: &'a BoardmarkApp, list: &'a BoardList) -> Element<'a, Message> {
    let card_count = app.data.cards.iter().filter(|c| c.list_id == list.id).count();
    let count_label = if list.wip_limit > 0 {
        format!("{}/{}", card_count, list.wip_limit)
    } else {
        card_count.to_string()
    };
    let header = row![
        container(crate::icons::grip(14.0, theme::text_muted()))
            .width(Length::Fixed(24.0))
            .height(Length::Fixed(24.0)),
        text(&list.title).size(14).color(theme::text_primary()),
        iced::widget::horizontal_space(),
        container(text(count_label).size(11).color(theme::text_secondary()))
            .padding([2, 9])
            .style(theme::pill_badge(
                theme::surface_strong(),
                theme::text_secondary(),
            )),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    container(header)
        .width(Length::Fixed(316.0))
        .padding(14)
        .style(|_t| container::Style {
            background: Some(iced::Background::Color(theme::fill(0.98))),
            border: iced::Border {
                color: theme::accent(),
                width: 2.0,
                radius: 13.0.into(),
            },
            shadow: iced::Shadow {
                color: Color::from_rgba8(0, 0, 0, 0.35),
                offset: iced::Vector::new(0.0, 4.0),
                blur_radius: 12.0,
            },
            ..Default::default()
        })
        .into()
}

fn view_card_item<'a>(app: &'a BoardmarkApp, card: &'a BoardCard) -> Element<'a, Message> {
    let visual = card_visual(app, card, false);
    let zones = column![drop_zone(&card.id, true), drop_zone(&card.id, false)]
        .width(Length::Fill)
        .height(Length::Fill);
    let stacked = stack![visual, zones].width(Length::Fill);
    mouse_area(stacked)
        .on_press(Message::CardPress(card.id.clone()))
        .on_release(Message::CardRelease(card.id.clone()))
        .on_right_press(Message::OpenModal(ActiveModal::CardMenu(card.id.clone())))
        .on_enter(Message::CardHoverEnter(card.id.clone()))
        .on_exit(Message::CardHoverExit)
        .interaction(if app.drag_active || app.drag_list_id.is_some() {
            iced::mouse::Interaction::Grabbing
        } else {
            iced::mouse::Interaction::Pointer
        })
        .into()
}

fn card_visual<'a>(
    app: &'a BoardmarkApp,
    card: &'a BoardCard,
    ghost: bool,
) -> Element<'a, Message> {
    let lang = app.lang();
    let mut inner = column![].spacing(7);

    if !card.label_ids.is_empty() {
        let mut labels_row = row![].spacing(5);
        for lid in &card.label_ids {
            if let Some((name, color)) = app.resolve_label(lid) {
                let lc = theme::hex_to_color(&color);
                labels_row = labels_row.push(
                    container(text(i18n::tr(lang, &name)).size(10).color(Color::WHITE))
                        .padding([2, 7])
                        .style(theme::pill_badge(lc, Color::WHITE)),
                );
            }
        }
        inner = inner.push(labels_row.wrap());
    }

    let title_color = if card.is_completed {
        theme::text_muted()
    } else {
        theme::text_primary()
    };
    // Header row: project + priority pills on their own row above the title
    let mut header_row = row![].spacing(6).align_y(Alignment::Center);
    if !card.project_id.is_empty() {
        if let Some(proj) = app.data.projects.iter().find(|p| p.id == card.project_id) {
            let pc = theme::hex_to_color(&proj.color);
            header_row = header_row.push(
                container(
                    text(proj.name.clone()).size(10).color(Color::WHITE),
                )
                .padding([2, 7])
                .style(theme::pill_badge(pc, Color::WHITE)),
            );
        }
    }
    if card.priority != CardPriority::Medium {
        let pc = theme::hex_to_color(card.priority.color_hex());
        header_row = header_row.push(
            container(
                text(i18n::tr(lang, card.priority.label()))
                    .size(10)
                    .color(Color::WHITE),
            )
            .padding([2, 7])
            .style(theme::pill_badge(pc, Color::WHITE)),
        );
    }
    inner = inner.push(header_row);

    let mut title_row = row![].spacing(0);
    let mut cur = String::new();
    let mut cur_emoji = false;
    let mut have = false;
    let mut runs: Vec<(String, bool)> = Vec::new();
    for ch in card.title.chars() {
        let e = crate::emoji::is_emoji(ch);
        if have && e != cur_emoji {
            runs.push((std::mem::take(&mut cur), cur_emoji));
            cur_emoji = e;
        } else if !have {
            cur_emoji = e;
            have = true;
        }
        cur.push(ch);
    }
    if have {
        runs.push((cur, cur_emoji));
    }
    for (txt, is_em) in &runs {
        if *is_em {
            title_row = title_row.push(text(txt.clone()).size(14).color(title_color).font(crate::emoji::EMOJI_FONT));
        } else {
            title_row = title_row.push(text(txt.clone()).size(14).color(title_color));
        }
    }
    inner = inner.push(title_row);

    // Meta row: due date, checklist, comments, initials
    let mut meta_row: iced::widget::Row<'_, Message, iced::Theme, iced::Renderer> = row![].spacing(6).align_y(Alignment::Center);

    if !card.due_date.is_empty() {
        let state = get_due_state(&card.due_date, card.is_completed);
        let (bg, fg) = match state {
            DueState::Completed => (
                Color::from_rgba8(34, 197, 94, 0.18),
                theme::success(),
            ),
            DueState::Overdue => (
                Color::from_rgba8(244, 63, 94, 0.18),
                theme::danger(),
            ),
            DueState::Today => (
                Color::from_rgba8(251, 191, 36, 0.18),
                theme::warning(),
            ),
            _ => (
                theme::surface_strong(),
                theme::text_secondary(),
            ),
        };
        meta_row = meta_row.push(
            container(
                text(i18n::format_short_date(lang, &card.due_date))
                    .size(11)
                    .color(fg),
            )
                .padding([2, 7])
                .style(theme::pill_badge(bg, fg)),
        );
    }

    if card.checklist_total > 0 {
        let done = card.checklist_done == card.checklist_total;
        let meta_color = if done {
            theme::success()
        } else {
            theme::text_muted()
        };
        meta_row = meta_row.push(
            row![
                crate::icons::checklist(13.0, meta_color),
                text(format!("{}/{}", card.checklist_done, card.checklist_total))
                    .size(11)
                    .color(meta_color),
            ]
            .spacing(3)
            .align_y(Alignment::Center),
        );
    }

    if card.comment_count > 0 {
        meta_row = meta_row.push(
            row![
                crate::icons::message(13.0, theme::text_muted()),
                text(card.comment_count.to_string())
                    .size(11)
                    .color(theme::text_muted()),
            ]
            .spacing(3)
            .align_y(Alignment::Center),
        );
    }

    if !card.assignee_name.is_empty() {
        meta_row = meta_row.push(crate::avatar::avatar(&card.assignee_name, 20.0));
    }

    inner = inner.push(meta_row.wrap());

    // Trello-style cover: ảnh attachment đầu tiên của card làm cover full-width.
    let cover_el: Option<Element<'_, Message>> = card
        .attachments
        .first()
        .and_then(|a| match app.attachment_images.get(&a.url) {
            Some(crate::app::AttachmentImageState::Ready(handle)) => {
                Some(
                    iced::widget::image::Image::new(handle.clone())
                        .width(Length::Fill)
                        .height(Length::Fixed(110.0))
                        .content_fit(iced::ContentFit::Cover)
                        .into(),
                )
            }
            _ => None,
        });

    let card_hovered = !ghost && app.hovered_card_id.as_deref() == Some(card.id.as_str());
    let card_dragging = app.drag_card_id.as_deref() == Some(card.id.as_str());
    let body: Element<'_, Message> = match cover_el {
        Some(cover) => column![
            cover,
            container(inner)
                .width(Length::Fill)
                .padding(iced::Padding {
                    top: 4.0,
                    right: 14.0,
                    bottom: 14.0,
                    left: 14.0,
                }),
        ]
        .spacing(0)
        .into(),
        None => container(inner)
            .width(Length::Fill)
            .padding(14)
            .into(),
    };
    container(body)
        .width(Length::Fill)
        .style(move |_t| {
            let (border_color, bg_alpha) = if ghost && card_dragging {
                (theme::accent(), 0.92_f32)
            } else if card_dragging {
                // Original card dims in place while its ghost follows the cursor.
                (theme::border(), 0.35_f32)
            } else if card_hovered {
                (Color::from_rgba8(139, 124, 255, 0.6), 0.92_f32)
            } else {
                (theme::border(), 0.82_f32)
            };
            container::Style {
                background: Some(iced::Background::Color(theme::fill(bg_alpha))),
                border: iced::Border {
                    color: border_color,
                    width: 1.0,
                    radius: 13.0.into(),
                },
                shadow: iced::Shadow {
                    color: Color::from_rgba8(0, 0, 0, 0.3),
                    offset: iced::Vector::new(0.0, 4.0),
                    blur_radius: 12.0,
                },
                text_color: Some(theme::text_primary()),
            }
        })
        .into()
}
