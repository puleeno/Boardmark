use iced::widget::{button, column, container, row, scrollable, text, text_editor, text_input};
use iced::{Alignment, Color, Element, Length};

use crate::app::{BoardmarkApp, Message};
use crate::models::bookmark::format_bookmark_date_vi;
use crate::theme;

pub fn view(app: &BoardmarkApp) -> Element<'_, Message> {
    let sidebar = view_sidebar(app);

    let editor_area: Element<'_, Message> = if let Some(note_id) = &app.active_note_id {
        if let Some(note) = app.data.notes.iter().find(|n| &n.id == note_id) {
            let pin_label = if note.pinned { "★ Đã ghim" } else { "☆ Ghim" };

            let top_actions = row![
                text_input("Tiêu đề ghi chú...", &app.note_title_input)
                    .on_input(Message::NoteTitleChanged)
                    .padding([10, 14])
                    .size(20)
                    .width(Length::Fill),
                button(text(pin_label).size(13))
                    .style(if note.pinned {
                        theme::primary_button
                    } else {
                        theme::ghost_button
                    })
                    .padding([8, 12])
                    .on_press(Message::ToggleNotePin(note.id.clone())),
                button(text("Xóa").size(13))
                    .style(theme::danger_button)
                    .padding([8, 12])
                    .on_press(Message::DeleteNote(note.id.clone())),
            ]
            .spacing(10)
            .align_y(Alignment::Center);

            let meta_line = text(format!(
                "Cập nhật: {}",
                format_bookmark_date_vi(note.updated_at)
            ))
            .size(12)
            .color(Color::from_rgb8(100, 116, 139));

            let editor = text_editor(&app.note_content_input)
                .placeholder("Viết nội dung ghi chú của bạn tại đây...")
                .on_action(Message::NoteContentAction)
                .height(Length::Fill)
                .padding(14);

            container(
                column![top_actions, meta_line, editor]
                    .spacing(12)
                    .padding(24),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_t| container::Style {
                background: Some(iced::Background::Color(Color::WHITE)),
                ..Default::default()
            })
            .into()
        } else {
            empty_state()
        }
    } else {
        empty_state()
    };

    row![sidebar, editor_area]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn empty_state<'a>() -> Element<'a, Message> {
    container(
        column![
            text("Chọn một ghi chú hoặc tạo ghi chú mới")
                .size(16)
                .color(Color::from_rgb8(100, 116, 139)),
            button(text("+ Tạo ghi chú mới").size(14))
                .style(theme::primary_button)
                .padding([10, 18])
                .on_press(Message::CreateNote),
        ]
        .spacing(14)
        .align_x(Alignment::Center),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .align_x(Alignment::Center)
    .align_y(Alignment::Center)
    .style(|_t| container::Style {
        background: Some(iced::Background::Color(Color::from_rgb8(248, 250, 252))),
        ..Default::default()
    })
    .into()
}

fn view_sidebar(app: &BoardmarkApp) -> Element<'_, Message> {
    let header = row![
        text("Ghi chú").size(18).color(Color::from_rgb8(15, 23, 42)),
        iced::widget::horizontal_space(),
        button(text("+ Mới").size(13))
            .style(theme::primary_button)
            .padding([6, 12])
            .on_press(Message::CreateNote),
    ]
    .align_y(Alignment::Center);

    let search = text_input("Tìm ghi chú...", &app.note_search)
        .on_input(Message::NoteSearchChanged)
        .padding([8, 10])
        .size(13);

    let q = app.note_search.trim().to_lowercase();
    let mut notes: Vec<_> = app
        .data
        .notes
        .iter()
        .filter(|n| {
            !n.archived
                && (q.is_empty()
                    || n.title.to_lowercase().contains(&q)
                    || n.content.to_lowercase().contains(&q))
        })
        .collect();
    notes.sort_by(|a, b| b.pinned.cmp(&a.pinned).then(b.updated_at.cmp(&a.updated_at)));

    let mut list = column![].spacing(8);
    for note in notes {
        let is_active = app.active_note_id.as_deref() == Some(note.id.as_str());
        let title_str = if note.title.trim().is_empty() {
            "Ghi chú không tiêu đề"
        } else {
            note.title.as_str()
        };
        let prefix = if note.pinned { "★ " } else { "" };
        let preview: String = note
            .content
            .lines()
            .next()
            .unwrap_or("")
            .chars()
            .take(48)
            .collect();

        let item_content = column![
            text(format!("{}{}", prefix, title_str))
                .size(14)
                .color(if is_active {
                    Color::WHITE
                } else {
                    Color::from_rgb8(15, 23, 42)
                }),
            text(if preview.is_empty() {
                "Không có nội dung".to_string()
            } else {
                preview
            })
            .size(12)
            .color(if is_active {
                Color::from_rgba8(255, 255, 255, 0.8)
            } else {
                Color::from_rgb8(100, 116, 139)
            }),
        ]
        .spacing(4);

        list = list.push(
            button(item_content)
                .style(if is_active {
                    theme::primary_button
                } else {
                    theme::ghost_button
                })
                .width(Length::Fill)
                .padding([10, 12])
                .on_press(Message::SelectNote(note.id.clone())),
        );
    }

    container(
        column![header, search, scrollable(list).height(Length::Fill)]
            .spacing(12)
            .padding(16),
    )
    .width(Length::Fixed(280.0))
    .height(Length::Fill)
    .style(theme::sidebar_surface)
    .into()
}
