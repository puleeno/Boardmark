use iced::widget::{button, column, container, row, scrollable, text, text_input};
use iced::{Alignment, Color, Element, Length};

use crate::app::{ActiveModal, BoardmarkApp, Message};
use crate::models::bookmark::{BookmarkContentType, COLLECTION_COLORS};
use crate::models::kanban::{
    BACKGROUND_PRESETS, BOARD_LABELS, COVER_COLOR_PRESETS, PROJECT_COLORS, CardPriority,
};
use crate::theme;

pub fn view(app: &BoardmarkApp) -> Element<'_, Message> {
    let modal_body: Element<'_, Message> = match &app.active_modal {
        ActiveModal::None => text("").into(),
        ActiveModal::CardDetail(card_id) => view_card_detail(app, card_id),
        ActiveModal::BoardSettings(board_id) => view_board_modal(app, board_id.as_deref()),
        ActiveModal::BookmarkForm(bm_id) => view_bookmark_modal(app, bm_id.as_deref()),
        ActiveModal::CollectionForm(col_id) => view_collection_modal(app, col_id.as_deref()),
        ActiveModal::ProjectForm(proj_id) => view_project_modal(app, proj_id.as_deref()),
        ActiveModal::CommandPalette => view_command_palette(app),
        ActiveModal::TrelloImport => view_trello_import_modal(app),
    };

    container(
        container(modal_body)
            .width(Length::Fixed(640.0))
            .max_height(680.0)
            .style(theme::modal_card),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .align_x(Alignment::Center)
    .align_y(Alignment::Center)
    .style(theme::modal_backdrop)
    .into()
}

fn view_card_detail<'a>(app: &'a BoardmarkApp, card_id: &'a str) -> Element<'a, Message> {
    let Some(card) = app.data.cards.iter().find(|c| c.id == card_id) else {
        return column![
            text("Không tìm thấy thẻ").size(16),
            button(text("Đóng")).on_press(Message::CloseModal),
        ]
        .padding(24)
        .into();
    };

    let header = row![
        text("Chi tiết thẻ").size(18).color(Color::from_rgb8(15, 23, 42)),
        iced::widget::horizontal_space(),
        button(text(if card.is_completed { "✓ Đã xong" } else { "Đánh dấu xong" }).size(12))
            .style(theme::ghost_button)
            .padding([6, 10])
            .on_press(Message::ToggleCardCompleted(card.id.clone())),
        button(text("Đóng").size(13))
            .style(theme::ghost_button)
            .padding([6, 10])
            .on_press(Message::CloseModal),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let title_field = column![
        text("Tiêu đề").size(12).color(Color::from_rgb8(100, 116, 139)),
        text_input("Tiêu đề thẻ...", &app.card_title_input)
            .on_input(Message::CardTitleChanged)
            .padding(8)
            .size(14),
    ]
    .spacing(4);

    let desc_field = column![
        text("Mô tả").size(12).color(Color::from_rgb8(100, 116, 139)),
        text_input("Thêm mô tả chi tiết...", &app.card_desc_input)
            .on_input(Message::CardDescChanged)
            .padding(8)
            .size(13),
    ]
    .spacing(4);

    let due_assignee = row![
        column![
            text("Hạn chót (YYYY-MM-DD)").size(12).color(Color::from_rgb8(100, 116, 139)),
            text_input("2026-12-31", &app.card_due_input)
                .on_input(Message::CardDueChanged)
                .padding(8)
                .size(13),
        ]
        .spacing(4)
        .width(Length::Fill),
        column![
            text("Người phụ trách").size(12).color(Color::from_rgb8(100, 116, 139)),
            text_input("Tên...", &app.card_assignee_input)
                .on_input(Message::CardAssigneeChanged)
                .padding(8)
                .size(13),
        ]
        .spacing(4)
        .width(Length::Fill),
    ]
    .spacing(12);

    // Priority
    let mut priority_row = row![].spacing(6);
    for &p in CardPriority::all() {
        let active = card.priority == p;
        priority_row = priority_row.push(
            button(text(p.label()).size(12))
                .style(if active { theme::primary_button } else { theme::ghost_button })
                .padding([5, 10])
                .on_press(Message::CardPriorityChanged(p)),
        );
    }

    // Labels
    let mut labels_row = row![].spacing(6);
    for l in BOARD_LABELS {
        let active = card.label_ids.iter().any(|id| id == l.id);
        labels_row = labels_row.push(
            button(text(if active { format!("✓ {}", l.name) } else { l.name.to_string() }).size(11))
                .style(if active { theme::primary_button } else { theme::ghost_button })
                .padding([4, 8])
                .on_press(Message::ToggleCardLabel(l.id.to_string())),
        );
    }

    // Cover color
    let mut cover_row = row![].spacing(6);
    for &(hex, label) in COVER_COLOR_PRESETS {
        let active = card.cover_color == hex;
        cover_row = cover_row.push(
            button(text(label).size(11))
                .style(if active { theme::primary_button } else { theme::ghost_button })
                .padding([4, 8])
                .on_press(Message::CardCoverColorChanged(hex.to_string())),
        );
    }

    // Move to list
    let mut move_row = row![].spacing(6);
    for list in app.data.lists.iter().filter(|l| l.board_id == card.board_id && !l.archived) {
        let active = list.id == card.list_id;
        move_row = move_row.push(
            button(text(&list.title).size(11))
                .style(if active { theme::primary_button } else { theme::ghost_button })
                .padding([4, 8])
                .on_press(Message::MoveCardToList(card.id.clone(), list.id.clone())),
        );
    }

    // Checklist
    let mut checklist_col = column![
        text("Danh sách kiểm tra").size(13).color(Color::from_rgb8(15, 23, 42)),
    ]
    .spacing(6);
    for item in app.data.checklists.iter().filter(|i| i.card_id == card.id) {
        let mark = if item.done { "☑" } else { "☐" };
        checklist_col = checklist_col.push(
            row![
                button(text(format!("{} {}", mark, item.text)).size(13))
                    .style(theme::ghost_button)
                    .width(Length::Fill)
                    .padding([4, 6])
                    .on_press(Message::ToggleChecklistItem(item.id.clone())),
                button(text("×").size(13))
                    .style(theme::ghost_button)
                    .padding([4, 8])
                    .on_press(Message::DeleteChecklistItem(item.id.clone())),
            ]
            .align_y(Alignment::Center),
        );
    }
    checklist_col = checklist_col.push(
        row![
            text_input("Thêm mục kiểm tra...", &app.new_checklist_text)
                .on_input(Message::NewChecklistTextChanged)
                .on_submit(Message::AddChecklistItem)
                .padding(7)
                .size(13),
            button(text("Thêm").size(12))
                .style(theme::primary_button)
                .padding([7, 12])
                .on_press(Message::AddChecklistItem),
        ]
        .spacing(8),
    );

    // Comments
    let mut comments_col = column![
        text("Bình luận").size(13).color(Color::from_rgb8(15, 23, 42)),
    ]
    .spacing(6);
    for cmt in app.data.comments.iter().filter(|c| c.card_id == card.id) {
        comments_col = comments_col.push(
            container(
                column![
                    text(&cmt.author_name).size(11).color(Color::from_rgb8(100, 116, 139)),
                    text(&cmt.text).size(13).color(Color::from_rgb8(15, 23, 42)),
                ]
                .spacing(2),
            )
            .padding(8)
            .width(Length::Fill)
            .style(theme::surface_card),
        );
    }
    comments_col = comments_col.push(
        row![
            text_input("Viết bình luận...", &app.new_comment_text)
                .on_input(Message::NewCommentTextChanged)
                .on_submit(Message::AddComment)
                .padding(7)
                .size(13),
            button(text("Gửi").size(12))
                .style(theme::primary_button)
                .padding([7, 12])
                .on_press(Message::AddComment),
        ]
        .spacing(8),
    );

    let footer = row![
        button(text(if card.archived { "Khôi phục" } else { "Lưu trữ" }).size(13))
            .style(theme::ghost_button)
            .padding([8, 12])
            .on_press(Message::ArchiveCard(card.id.clone())),
        button(text("Xóa thẻ").size(13))
            .style(theme::danger_button)
            .padding([8, 12])
            .on_press(Message::DeleteCard(card.id.clone())),
        iced::widget::horizontal_space(),
        button(text("Lưu thay đổi").size(13))
            .style(theme::primary_button)
            .padding([8, 16])
            .on_press(Message::SaveCardDetails),
    ]
    .spacing(10);

    let body = column![
        header,
        title_field,
        desc_field,
        due_assignee,
        column![text("Độ ưu tiên").size(12).color(Color::from_rgb8(100, 116, 139)), priority_row.wrap()].spacing(4),
        column![text("Nhãn").size(12).color(Color::from_rgb8(100, 116, 139)), labels_row.wrap()].spacing(4),
        column![text("Màu bìa").size(12).color(Color::from_rgb8(100, 116, 139)), cover_row.wrap()].spacing(4),
        column![text("Chuyển sang cột").size(12).color(Color::from_rgb8(100, 116, 139)), move_row.wrap()].spacing(4),
        checklist_col,
        comments_col,
        footer,
    ]
    .spacing(14)
    .padding(22);

    scrollable(body).into()
}

fn view_board_modal<'a>(_app: &'a BoardmarkApp, board_id: Option<&'a str>) -> Element<'a, Message> {
    let title_str = if board_id.is_some() { "Cài đặt bảng" } else { "Tạo bảng mới" };
    let mut bg_row = row![].spacing(8);
    for &(_id, label, bg_type, bg_val, _) in BACKGROUND_PRESETS {
        let active = _app.board_bg_value == bg_val;
        bg_row = bg_row.push(
            button(text(label).size(12))
                .style(if active { theme::primary_button } else { theme::ghost_button })
                .padding([6, 10])
                .on_press(Message::BoardBgSelected(bg_type, bg_val.to_string())),
        );
    }

    let mut footer = row![
        button(text("Hủy").size(13))
            .style(theme::ghost_button)
            .padding([8, 14])
            .on_press(Message::CloseModal),
        iced::widget::horizontal_space(),
        button(text("Lưu bảng").size(13))
            .style(theme::primary_button)
            .padding([8, 16])
            .on_press(Message::SaveBoard),
    ]
    .spacing(10);

    if let Some(id) = board_id {
        footer = row![
            button(text("Xóa bảng").size(13))
                .style(theme::danger_button)
                .padding([8, 12])
                .on_press(Message::DeleteBoard(id.to_string())),
            iced::widget::horizontal_space(),
            button(text("Hủy").size(13))
                .style(theme::ghost_button)
                .padding([8, 14])
                .on_press(Message::CloseModal),
            button(text("Lưu bảng").size(13))
                .style(theme::primary_button)
                .padding([8, 16])
                .on_press(Message::SaveBoard),
        ]
        .spacing(10);
    }

    column![
        text(title_str).size(18).color(Color::from_rgb8(15, 23, 42)),
        text_input("Tên bảng...", &_app.board_title_input)
            .on_input(Message::BoardTitleChanged)
            .padding(10)
            .size(14),
        text_input("Mô tả bảng...", &_app.board_desc_input)
            .on_input(Message::BoardDescChanged)
            .padding(10)
            .size(13),
        text("Hình nền").size(13).color(Color::from_rgb8(100, 116, 139)),
        bg_row.wrap(),
        footer,
    ]
    .spacing(14)
    .padding(24)
    .into()
}

fn view_bookmark_modal<'a>(app: &'a BoardmarkApp, bm_id: Option<&'a str>) -> Element<'a, Message> {
    let title_str = if bm_id.is_some() { "Chỉnh sửa dấu trang" } else { "Lưu dấu trang mới" };

    let mut type_row = row![].spacing(6);
    for &t in BookmarkContentType::all() {
        let active = app.bm_type_input == t;
        type_row = type_row.push(
            button(text(t.label()).size(12))
                .style(if active { theme::primary_button } else { theme::ghost_button })
                .padding([5, 10])
                .on_press(Message::BmTypeChanged(t)),
        );
    }

    let mut col_row = row![
        button(text("Chưa phân loại").size(12))
            .style(if app.bm_collection_input.is_empty() { theme::primary_button } else { theme::ghost_button })
            .padding([5, 10])
            .on_press(Message::BmCollectionChanged(String::new())),
    ]
    .spacing(6);
    for c in &app.data.collections {
        let active = app.bm_collection_input == c.id;
        col_row = col_row.push(
            button(text(&c.name).size(12))
                .style(if active { theme::primary_button } else { theme::ghost_button })
                .padding([5, 10])
                .on_press(Message::BmCollectionChanged(c.id.clone())),
        );
    }

    let mut content = column![
        text(title_str).size(18).color(Color::from_rgb8(15, 23, 42)),
        text_input("URL (ví dụ: https://iced.rs)", &app.bm_url_input)
            .on_input(Message::BmUrlChanged)
            .padding(10)
            .size(14),
        text_input("Tiêu đề...", &app.bm_title_input)
            .on_input(Message::BmTitleChanged)
            .padding(10)
            .size(14),
        text_input("Ghi chú / mô tả ngắn...", &app.bm_excerpt_input)
            .on_input(Message::BmExcerptChanged)
            .padding(10)
            .size(13),
        text_input("Thẻ (cách nhau bằng dấu phẩy, vd: rust, ui)", &app.bm_tags_input)
            .on_input(Message::BmTagsChanged)
            .padding(10)
            .size(13),
        text("Loại nội dung").size(12).color(Color::from_rgb8(100, 116, 139)),
        type_row.wrap(),
        text("Bộ sưu tập").size(12).color(Color::from_rgb8(100, 116, 139)),
        col_row.wrap(),
    ]
    .spacing(12)
    .padding(24);

    if let Some(err) = &app.bm_error {
        content = content.push(text(err).size(13).color(Color::from_rgb8(220, 38, 38)));
    }

    let mut footer = row![
        button(text("Hủy").size(13))
            .style(theme::ghost_button)
            .padding([8, 14])
            .on_press(Message::CloseModal),
        iced::widget::horizontal_space(),
        button(text("Lưu dấu trang").size(13))
            .style(theme::primary_button)
            .padding([8, 16])
            .on_press(Message::SaveBookmark),
    ]
    .spacing(10);

    if let Some(id) = bm_id {
        footer = row![
            button(text("Xóa").size(13))
                .style(theme::danger_button)
                .padding([8, 12])
                .on_press(Message::DeleteBookmark(id.to_string())),
            iced::widget::horizontal_space(),
            button(text("Hủy").size(13))
                .style(theme::ghost_button)
                .padding([8, 14])
                .on_press(Message::CloseModal),
            button(text("Lưu dấu trang").size(13))
                .style(theme::primary_button)
                .padding([8, 16])
                .on_press(Message::SaveBookmark),
        ]
        .spacing(10);
    }

    content = content.push(footer);
    scrollable(content).into()
}

fn view_collection_modal<'a>(app: &'a BoardmarkApp, col_id: Option<&'a str>) -> Element<'a, Message> {
    let title_str = if col_id.is_some() { "Sửa bộ sưu tập" } else { "Tạo bộ sưu tập" };
    let mut color_row = row![].spacing(8);
    for &c in COLLECTION_COLORS {
        let active = app.col_color_input == c;
        color_row = color_row.push(
            button(text(if active { "✓" } else { " " }).size(12))
                .style(move |_t, _s| button::Style {
                    background: Some(iced::Background::Color(theme::hex_to_color(c))),
                    text_color: Color::WHITE,
                    border: iced::Border {
                        radius: 6.0.into(),
                        width: if active { 2.0 } else { 0.0 },
                        color: Color::from_rgb8(15, 23, 42),
                    },
                    ..Default::default()
                })
                .width(Length::Fixed(28.0))
                .height(Length::Fixed(28.0))
                .on_press(Message::ColColorChanged(c.to_string())),
        );
    }

    let footer = if let Some(id) = col_id {
        row![
            button(text("Xóa").size(13))
                .style(theme::danger_button)
                .padding([8, 12])
                .on_press(Message::DeleteCollection(id.to_string())),
            iced::widget::horizontal_space(),
            button(text("Hủy").size(13))
                .style(theme::ghost_button)
                .padding([8, 14])
                .on_press(Message::CloseModal),
            button(text("Lưu").size(13))
                .style(theme::primary_button)
                .padding([8, 16])
                .on_press(Message::SaveCollection),
        ]
        .spacing(10)
    } else {
        row![
            button(text("Hủy").size(13))
                .style(theme::ghost_button)
                .padding([8, 14])
                .on_press(Message::CloseModal),
            iced::widget::horizontal_space(),
            button(text("Tạo bộ sưu tập").size(13))
                .style(theme::primary_button)
                .padding([8, 16])
                .on_press(Message::SaveCollection),
        ]
        .spacing(10)
    };

    column![
        text(title_str).size(18).color(Color::from_rgb8(15, 23, 42)),
        text_input("Tên bộ sưu tập...", &app.col_name_input)
            .on_input(Message::ColNameChanged)
            .padding(10)
            .size(14),
        color_row.wrap(),
        footer,
    ]
    .spacing(14)
    .padding(24)
    .into()
}

fn view_project_modal<'a>(app: &'a BoardmarkApp, proj_id: Option<&'a str>) -> Element<'a, Message> {
    let title_str = if proj_id.is_some() { "Chỉnh sửa dự án" } else { "Tạo dự án mới" };
    let mut color_row = row![].spacing(8);
    for &c in PROJECT_COLORS {
        let active = app.project_color_input == c;
        color_row = color_row.push(
            button(text(if active { "✓" } else { " " }).size(12))
                .style(move |_t, _s| button::Style {
                    background: Some(iced::Background::Color(theme::hex_to_color(c))),
                    text_color: Color::WHITE,
                    border: iced::Border {
                        radius: 6.0.into(),
                        width: if active { 2.0 } else { 0.0 },
                        color: Color::from_rgb8(15, 23, 42),
                    },
                    ..Default::default()
                })
                .width(Length::Fixed(28.0))
                .height(Length::Fixed(28.0))
                .on_press(Message::ProjectColorChanged(c.to_string())),
        );
    }

    let footer = if let Some(id) = proj_id {
        row![
            button(text("Xóa").size(13))
                .style(theme::danger_button)
                .padding([8, 12])
                .on_press(Message::DeleteProject(id.to_string())),
            iced::widget::horizontal_space(),
            button(text("Hủy").size(13))
                .style(theme::ghost_button)
                .padding([8, 14])
                .on_press(Message::CloseModal),
            button(text("Lưu").size(13))
                .style(theme::primary_button)
                .padding([8, 16])
                .on_press(Message::SaveProject),
        ]
        .spacing(10)
    } else {
        row![
            button(text("Hủy").size(13))
                .style(theme::ghost_button)
                .padding([8, 14])
                .on_press(Message::CloseModal),
            iced::widget::horizontal_space(),
            button(text("Tạo dự án").size(13))
                .style(theme::primary_button)
                .padding([8, 16])
                .on_press(Message::SaveProject),
        ]
        .spacing(10)
    };

    column![
        text(title_str).size(18).color(Color::from_rgb8(15, 23, 42)),
        text_input("Tên dự án...", &app.project_name_input)
            .on_input(Message::ProjectNameChanged)
            .padding(10)
            .size(14),
        text_input("Mô tả...", &app.project_desc_input)
            .on_input(Message::ProjectDescChanged)
            .padding(10)
            .size(13),
        color_row.wrap(),
        footer,
    ]
    .spacing(14)
    .padding(24)
    .into()
}

fn view_command_palette<'a>(app: &'a BoardmarkApp) -> Element<'a, Message> {
    let q = app.command_query.trim().to_lowercase();
    let mut results = column![].spacing(6);

    for card in app.data.cards.iter().filter(|c| !c.archived) {
        if q.is_empty() || card.title.to_lowercase().contains(&q) {
            results = results.push(
                button(text(format!("🗂 Thẻ: {}", card.title)).size(13))
                    .style(theme::ghost_button)
                    .width(Length::Fill)
                    .padding([8, 10])
                    .on_press(Message::OpenCardDetail(card.id.clone())),
            );
        }
    }

    for bm in app.data.bookmarks.iter().filter(|b| !b.archived) {
        if q.is_empty() || bm.title.to_lowercase().contains(&q) || bm.url.to_lowercase().contains(&q) {
            results = results.push(
                button(text(format!("🔖 Dấu trang: {} ({})", bm.title, bm.domain)).size(13))
                    .style(theme::ghost_button)
                    .width(Length::Fill)
                    .padding([8, 10])
                    .on_press(Message::OpenBookmarkUrl(bm.url.clone())),
            );
        }
    }

    column![
        row![
            text("Tìm kiếm nhanh").size(16).color(Color::from_rgb8(15, 23, 42)),
            iced::widget::horizontal_space(),
            button(text("Đóng").size(12))
                .style(theme::ghost_button)
                .padding([4, 8])
                .on_press(Message::CloseModal),
        ]
        .align_y(Alignment::Center),
        text_input("Gõ để tìm thẻ hoặc dấu trang...", &app.command_query)
            .on_input(Message::CommandQueryChanged)
            .padding(10)
            .size(14),
        scrollable(results).height(Length::Fixed(320.0)),
    ]
    .spacing(12)
    .padding(20)
    .into()
}

fn view_trello_import_modal(app: &BoardmarkApp) -> Element<'_, Message> {
    let mut content = column![
        row![
            text("Import từ Trello.com").size(18).color(Color::from_rgb8(15, 23, 42)),
            iced::widget::horizontal_space(),
            button(text("Đóng").size(12))
                .style(theme::ghost_button)
                .padding([4, 8])
                .on_press(Message::CloseModal),
        ]
        .align_y(Alignment::Center),
        text("Nhập Trello API Key, Token và Board URL/ID để đồng bộ trực tiếp qua API:")
            .size(13)
            .color(Color::from_rgb8(100, 116, 139)),
        text_input("Trello API Key...", &app.trello_api_key)
            .on_input(Message::TrelloApiKeyChanged)
            .padding(10)
            .size(13),
        text_input("Trello Token...", &app.trello_token)
            .on_input(Message::TrelloTokenChanged)
            .padding(10)
            .size(13),
        row![
            button(text("Tải danh sách Board").size(13))
                .style(theme::primary_button)
                .padding([8, 14])
                .on_press(Message::FetchTrelloBoards),
            text_input("Hoặc nhập Board URL / ID...", &app.trello_board_input)
                .on_input(Message::TrelloBoardInputChanged)
                .padding(10)
                .size(13),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
    ]
    .spacing(12)
    .padding(24);

    if !app.trello_boards.is_empty() {
        let mut boards_list = column![].spacing(6);
        for b in &app.trello_boards {
            boards_list = boards_list.push(
                button(text(format!("📋 {}", b.name)).size(13))
                    .style(theme::ghost_button)
                    .width(Length::Fill)
                    .padding([8, 12])
                    .on_press(Message::ImportTrelloBoardById(b.id.clone())),
            );
        }
        content = content.push(
            column![
                text("Chọn Board muốn import:").size(12).color(Color::from_rgb8(100, 116, 139)),
                scrollable(boards_list).height(Length::Fixed(160.0)),
            ]
            .spacing(6),
        );
    }

    if let Some(err) = &app.trello_error {
        content = content.push(text(err).size(13).color(Color::from_rgb8(220, 38, 38)));
    }

    let api_btn_label = if app.trello_loading {
        "Đang tải từ Trello API..."
    } else {
        "Import qua Trello API"
    };

    content = content.push(
        row![
            button(text("Hoặc chọn file JSON...").size(13))
                .style(theme::ghost_button)
                .padding([8, 14])
                .on_press(Message::ImportTrelloFile),
            iced::widget::horizontal_space(),
            button(text(api_btn_label).size(13))
                .style(theme::primary_button)
                .padding([8, 16])
                .on_press(Message::SubmitTrelloApiImport),
        ]
        .spacing(10),
    );

    content.into()
}
