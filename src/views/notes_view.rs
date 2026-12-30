use iced::widget::{
    button, column, container, mouse_area, row, scrollable, text, text_input,
};
use iced::{Alignment, Color, Element, Length};

use crate::app::{ActiveModal, AttachmentTarget, BoardmarkApp, Message};
use crate::i18n::{self, Lang};
use crate::theme;

pub fn view(app: &BoardmarkApp) -> Element<'_, Message> {
    let lang = app.lang();
    let sidebar = view_sidebar(app);

    let editor_area: Element<'_, Message> = if let Some(note_id) = &app.active_note_id {
        if let Some(note) = app.data.notes.iter().find(|n| &n.id == note_id) {
            let top_actions = row![
                text_input(&i18n::tr(lang, "Note title..."), &app.note_title_input)
                    .on_input(Message::NoteTitleChanged)
                    .padding([11, 14])
                    .size(19)
                    .width(Length::Fill)
                    .style(theme::input),
                button(
                    row![
                        crate::icons::pin(
                            14.0,
                            if note.pinned {
                                Color::from_rgb8(251, 191, 36)
                            } else {
                                theme::text_secondary()
                            },
                        ),
                        text(if note.pinned {
                            i18n::tr(lang, "Pinned")
                        } else {
                            i18n::tr(lang, "Pin")
                        })
                            .size(12)
                            .color(if note.pinned {
                                Color::from_rgb8(251, 191, 36)
                            } else {
                                theme::text_secondary()
                            }),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .style(theme::ghost_button)
                .padding([9, 13])
                .on_press(Message::ToggleNotePin(note.id.clone())),
                button(crate::icons::trash(15.0, theme::danger()))
                    .style(theme::ghost_button)
                    .padding(10)
                    .on_press(Message::DeleteNote(note.id.clone())),
            ]
            .spacing(10)
            .align_y(Alignment::Center);

            let meta_line = row![
                container(text(" ").size(6))
                    .width(Length::Fixed(8.0))
                    .height(Length::Fixed(8.0))
                    .style(theme::pill_badge(
                        theme::hex_to_color(&note.color),
                        theme::hex_to_color(&note.color),
                    )),
                text(i18n::trf(
                    lang,
                    "Updated: {0}",
                    &[&i18n::format_relative_date(lang, note.updated_at)],
                ))
                .size(12)
                .color(theme::text_muted()),
            ]
            .spacing(8)
            .align_y(Alignment::Center);

            let editor = crate::views::markdown_view::editor(
                &app.note_content_input,
                &app.note_md_items,
                Message::NoteContentAction,
                Message::SetNoteFormat,
                Message::SetNotePreview,
                app.note_preview,
                lang,
                i18n::tr(lang, "Write your note here..."),
                Length::Fill,
                crate::views::markdown_view::FIELD_NOTE,
            );

            // Checklist của ghi chú
            let mut note_items: Vec<_> = note.checklist.iter().collect();
            note_items.sort_by_key(|i| i.position);
            let checklist_done = note_items.iter().filter(|i| i.done).count();

            let mut checklist_rows: iced::widget::Column<'_, Message> =
                column![].spacing(4);
            for item in note_items {
                checklist_rows = checklist_rows.push(
                    row![
                        button(
                            row![
                                if item.done {
                                    crate::icons::check(13.0, theme::success())
                                } else {
                                    crate::icons::x(13.0, theme::text_muted())
                                },
                                text(&item.text)
                                    .size(13)
                                    .color(if item.done {
                                        theme::text_muted()
                                    } else {
                                        theme::text_primary()
                                    }),
                            ]
                            .spacing(8)
                            .align_y(Alignment::Center),
                        )
                        .style(theme::ghost_button)
                        .width(Length::Fill)
                        .padding([6, 9])
                        .on_press(Message::ToggleNoteChecklistItem(item.id.clone())),
                        button(crate::icons::trash(13.0, theme::text_muted()))
                            .style(theme::ghost_button)
                            .padding(6)
                            .on_press(Message::DeleteNoteChecklistItem(item.id.clone())),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                );
            }

            let checklist_list_el: Element<'_, Message> = if note.checklist.is_empty() {
                text(i18n::tr(lang, "No checklist items yet."))
                    .size(11)
                    .color(theme::text_muted())
                    .into()
            } else {
                scrollable(checklist_rows)
                    .style(theme::scrollable)
                    .height(Length::Fixed(140.0))
                    .into()
            };

            let checklist_block = column![
                row![
                    crate::icons::checklist(13.0, theme::text_secondary()),
                    text(i18n::tr(lang, "Checklist"))
                        .size(12)
                        .color(theme::text_secondary()),
                    iced::widget::horizontal_space(),
                    text(format!("{}/{}", checklist_done, note.checklist.len()))
                        .size(11)
                        .color(theme::text_muted()),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
                checklist_list_el,
                row![
                    text_input(
                        &i18n::tr(lang, "Add checklist item..."),
                        &app.note_checklist_text,
                    )
                    .on_input(Message::NoteChecklistTextChanged)
                    .on_submit(Message::AddNoteChecklistItem)
                    .padding(9)
                    .size(12)
                    .style(theme::input),
                    button(text(i18n::tr(lang, "Add")).size(12).color(theme::accent_text()))
                        .style(theme::ghost_button)
                        .padding([9, 13])
                        .on_press(Message::AddNoteChecklistItem),
                ]
                .spacing(8),
            ]
            .spacing(8);

            let attachments_el = crate::views::attachments::view(
                app,
                &AttachmentTarget::Note(note.id.clone()),
                &note.attachments,
            );

            container(
                column![
                    top_actions,
                    meta_line,
                    editor,
                    checklist_block,
                    attachments_el,
                ]
                .spacing(14)
                .padding(22),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .style(theme::glass_card)
            .into()
        } else {
            empty_state(lang)
        }
    } else {
        empty_state(lang)
    };

    row![sidebar, editor_area]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn empty_state<'a>(lang: Lang) -> Element<'a, Message> {
    container(
        column![
            crate::icons::note(30.0, theme::text_muted()),
            text(i18n::tr(lang, "Select a note or create a new one"))
                .size(15)
                .color(theme::text_secondary()),
            button(
                row![
                    crate::icons::plus(14.0, Color::WHITE),
                    text(i18n::tr(lang, "New note")).size(13).color(Color::WHITE),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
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
    .style(theme::app_background)
    .into()
}

fn view_sidebar(app: &BoardmarkApp) -> Element<'_, Message> {
    let lang = app.lang();
    let header = row![
        text(i18n::tr(lang, "Notes")).size(16).color(theme::text_primary()),
        iced::widget::horizontal_space(),
        button(
            row![
                crate::icons::plus(13.0, Color::WHITE),
                text(i18n::tr(lang, "New")).size(12).color(Color::WHITE),
            ]
            .spacing(5)
            .align_y(Alignment::Center),
        )
        .style(theme::primary_button)
        .padding([7, 12])
        .on_press(Message::CreateNote),
    ]
    .align_y(Alignment::Center);

    let search = text_input(&i18n::tr(lang, "Search notes..."), &app.note_search)
        .on_input(Message::NoteSearchChanged)
        .padding([8, 11])
        .size(13)
        .style(theme::input);

    let q = app.note_search.trim();
    let results = if q.is_empty() {
        None
    } else {
        Some(app.search_engine.search(q))
    };
    let mut notes: Vec<_> = app
        .data
        .notes
        .iter()
        .filter(|n| {
            !n.archived
                && results
                    .as_ref()
                    .map(|r| r.notes.contains(&n.id))
                    .unwrap_or(true)
        })
        .collect();
    notes.sort_by(|a, b| b.pinned.cmp(&a.pinned).then(b.updated_at.cmp(&a.updated_at)));

    let mut list = column![].spacing(8);
    for note in notes {
        let is_active = app.active_note_id.as_deref() == Some(note.id.as_str());
        let title_str = if note.title.trim().is_empty() {
            i18n::tr(lang, "Untitled note")
        } else {
            note.title.clone()
        };
        let preview: String = note
            .content
            .lines()
            .next()
            .unwrap_or("")
            .chars()
            .take(48)
            .collect();

        let item_content: Element<'_, Message> = column![
            row![
                if note.pinned {
                    crate::icons::pin(12.0, Color::from_rgb8(251, 191, 36))
                } else {
                    crate::icons::note(12.0, theme::text_muted())
                },
                text(title_str)
                    .size(13)
                    .color(if is_active {
                        theme::accent_text()
                    } else {
                        theme::text_primary()
                    }),
            ]
            .spacing(7)
            .align_y(Alignment::Center),
            text(if preview.is_empty() {
                i18n::tr(lang, "No content")
            } else {
                preview
            })
            .size(11)
            .color(theme::text_muted()),
        ]
        .spacing(5)
        .width(Length::Fill)
        .into();

        list = list.push(
            mouse_area(
                button(item_content)
                    .style(theme::chip_or_ghost(is_active))
                    .width(Length::Fill)
                    .padding([11, 13])
                    .on_press(Message::SelectNote(note.id.clone())),
            )
            .on_right_press(Message::OpenModal(ActiveModal::NoteMenu(note.id.clone()))),
        );
    }

    container(
        column![header, search, scrollable(list).style(theme::scrollable).height(Length::Fill)]
            .spacing(12)
            .padding(16),
    )
    .width(Length::Fixed(290.0))
    .height(Length::Fill)
    .style(theme::sidebar_surface)
    .into()
}
