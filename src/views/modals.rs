use iced::widget::{
    button, column, container, mouse_area, row, scrollable, stack, text, text_input,
};
use iced::{Alignment, Color, Element, Length};

use crate::app::{
    AccountField, ActiveModal, AttachmentTarget, BoardmarkApp, CardDetailDropdown, ContactField,
    Message,
};
use crate::i18n::{self, Lang};
use crate::models::bookmark::{BookmarkContentType, COLLECTION_COLORS};
use crate::models::contact::{CONTACT_COLORS, CONTACT_GROUPS};
use crate::models::kanban::{
    BACKGROUND_PRESETS, LABEL_COLORS, BackgroundType, BoardCard, CardPriority, PROJECT_COLORS,
};
use crate::theme;

fn field_label(label: String) -> Element<'static, Message> {
    text(label).size(11).color(theme::text_muted()).into()
}

fn format_comment_time(ts: i64) -> String {
    use chrono::{DateTime, Local, TimeZone};
    match Local.timestamp_opt(ts, 0).single() {
        Some(dt) => {
            let dt: DateTime<Local> = dt;
            dt.format("%H:%M %d/%m").to_string()
        }
        None => String::new(),
    }
}

fn styled_input<'a>(
    placeholder: impl Into<String>,
    value: &'a str,
    on_input: impl Fn(String) -> Message + 'a,
) -> text_input::TextInput<'a, Message> {
    let placeholder = placeholder.into();
    text_input(&placeholder, value)
        .on_input(on_input)
        .padding(10)
        .size(13)
        .style(theme::input)
}

pub fn view(app: &BoardmarkApp) -> Element<'_, Message> {
    let modal_body: Element<'_, Message> = match &app.active_modal {
        ActiveModal::None => text("").into(),
        ActiveModal::CardDetail(card_id) => view_card_detail(app, card_id),
        ActiveModal::BoardSettings => view_board_modal(app),
        ActiveModal::BookmarkForm(bm_id) => view_bookmark_modal(app, bm_id.as_deref()),
        ActiveModal::CollectionForm(col_id) => view_collection_modal(app, col_id.as_deref()),
        ActiveModal::ProjectForm(proj_id) => view_project_modal(app, proj_id.as_deref()),
        ActiveModal::ArchivedCards => view_archived_modal(app),
        ActiveModal::ListForm(list_id) => view_list_form(app, list_id),
        ActiveModal::ContactForm(contact_id) => view_contact_form(app, contact_id.as_deref()),
        ActiveModal::AccountForm(account_id) => view_account_form(app, account_id.as_deref()),
        ActiveModal::AccountTypes => view_account_types(app),
        ActiveModal::AccountTypeForm(type_id) => {
            view_account_type_form(app, type_id.as_deref())
        }
        ActiveModal::LabelManager => view_label_manager(app),
        ActiveModal::LabelForm(_) => view_label_form(app),
        ActiveModal::CardMenu(card_id) => view_card_menu(app, card_id),
        ActiveModal::MoveCard(card_id) => view_move_card_modal(app, card_id),
        ActiveModal::BookmarkMenu(bm_id) => view_bookmark_menu(app, bm_id),
        ActiveModal::NoteMenu(note_id) => view_note_menu(app, note_id),
        ActiveModal::CommandPalette => view_command_palette(app),
        ActiveModal::TrelloImport => view_trello_import_modal(app),
    };

    let width = match &app.active_modal {
        ActiveModal::CardDetail(_) => Length::Fixed(960.0),
        ActiveModal::AccountForm(_) => Length::Fixed(720.0),
        ActiveModal::AccountTypes | ActiveModal::AccountTypeForm(_) => {
            Length::Fixed(520.0)
        }
        ActiveModal::LabelManager | ActiveModal::LabelForm(_) => Length::Fixed(520.0),
        ActiveModal::CardMenu(_)
        | ActiveModal::BookmarkMenu(_)
        | ActiveModal::NoteMenu(_) => Length::Fixed(360.0),
        ActiveModal::MoveCard(_) => Length::Fixed(400.0),
        _ => Length::Fixed(660.0),
    };

    // Backdrop là mouse_area để chặn mọi click/hover xuyên xuống board bên
    // dưới — trước đây container thường không capture event nên card vẫn
    // nhận click như thể nằm trên modal. Click vào vùng tối = đóng modal.
    let backdrop = mouse_area(
        container(text(" "))
            .width(Length::Fill)
            .height(Length::Fill)
            .style(theme::modal_backdrop),
    )
    .on_press(Message::CloseModal);

    // Lớp card tự chặn click trên phần đệm của nó để không đóng modal nhầm.
    let card = mouse_area(
        container(modal_body)
            .width(width)
            .max_height(700.0)
            .style(theme::modal_card),
    )
    .on_press(Message::ModalInteract);

    container(
        stack![
            backdrop,
            container(card)
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(Alignment::Center)
                .align_y(Alignment::Center),
        ]
        .width(Length::Fill)
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn modal_header<'a>(lang: Lang, title: String) -> Element<'a, Message> {
    row![
        text(title).size(18).color(theme::text_primary()),
        iced::widget::horizontal_space(),
        text(i18n::tr(lang, "⏎ save · esc close"))
            .size(11)
            .color(theme::text_muted()),
        button(crate::icons::x(14.0, theme::text_secondary()))
            .style(theme::ghost_button)
            .padding(7)
            .on_press(Message::CloseModal),
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .into()
}

fn view_card_detail<'a>(app: &'a BoardmarkApp, card_id: &'a str) -> Element<'a, Message> {
    let lang = app.lang();
    let Some(card) = app.data.cards.iter().find(|c| c.id == card_id) else {
        return column![
            text(i18n::tr(lang, "Card not found"))
                .size(16)
                .color(theme::text_primary()),
            button(text(i18n::tr(lang, "Close")).size(13).color(theme::text_secondary()))
                .style(theme::ghost_button)
                .on_press(Message::CloseModal),
        ]
        .padding(24)
        .into();
    };

    // Dropdown Project / Priority trên header card detail.
    let current_project = app
        .data
        .projects
        .iter()
        .find(|p| p.id == card.project_id);
    let has_project = current_project.is_some();
    let proj_label = current_project
        .map(|p| p.name.clone())
        .unwrap_or_else(|| i18n::tr(lang, "Project"));
    let proj_color = current_project
        .map(|p| theme::hex_to_color(&p.color))
        .unwrap_or_else(theme::text_muted);
    let project_dd_btn = button(
        row![
            container(text(" ").size(6))
                .width(Length::Fixed(9.0))
                .height(Length::Fixed(9.0))
                .style(theme::pill_badge(proj_color, proj_color)),
            text(proj_label).size(12).color(if has_project {
                theme::text_primary()
            } else {
                theme::text_muted()
            }),
            crate::icons::chevron_down(12.0, theme::text_muted()),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .style(theme::chip(
        app.card_dd_open == Some(CardDetailDropdown::Project),
    ))
    .padding([7, 12])
    .on_press(Message::ToggleCardDropdown(CardDetailDropdown::Project));

    let pri_color = theme::hex_to_color(card.priority.color_hex());
    let priority_dd_btn = button(
        row![
            container(text(" ").size(6))
                .width(Length::Fixed(9.0))
                .height(Length::Fixed(9.0))
                .style(theme::pill_badge(pri_color, pri_color)),
            text(i18n::tr(lang, card.priority.label()))
                .size(12)
                .color(theme::text_primary()),
            crate::icons::chevron_down(12.0, theme::text_muted()),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .style(theme::chip(
        app.card_dd_open == Some(CardDetailDropdown::Priority),
    ))
    .padding([7, 12])
    .on_press(Message::ToggleCardDropdown(CardDetailDropdown::Priority));

    let header = row![
        column![
            text(i18n::tr(lang, "Card details"))
                .size(18)
                .color(theme::text_primary()),
            text(&card.title).size(12).color(theme::text_muted()),
        ]
        .spacing(2),
        iced::widget::horizontal_space(),
        project_dd_btn,
        priority_dd_btn,
        button(
            row![
                crate::icons::check(13.0, if card.is_completed {
                    Color::WHITE
                } else {
                    theme::text_secondary()
                }),
                text(if card.is_completed {
                    i18n::tr(lang, "Done")
                } else {
                    i18n::tr(lang, "Mark done")
                })
                .size(12)
                .color(if card.is_completed {
                    Color::WHITE
                } else {
                    theme::text_secondary()
                }),
            ]
            .spacing(5)
            .align_y(Alignment::Center),
        )
        .style(if card.is_completed {
            theme::primary_button
        } else {
            theme::ghost_button
        })
        .padding([7, 12])
        .on_press(Message::ToggleCardCompleted(card.id.clone())),
        button(crate::icons::x(14.0, theme::text_secondary()))
            .style(theme::ghost_button)
            .padding(7)
            .on_press(Message::CloseModal),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let title_field = column![
        field_label(i18n::tr(lang, "Title")),
        styled_input(
            i18n::tr(lang, "Card title..."),
            &app.card_title_input,
            Message::CardTitleChanged,
        ),
    ]
    .spacing(6);

    let desc_field = column![
        field_label(i18n::tr(lang, "Description")),
        crate::views::markdown_view::editor(
            &app.card_desc_editor,
            &app.card_desc_md_items,
            Message::CardDescAction,
            Message::SetCardDescFormat,
            Message::SetCardDescPreview,
            app.card_desc_preview,
            lang,
            i18n::tr(lang, "Add a detailed description..."),
            iced::Length::Fixed(160.0),
            crate::views::markdown_view::FIELD_CARD_DESC,
        ),
    ]
    .spacing(6);

    let due_assignee = row![
        column![
            field_label(i18n::tr(lang, "Due date (YYYY-MM-DD)")),
            styled_input("2026-12-31", &app.card_due_input, Message::CardDueChanged),
        ]
        .spacing(6)
        .width(Length::Fill),
        column![
            field_label(i18n::tr(lang, "Assignee")),
            styled_input(
                i18n::tr(lang, "Name..."),
                &app.card_assignee_input,
                Message::CardAssigneeChanged,
            ),
        ]
        .spacing(6)
        .width(Length::Fill),
    ]
    .spacing(12);

    // Labels — nhãn động của board, do user quản lý qua Label Manager.
    let mut labels_row = row![].spacing(6);
    for l in app.board_labels() {
        let active = card.label_ids.iter().any(|id| *id == l.id);
        let lc = theme::hex_to_color(&l.color);
        labels_row = labels_row.push(
            button(
                row![
                    container(text(" ").size(4))
                        .width(Length::Fixed(7.0))
                        .height(Length::Fixed(7.0))
                        .style(theme::pill_badge(lc, lc)),
                    text(if active {
                        format!("✓ {}", i18n::tr(lang, &l.name))
                    } else {
                        i18n::tr(lang, &l.name)
                    })
                    .size(11),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .style(theme::chip(active))
            .padding([5, 9])
            .on_press(Message::ToggleCardLabel(l.id.clone())),
        );
    }

    // Checklist
    let mut checklist_col = column![field_label(i18n::tr(lang, "Checklist"))]
        .spacing(6)
        .width(Length::Fill);
    for item in app.data.checklists.iter().filter(|i| i.card_id == card.id) {
        checklist_col = checklist_col.push(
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
                .on_press(Message::ToggleChecklistItem(item.id.clone())),
                button(crate::icons::trash(13.0, theme::text_muted()))
                    .style(theme::ghost_button)
                    .padding(6)
                    .on_press(Message::DeleteChecklistItem(item.id.clone())),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        );
    }
    checklist_col = checklist_col.push(
        row![
            styled_input(
                i18n::tr(lang, "Add checklist item..."),
                &app.new_checklist_text,
                Message::NewChecklistTextChanged,
            )
            .on_submit(Message::AddChecklistItem),
            button(text(i18n::tr(lang, "Add")).size(12).color(theme::accent_text()))
                .style(theme::ghost_button)
                .padding([9, 13])
                .on_press(Message::AddChecklistItem),
        ]
        .spacing(8),
    );

    // Comments (right pane, Trello-style activity column)
    // Newest first: latest comment pins to the top, older ones flow downward.
    let mut card_comments: Vec<_> = app
        .data
        .comments
        .iter()
        .filter(|c| c.card_id == card.id)
        .collect();
    card_comments.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    let mut comment_items = column![field_label(i18n::tr(lang, "Comments"))].spacing(6);
    for cmt in card_comments {
        comment_items = comment_items.push(
            container(
                column![
                    row![
                        crate::avatar::avatar(&cmt.author_name, 22.0),
                        column![
                            text(&cmt.author_name).size(11).color(theme::accent_text()),
                            text(format_comment_time(cmt.created_at))
                                .size(10)
                                .color(theme::text_muted()),
                        ]
                        .spacing(1),
                    ]
                    .spacing(7)
                    .align_y(Alignment::Center),
                    text(&cmt.text).size(13).color(theme::text_primary()),
                ]
                .spacing(5),
            )
            .padding(11)
            .width(Length::Fill)
            .style(theme::glass_card),
        );
    }
    let comment_input = row![
        styled_input(
            i18n::tr(lang, "Write a comment..."),
            &app.new_comment_text,
            Message::NewCommentTextChanged,
        )
        .on_submit(Message::AddComment),
        button(text(i18n::tr(lang, "Send")).size(12).color(theme::accent_text()))
            .style(theme::ghost_button)
            .padding([9, 13])
            .on_press(Message::AddComment),
    ]
    .spacing(8);

    let footer = row![
        button(
            text(if card.archived {
                i18n::tr(lang, "Restore")
            } else {
                i18n::tr(lang, "Archive")
            })
            .size(12)
            .color(theme::text_secondary()),
        )
        .style(theme::ghost_button)
        .padding([9, 13])
        .on_press(Message::ArchiveCard(card.id.clone())),
        button(
            row![
                crate::icons::trash(13.0, Color::WHITE),
                text(i18n::tr(lang, "Delete card")).size(12).color(Color::WHITE),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .style(theme::danger_button)
        .padding([9, 14])
        .on_press(Message::DeleteCard(card.id.clone())),
        iced::widget::horizontal_space(),
        button(text(i18n::tr(lang, "Save changes")).size(13).color(Color::WHITE))
            .style(theme::primary_button)
            .padding([10, 18])
            .on_press(Message::SaveCardDetails),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    // Attachments (upload Catbox)
    let attachments_el = crate::views::attachments::view(
        app,
        &AttachmentTarget::Card(card_id.to_string()),
        &card.attachments,
    );

    // Trello-style two-pane layout: fields + checklist scroll on the left,
    // comments/activity live in a fixed right column with its own scroll.
    let left_pane = column![
        title_field,
        desc_field,
        due_assignee,
        column![
            field_label(i18n::tr(lang, "Labels")),
            labels_row.wrap(),
        ]
        .spacing(6)
        .width(Length::Fill),
        checklist_col,
        attachments_el,
    ]
    .spacing(16)
    .width(Length::Fill);

    let comments_pane = column![
        comment_input,
        scrollable(comment_items)
            .style(theme::scrollable)
            .width(Length::Fill)
            .height(Length::Fixed(480.0)),
    ]
    .spacing(10)
    .width(Length::Fixed(300.0));

    // Cover: ảnh attachment đầu tiên hiển thị full-width phía trên modal.
    let cover_el: Option<Element<'_, Message>> = card
        .attachments
        .first()
        .and_then(|a| match app.attachment_images.get(&a.url) {
            Some(crate::app::AttachmentImageState::Ready(handle)) => {
                Some(
                    iced::widget::image::Image::new(handle.clone())
                        .width(Length::Fill)
                        .height(Length::Fixed(180.0))
                        .content_fit(iced::ContentFit::Cover)
                        .into(),
                )
            }
            _ => None,
        });

    // Scrollable mặc định width = Shrink nên trước đây pane trái phình ra
    // và đè lên cột comments; ép Fill để nó chỉ chiếm phần còn lại của modal.
    let panes = row![
        scrollable(left_pane)
            .style(theme::scrollable)
            .width(Length::Fill)
            .height(Length::Fixed(520.0)),
        comments_pane,
    ]
    .spacing(24)
    .align_y(Alignment::Start)
    .width(Length::Fill);

    let mut body = column![header].spacing(16).padding(24);
    if app.card_dd_open.is_some() {
        body = body.push(card_dd_panel(app, card));
    }
    if let Some(cover) = cover_el {
        body = body.push(cover);
    }
    let body = body.push(panes).push(footer);

    body.into()
}

/// Panel dropdown Project/Priority ngay dưới header card detail — có ô search.
fn card_dd_panel<'a>(app: &'a BoardmarkApp, card: &'a BoardCard) -> Element<'a, Message> {
    let lang = app.lang();
    let q = app.card_dd_query.trim().to_lowercase();

    let check_trailing = |active: bool| -> Element<'a, Message> {
        if active {
            crate::icons::check(14.0, theme::accent_text()).into()
        } else {
            iced::widget::horizontal_space().into()
        }
    };
    let color_dot = |c: Color| -> Element<'a, Message> {
        container(text(" ").size(6))
            .width(Length::Fixed(9.0))
            .height(Length::Fixed(9.0))
            .style(theme::pill_badge(c, c))
            .into()
    };
    let no_results = || -> Element<'a, Message> {
        text(i18n::tr(lang, "No results"))
            .size(12)
            .color(theme::text_muted())
            .into()
    };

    let options: Element<'a, Message> = match app.card_dd_open {
        Some(CardDetailDropdown::Project) => {
            let mut col = column![].spacing(4);
            let mut any = false;
            let no_project_label = i18n::tr(lang, "No project");
            if q.is_empty() || no_project_label.to_lowercase().contains(&q) {
                any = true;
                col = col.push(
                    button(
                        row![
                            color_dot(theme::text_muted()),
                            text(no_project_label)
                                .size(13)
                                .color(theme::text_secondary()),
                            iced::widget::horizontal_space(),
                            check_trailing(card.project_id.is_empty()),
                        ]
                        .spacing(10)
                        .align_y(Alignment::Center),
                    )
                    .style(theme::ghost_button)
                    .width(Length::Fill)
                    .padding([8, 10])
                    .on_press(Message::CardProjectChanged(String::new())),
                );
            }
            for proj in app.data.projects.iter().filter(|p| !p.archived) {
                if !q.is_empty() && !proj.name.to_lowercase().contains(&q) {
                    continue;
                }
                any = true;
                let dot = theme::hex_to_color(&proj.color);
                col = col.push(
                    button(
                        row![
                            color_dot(dot),
                            text(&proj.name).size(13).color(theme::text_primary()),
                            iced::widget::horizontal_space(),
                            check_trailing(card.project_id == proj.id),
                        ]
                        .spacing(10)
                        .align_y(Alignment::Center),
                    )
                    .style(theme::ghost_button)
                    .width(Length::Fill)
                    .padding([8, 10])
                    .on_press(Message::CardProjectChanged(proj.id.clone())),
                );
            }
            if !any {
                col = col.push(no_results());
            }
            col.into()
        }
        Some(CardDetailDropdown::Priority) => {
            let mut col = column![].spacing(4);
            let mut any = false;
            for &p in CardPriority::all() {
                let label = i18n::tr(lang, p.label());
                if !q.is_empty() && !label.to_lowercase().contains(&q) {
                    continue;
                }
                any = true;
                let dot = theme::hex_to_color(p.color_hex());
                col = col.push(
                    button(
                        row![
                            color_dot(dot),
                            text(label).size(13).color(theme::text_primary()),
                            iced::widget::horizontal_space(),
                            check_trailing(card.priority == p),
                        ]
                        .spacing(10)
                        .align_y(Alignment::Center),
                    )
                    .style(theme::ghost_button)
                    .width(Length::Fill)
                    .padding([8, 10])
                    .on_press(Message::CardPriorityChanged(p)),
                );
            }
            if !any {
                col = col.push(no_results());
            }
            col.into()
        }
        None => text("").into(),
    };

    container(
        column![
            styled_input(
                i18n::tr(lang, "Search..."),
                &app.card_dd_query,
                Message::CardDropdownQueryChanged,
            ),
            scrollable(options)
                .style(theme::scrollable)
                .height(Length::Fixed(190.0)),
        ]
        .spacing(8),
    )
    .padding(10)
    .width(Length::Fill)
    .style(theme::glass_card)
    .into()
}

fn account_field<'a>(
    label: String,
    placeholder: String,
    value: &'a str,
    field: AccountField,
) -> Element<'a, Message> {
    column![
        field_label(label),
        styled_input(placeholder, value, move |v| {
            Message::AccountFieldChanged(field, v)
        }),
    ]
    .spacing(6)
    .width(Length::Fill)
    .into()
}

fn view_account_form<'a>(
    app: &'a BoardmarkApp,
    account_id: Option<&'a str>,
) -> Element<'a, Message> {
    let lang = app.lang();
    let title_str = if account_id.is_some() {
        i18n::tr(lang, "Edit account")
    } else {
        i18n::tr(lang, "New account")
    };
    let i = &app.account_inputs;

    let af = |label: &str, placeholder: &str, value: &'a str, field: AccountField| {
        account_field(
            i18n::tr(lang, label),
            i18n::tr(lang, placeholder),
            value,
            field,
        )
    };

    // Loại tài khoản — chips chọn từ danh sách user tự quản lý.
    let mut type_row = row![].spacing(6);
    for t in &app.data.account_types {
        let active = i.type_id == t.id;
        let col = theme::hex_to_color(&t.color);
        type_row = type_row.push(
            button(
                row![
                    container(text(" ").size(4))
                        .width(Length::Fixed(7.0))
                        .height(Length::Fixed(7.0))
                        .style(theme::pill_badge(col, col)),
                    text(&t.name).size(11),
                ]
                .spacing(5)
                .align_y(Alignment::Center),
            )
            .style(theme::chip(active))
            .padding([5, 10])
            .on_press(Message::AccountFieldChanged(
                AccountField::TypeId,
                t.id.clone(),
            )),
        );
    }

    let favorite_btn = button(
        row![
            crate::icons::pin(
                13.0,
                if i.favorite {
                    Color::WHITE
                } else {
                    theme::text_secondary()
                },
            ),
            text(i18n::tr(
                lang,
                if i.favorite { "Unfavorite" } else { "Favorite" },
            ))
            .size(12)
            .color(if i.favorite {
                Color::WHITE
            } else {
                theme::text_secondary()
            }),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .style(theme::chip(i.favorite))
    .padding([6, 11])
    .on_press(Message::AccountFavoriteToggled);

    let fields = column![
        column![
            field_label(i18n::tr(lang, "Basic")),
            row![
                af("Account name", "e.g. Gmail, Facebook...", &i.name, AccountField::Name),
                af("Username / email", "user@example.com", &i.username, AccountField::Username),
            ]
            .spacing(12),
            row![
                af("Login URL", "https://...", &i.url, AccountField::Url),
                af("App login", "App / extension / device...", &i.app, AccountField::App),
            ]
            .spacing(12),
            row![
                af("Password", "••••••••", &i.password, AccountField::Password),
                af("Password hint", "Hint to remember...", &i.password_hint, AccountField::PasswordHint),
            ]
            .spacing(12),
        ]
        .spacing(10),
        column![
            field_label(i18n::tr(lang, "Security questions")),
            row![
                af("Question 1", "e.g. First pet's name", &i.sec_q1, AccountField::SecQ1),
                af("Answer 1", "Answer...", &i.sec_a1, AccountField::SecA1),
            ]
            .spacing(12),
            row![
                af("Question 2", "e.g. City of birth", &i.sec_q2, AccountField::SecQ2),
                af("Answer 2", "Answer...", &i.sec_a2, AccountField::SecA2),
            ]
            .spacing(12),
            row![
                af("Question 3", "e.g. Mother's maiden name", &i.sec_q3, AccountField::SecQ3),
                af("Answer 3", "Answer...", &i.sec_a3, AccountField::SecA3),
            ]
            .spacing(12),
        ]
        .spacing(10),
        column![
            field_label(i18n::tr(lang, "Codes")),
            row![
                af("Backup codes", "code1, code2, ...", &i.backup_codes, AccountField::BackupCodes),
                af("Login code (2FA)", "TOTP secret or current code", &i.login_code, AccountField::LoginCode),
            ]
            .spacing(12),
        ]
        .spacing(10),
        column![
            field_label(i18n::tr(lang, "Notes")),
            crate::views::markdown_view::editor(
                &app.account_notes_editor,
                &app.account_notes_md_items,
                Message::AccountNotesAction,
                Message::SetAccountNotesFormat,
                Message::SetAccountNotesPreview,
                app.account_notes_preview,
                lang,
                i18n::tr(lang, "Extra notes..."),
                iced::Length::Fixed(140.0),
                crate::views::markdown_view::FIELD_ACCOUNT_NOTES,
            ),
        ]
        .spacing(6),
        crate::views::attachments::view(
            app,
            &AttachmentTarget::AccountForm(i.form_token.clone()),
            &i.attachments,
        ),
        column![field_label(i18n::tr(lang, "Type")), type_row.wrap()].spacing(8),
        favorite_btn,
    ]
    .spacing(18);

    let footer = if let Some(id) = account_id {
        row![
            button(
                row![
                    crate::icons::trash(13.0, Color::WHITE),
                    text(i18n::tr(lang, "Delete")).size(12).color(Color::WHITE),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .style(theme::danger_button)
            .padding([10, 14])
            .on_press(Message::DeleteAccount(id.to_string())),
            iced::widget::horizontal_space(),
            button(text(i18n::tr(lang, "Cancel")).size(13).color(theme::text_secondary()))
                .style(theme::ghost_button)
                .padding([10, 15])
                .on_press(Message::CloseModal),
            button(text(i18n::tr(lang, "Save changes")).size(13).color(Color::WHITE))
                .style(theme::primary_button)
                .padding([10, 18])
                .on_press(Message::SaveAccount),
        ]
        .spacing(10)
    } else {
        row![
            button(text(i18n::tr(lang, "Cancel")).size(13).color(theme::text_secondary()))
                .style(theme::ghost_button)
                .padding([10, 15])
                .on_press(Message::CloseModal),
            iced::widget::horizontal_space(),
            button(text(i18n::tr(lang, "Save account")).size(13).color(Color::WHITE))
                .style(theme::primary_button)
                .padding([10, 18])
                .on_press(Message::SaveAccount),
        ]
        .spacing(10)
    };

    column![
        modal_header(lang, title_str),
        scrollable(fields)
            .style(theme::scrollable)
            .height(Length::Fixed(460.0)),
        footer,
    ]
    .spacing(14)
    .padding(24)
    .into()
}

fn view_account_types<'a>(app: &'a BoardmarkApp) -> Element<'a, Message> {
    let lang = app.lang();

    let mut types: Vec<&crate::models::account::AccountType> =
        app.data.account_types.iter().collect();
    types.sort_by_key(|t| t.position);

    let mut list = column![].spacing(8);
    for t in types {
        let count = app
            .data
            .accounts
            .iter()
            .filter(|a| a.type_id == t.id && !a.archived)
            .count();
        let col = theme::hex_to_color(&t.color);
        let tid = t.id.clone();
        list = list.push(
            container(
                row![
                container(text(" ").size(4))
                    .width(Length::Fixed(10.0))
                    .height(Length::Fixed(10.0))
                    .style(theme::pill_badge(col, col)),
                text(&t.name).size(13).color(theme::text_primary()).width(Length::Fill),
                text(i18n::trf(lang, "{0} accounts", &[&count.to_string()]))
                    .size(11)
                    .color(theme::text_muted()),
                button(crate::icons::pencil(13.0, theme::text_muted()))
                    .style(theme::ghost_button)
                    .padding(6)
                    .on_press(Message::OpenModal(ActiveModal::AccountTypeForm(Some(
                        tid.clone(),
                    )))),
                button(crate::icons::trash(13.0, theme::danger()))
                    .style(theme::ghost_button)
                    .padding(6)
                    .on_press(Message::DeleteAccountType(tid.clone())),
                ]
                .spacing(10)
                .align_y(Alignment::Center)
                .padding([8, 12]),
            )
            .style(theme::glass_card),
        );
    }

    column![
        modal_header(lang, i18n::tr(lang, "Account types")),
        scrollable(list)
            .style(theme::scrollable)
            .height(Length::Fixed(320.0)),
        row![
            button(text(i18n::tr(lang, "Cancel")).size(13).color(theme::text_secondary()))
                .style(theme::ghost_button)
                .padding([10, 15])
                .on_press(Message::CloseModal),
            iced::widget::horizontal_space(),
            button(
                row![
                    crate::icons::plus(13.0, Color::WHITE),
                    text(i18n::tr(lang, "New type")).size(13).color(Color::WHITE),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .style(theme::primary_button)
            .padding([10, 16])
            .on_press(Message::OpenModal(ActiveModal::AccountTypeForm(None))),
        ]
        .spacing(10),
    ]
    .spacing(14)
    .padding(24)
    .into()
}

fn view_account_type_form<'a>(
    app: &'a BoardmarkApp,
    type_id: Option<&'a str>,
) -> Element<'a, Message> {
    let lang = app.lang();
    let title_str = if type_id.is_some() {
        i18n::tr(lang, "Edit account type")
    } else {
        i18n::tr(lang, "New account type")
    };
    let i = &app.account_type_inputs;

    let name_field = column![
        field_label(i18n::tr(lang, "Type name")),
        styled_input(
            i18n::tr(lang, "e.g. Bank, Work, Personal..."),
            &i.name,
            Message::AccountTypeNameChanged,
        ),
    ]
    .spacing(6)
    .width(Length::Fill);

    let mut color_row = row![].spacing(9);
    for &c in crate::models::account::ACCOUNT_TYPE_COLORS {
        let active = i.color == c;
        let col = theme::hex_to_color(c);
        color_row = color_row.push(
            button(text(if active { "✓" } else { " " }).size(12).color(Color::WHITE))
                .style(move |_t, _s| button::Style {
                    background: Some(iced::Background::Color(col)),
                    text_color: Color::WHITE,
                    border: iced::Border {
                        radius: 999.0.into(),
                        width: if active { 2.0 } else { 0.0 },
                        color: theme::accent(),
                    },
                    shadow: iced::Shadow::default(),
                })
                .width(Length::Fixed(30.0))
                .height(Length::Fixed(30.0))
                .on_press(Message::AccountTypeColorChanged(c.to_string())),
        );
    }

    let footer = row![
        button(text(i18n::tr(lang, "Cancel")).size(13).color(theme::text_secondary()))
            .style(theme::ghost_button)
            .padding([10, 15])
            .on_press(Message::CloseModal),
        iced::widget::horizontal_space(),
        button(text(i18n::tr(lang, "Save")).size(13).color(Color::WHITE))
            .style(theme::primary_button)
            .padding([10, 18])
            .on_press(Message::SaveAccountType),
    ]
    .spacing(10);

    column![
        modal_header(lang, title_str),
        name_field,
        column![field_label(i18n::tr(lang, "Color")), color_row.wrap()].spacing(8),
        footer,
    ]
    .spacing(14)
    .padding(24)
    .into()
}

fn view_label_manager(app: &BoardmarkApp) -> Element<'_, Message> {
    let lang = app.lang();

    let mut list = column![].spacing(8);
    for l in app.board_labels() {
        let count = app
            .data
            .cards
            .iter()
            .filter(|c| !c.archived && c.label_ids.iter().any(|id| *id == l.id))
            .count();
        let col = theme::hex_to_color(&l.color);
        let lid = l.id.clone();
        list = list.push(
            container(
                row![
                    container(text(" ").size(4))
                        .width(Length::Fixed(10.0))
                        .height(Length::Fixed(10.0))
                        .style(theme::pill_badge(col, col)),
                    text(&l.name).size(13).color(theme::text_primary()).width(Length::Fill),
                    text(i18n::trf(lang, "{0} cards", &[&count.to_string()]))
                        .size(11)
                        .color(theme::text_muted()),
                    button(crate::icons::pencil(13.0, theme::text_muted()))
                        .style(theme::ghost_button)
                        .padding(6)
                        .on_press(Message::EditLabel(lid.clone())),
                    button(crate::icons::trash(13.0, theme::danger()))
                        .style(theme::ghost_button)
                        .padding(6)
                        .on_press(Message::DeleteLabel(lid.clone())),
                ]
                .spacing(10)
                .align_y(Alignment::Center)
                .padding([8, 12]),
            )
            .style(theme::glass_card),
        );
    }
    if app.board_labels().is_empty() {
        list = list.push(
            text(i18n::tr(lang, "No labels yet."))
                .size(12)
                .color(theme::text_muted()),
        );
    }

    let mut color_row = row![].spacing(9);
    for &c in LABEL_COLORS {
        let active = app.label_color_input == c;
        let col = theme::hex_to_color(c);
        color_row = color_row.push(
            button(text(if active { "✓" } else { " " }).size(12).color(Color::WHITE))
                .style(move |_t, _s| button::Style {
                    background: Some(iced::Background::Color(col)),
                    text_color: Color::WHITE,
                    border: iced::Border {
                        radius: 999.0.into(),
                        width: if active { 2.0 } else { 0.0 },
                        color: theme::accent(),
                    },
                    shadow: iced::Shadow::default(),
                })
                .width(Length::Fixed(30.0))
                .height(Length::Fixed(30.0))
                .on_press(Message::NewLabelColorChanged(c.to_string())),
        );
    }

    let can_add = !app.label_name_input.trim().is_empty();
    let add_btn = button(
        row![
            crate::icons::plus(13.0, Color::WHITE),
            text(i18n::tr(lang, "Add label")).size(13).color(Color::WHITE),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .style(theme::primary_button)
    .padding([10, 16]);
    let add_btn = if can_add {
        add_btn.on_press(Message::AddLabel)
    } else {
        add_btn
    };

    column![
        modal_header(lang, i18n::tr(lang, "Manage tags")),
        scrollable(list)
            .style(theme::scrollable)
            .height(Length::Fixed(260.0)),
        column![
            field_label(i18n::tr(lang, "Tag name")),
            styled_input(
                i18n::tr(lang, "e.g. Design, Marketing..."),
                &app.label_name_input,
                Message::NewLabelNameChanged,
            )
            .on_submit(Message::AddLabel),
        ]
        .spacing(6),
        column![field_label(i18n::tr(lang, "Color")), color_row.wrap()].spacing(8),
        row![
            button(text(i18n::tr(lang, "Close")).size(13).color(theme::text_secondary()))
                .style(theme::ghost_button)
                .padding([10, 15])
                .on_press(Message::CloseModal),
            iced::widget::horizontal_space(),
            add_btn,
        ]
        .spacing(10),
    ]
    .spacing(14)
    .padding(24)
    .into()
}

fn view_label_form(app: &BoardmarkApp) -> Element<'_, Message> {
    let lang = app.lang();

    let mut color_row = row![].spacing(9);
    for &c in LABEL_COLORS {
        let active = app.label_color_input == c;
        let col = theme::hex_to_color(c);
        color_row = color_row.push(
            button(text(if active { "✓" } else { " " }).size(12).color(Color::WHITE))
                .style(move |_t, _s| button::Style {
                    background: Some(iced::Background::Color(col)),
                    text_color: Color::WHITE,
                    border: iced::Border {
                        radius: 999.0.into(),
                        width: if active { 2.0 } else { 0.0 },
                        color: theme::accent(),
                    },
                    shadow: iced::Shadow::default(),
                })
                .width(Length::Fixed(30.0))
                .height(Length::Fixed(30.0))
                .on_press(Message::NewLabelColorChanged(c.to_string())),
        );
    }

    let can_save = !app.label_name_input.trim().is_empty();
    let save_btn = button(text(i18n::tr(lang, "Save")).size(13).color(Color::WHITE))
        .style(theme::primary_button)
        .padding([10, 18]);
    let save_btn = if can_save {
        save_btn.on_press(Message::SaveLabel)
    } else {
        save_btn
    };

    column![
        modal_header(lang, i18n::tr(lang, "Edit label")),
        column![
            field_label(i18n::tr(lang, "Tag name")),
            styled_input(
                i18n::tr(lang, "e.g. Design, Marketing..."),
                &app.label_name_input,
                Message::NewLabelNameChanged,
            )
            .on_submit(Message::SaveLabel),
        ]
        .spacing(6),
        column![field_label(i18n::tr(lang, "Color")), color_row.wrap()].spacing(8),
        row![
            button(text(i18n::tr(lang, "Cancel")).size(13).color(theme::text_secondary()))
                .style(theme::ghost_button)
                .padding([10, 15])
                .on_press(Message::CloseModal),
            iced::widget::horizontal_space(),
            save_btn,
        ]
        .spacing(10),
    ]
    .spacing(14)
    .padding(24)
    .into()
}

fn view_board_modal(app: &BoardmarkApp) -> Element<'_, Message> {
    let lang = app.lang();
    let is_preset = BACKGROUND_PRESETS
        .iter()
        .any(|(_, _, _, v, _)| *v == app.board_bg_value);
    let custom_active = app.board_bg_type == BackgroundType::Image && !is_preset;
    let custom_label = if custom_active {
        std::path::Path::new(&app.board_bg_value)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| i18n::tr(lang, "Custom image"))
    } else {
        i18n::tr(lang, "Custom image…")
    };

    let mut bg_row = row![].spacing(8);
    for &(_id, label, bg_type, bg_val, _) in BACKGROUND_PRESETS {
        let active = app.board_bg_value == bg_val;
        bg_row = bg_row.push(
            button(text(i18n::tr(lang, label)).size(12))
                .style(theme::chip(active))
                .padding([7, 12])
                .on_press(Message::BoardBgSelected(bg_type, bg_val.to_string())),
        );
    }
    bg_row = bg_row.push(
        button(text(custom_label).size(12))
            .style(theme::chip(custom_active))
            .padding([7, 12])
            .on_press(Message::PickBoardBackground),
    );

    let body = column![
        modal_header(lang, i18n::tr(lang, "Board settings")),
        column![
            field_label(i18n::tr(lang, "Board name")),
            styled_input(
                i18n::tr(lang, "Board name..."),
                &app.board_title_input,
                Message::BoardTitleChanged,
            ),
        ]
        .spacing(6),
        column![
            field_label(i18n::tr(lang, "Board description")),
            crate::views::markdown_view::editor(
                &app.board_desc_editor,
                &app.board_desc_md_items,
                Message::BoardDescAction,
                Message::SetBoardDescFormat,
                Message::SetBoardDescPreview,
                app.board_desc_preview,
                lang,
                i18n::tr(lang, "Board description..."),
                iced::Length::Fixed(140.0),
                crate::views::markdown_view::FIELD_BOARD_DESC,
            ),
        ]
        .spacing(6),
        column![field_label(i18n::tr(lang, "Background")), bg_row.wrap()].spacing(8),
        row![
            button(text(i18n::tr(lang, "Cancel")).size(13).color(theme::text_secondary()))
                .style(theme::ghost_button)
                .padding([10, 15])
                .on_press(Message::CloseModal),
            iced::widget::horizontal_space(),
            button(text(i18n::tr(lang, "Save changes")).size(13).color(Color::WHITE))
                .style(theme::primary_button)
                .padding([10, 18])
                .on_press(Message::SaveBoard),
        ]
        .spacing(10),
    ]
    .spacing(16)
    .padding(24);

    body.into()
}

fn view_bookmark_modal<'a>(app: &'a BoardmarkApp, bm_id: Option<&'a str>) -> Element<'a, Message> {
    let lang = app.lang();
    let title_str = if bm_id.is_some() {
        i18n::tr(lang, "Edit bookmark")
    } else {
        i18n::tr(lang, "New bookmark")
    };

    let mut type_row = row![].spacing(6);
    for &t in BookmarkContentType::all() {
        let active = app.bm_type_input == t;
        type_row = type_row.push(
            button(text(i18n::tr(lang, t.label())).size(12))
                .style(theme::chip(active))
                .padding([6, 11])
                .on_press(Message::BmTypeChanged(t)),
        );
    }

    let mut col_row = row![
        button(text(i18n::tr(lang, "Unsorted")).size(12))
            .style(theme::chip(app.bm_collection_input.is_empty()))
            .padding([6, 11])
            .on_press(Message::BmCollectionChanged(String::new())),
    ]
    .spacing(6);
    for c in &app.data.collections {
        let active = app.bm_collection_input == c.id;
        col_row = col_row.push(
            button(text(&c.name).size(12))
                .style(theme::chip(active))
                .padding([6, 11])
                .on_press(Message::BmCollectionChanged(c.id.clone())),
        );
    }

    let mut content = column![
        modal_header(lang, title_str),
        styled_input(
            i18n::tr(lang, "URL (e.g. https://iced.rs)"),
            &app.bm_url_input,
            Message::BmUrlChanged,
        ),
        styled_input(
            i18n::tr(lang, "Title..."),
            &app.bm_title_input,
            Message::BmTitleChanged,
        ),
        styled_input(
            i18n::tr(lang, "Note / short description..."),
            &app.bm_excerpt_input,
            Message::BmExcerptChanged,
        ),
        styled_input(
            i18n::tr(lang, "Tags (comma separated, e.g. rust, ui)"),
            &app.bm_tags_input,
            Message::BmTagsChanged,
        ),
        column![field_label(i18n::tr(lang, "Content type")), type_row.wrap()].spacing(6),
        column![field_label(i18n::tr(lang, "Collection")), col_row.wrap()].spacing(6),
        crate::views::attachments::view(
            app,
            &AttachmentTarget::BookmarkForm(app.bm_form_token.clone()),
            &app.bm_attachments,
        ),
    ]
    .spacing(14);

    if let Some(err) = &app.bm_error {
        content = content.push(
            container(text(err).size(12).color(theme::danger()))
                .padding([9, 12])
                .width(Length::Fill)
                .style(theme::pill_badge(
                    Color::from_rgba8(244, 63, 94, 0.14),
                    theme::danger(),
                )),
        );
    }

    let footer = if let Some(id) = bm_id {
        row![
            button(
                row![
                    crate::icons::trash(13.0, Color::WHITE),
                    text(i18n::tr(lang, "Delete")).size(12).color(Color::WHITE),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .style(theme::danger_button)
            .padding([10, 14])
            .on_press(Message::DeleteBookmark(id.to_string())),
            iced::widget::horizontal_space(),
            button(text(i18n::tr(lang, "Cancel")).size(13).color(theme::text_secondary()))
                .style(theme::ghost_button)
                .padding([10, 15])
                .on_press(Message::CloseModal),
            button(text(i18n::tr(lang, "Save bookmark")).size(13).color(Color::WHITE))
                .style(theme::primary_button)
                .padding([10, 18])
                .on_press(Message::SaveBookmark),
        ]
        .spacing(10)
    } else {
        row![
            button(text(i18n::tr(lang, "Cancel")).size(13).color(theme::text_secondary()))
                .style(theme::ghost_button)
                .padding([10, 15])
                .on_press(Message::CloseModal),
            iced::widget::horizontal_space(),
            button(text(i18n::tr(lang, "Save bookmark")).size(13).color(Color::WHITE))
                .style(theme::primary_button)
                .padding([10, 18])
                .on_press(Message::SaveBookmark),
        ]
        .spacing(10)
    };

    content = content.push(footer);
    scrollable(content.padding(24))
        .style(theme::scrollable)
        .into()
}

fn view_collection_modal<'a>(app: &'a BoardmarkApp, col_id: Option<&'a str>) -> Element<'a, Message> {
    let lang = app.lang();
    let title_str = if col_id.is_some() {
        i18n::tr(lang, "Edit collection")
    } else {
        i18n::tr(lang, "New collection")
    };
    let mut color_row = row![].spacing(9);
    for &c in COLLECTION_COLORS {
        let active = app.col_color_input == c;
        let col = theme::hex_to_color(c);
        color_row = color_row.push(
            button(text(if active { "✓" } else { " " }).size(12).color(Color::WHITE))
                .style(move |_t, _s| button::Style {
                    background: Some(iced::Background::Color(col)),
                    text_color: Color::WHITE,
                    border: iced::Border {
                        radius: 999.0.into(),
                        width: if active { 2.0 } else { 0.0 },
                        color: theme::accent(),
                    },
                    shadow: iced::Shadow::default(),
                })
                .width(Length::Fixed(30.0))
                .height(Length::Fixed(30.0))
                .on_press(Message::ColColorChanged(c.to_string())),
        );
    }

    let footer = if let Some(id) = col_id {
        row![
            button(
                row![
                    crate::icons::trash(13.0, Color::WHITE),
                    text(i18n::tr(lang, "Delete")).size(12).color(Color::WHITE),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .style(theme::danger_button)
            .padding([10, 14])
            .on_press(Message::DeleteCollection(id.to_string())),
            iced::widget::horizontal_space(),
            button(text(i18n::tr(lang, "Cancel")).size(13).color(theme::text_secondary()))
                .style(theme::ghost_button)
                .padding([10, 15])
                .on_press(Message::CloseModal),
            button(text(i18n::tr(lang, "Save")).size(13).color(Color::WHITE))
                .style(theme::primary_button)
                .padding([10, 18])
                .on_press(Message::SaveCollection),
        ]
        .spacing(10)
    } else {
        row![
            button(text(i18n::tr(lang, "Cancel")).size(13).color(theme::text_secondary()))
                .style(theme::ghost_button)
                .padding([10, 15])
                .on_press(Message::CloseModal),
            iced::widget::horizontal_space(),
            button(text(i18n::tr(lang, "Create collection")).size(13).color(Color::WHITE))
                .style(theme::primary_button)
                .padding([10, 18])
                .on_press(Message::SaveCollection),
        ]
        .spacing(10)
    };

    column![
        modal_header(lang, title_str),
        column![
            field_label(i18n::tr(lang, "Collection name")),
            styled_input(
                i18n::tr(lang, "Collection name..."),
                &app.col_name_input,
                Message::ColNameChanged,
            ),
        ]
        .spacing(6),
        column![field_label(i18n::tr(lang, "Color")), color_row.wrap()].spacing(8),
        footer,
    ]
    .spacing(16)
    .padding(24)
    .into()
}

fn view_project_modal<'a>(app: &'a BoardmarkApp, proj_id: Option<&'a str>) -> Element<'a, Message> {
    let lang = app.lang();
    let title_str = if proj_id.is_some() {
        i18n::tr(lang, "Edit project")
    } else {
        i18n::tr(lang, "New project")
    };
    let mut color_row = row![].spacing(9);
    for &c in PROJECT_COLORS {
        let active = app.project_color_input == c;
        let col = theme::hex_to_color(c);
        color_row = color_row.push(
            button(text(if active { "✓" } else { " " }).size(12).color(Color::WHITE))
                .style(move |_t, _s| button::Style {
                    background: Some(iced::Background::Color(col)),
                    text_color: Color::WHITE,
                    border: iced::Border {
                        radius: 999.0.into(),
                        width: if active { 2.0 } else { 0.0 },
                        color: theme::accent(),
                    },
                    shadow: iced::Shadow::default(),
                })
                .width(Length::Fixed(30.0))
                .height(Length::Fixed(30.0))
                .on_press(Message::ProjectColorChanged(c.to_string())),
        );
    }

    let footer = if let Some(id) = proj_id {
        row![
            button(
                row![
                    crate::icons::trash(13.0, Color::WHITE),
                    text(i18n::tr(lang, "Delete")).size(12).color(Color::WHITE),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .style(theme::danger_button)
            .padding([10, 14])
            .on_press(Message::DeleteProject(id.to_string())),
            iced::widget::horizontal_space(),
            button(text(i18n::tr(lang, "Cancel")).size(13).color(theme::text_secondary()))
                .style(theme::ghost_button)
                .padding([10, 15])
                .on_press(Message::CloseModal),
            button(text(i18n::tr(lang, "Save")).size(13).color(Color::WHITE))
                .style(theme::primary_button)
                .padding([10, 18])
                .on_press(Message::SaveProject),
        ]
        .spacing(10)
    } else {
        row![
            button(text(i18n::tr(lang, "Cancel")).size(13).color(theme::text_secondary()))
                .style(theme::ghost_button)
                .padding([10, 15])
                .on_press(Message::CloseModal),
            iced::widget::horizontal_space(),
            button(text(i18n::tr(lang, "New project")).size(13).color(Color::WHITE))
                .style(theme::primary_button)
                .padding([10, 18])
                .on_press(Message::SaveProject),
        ]
        .spacing(10)
    };

    column![
        modal_header(lang, title_str),
        column![
            field_label(i18n::tr(lang, "Project name")),
            styled_input(
                i18n::tr(lang, "Project name..."),
                &app.project_name_input,
                Message::ProjectNameChanged,
            ),
        ]
        .spacing(6),
        column![
            field_label(i18n::tr(lang, "Description")),
            crate::views::markdown_view::editor(
                &app.project_desc_editor,
                &app.project_desc_md_items,
                Message::ProjectDescAction,
                Message::SetProjectDescFormat,
                Message::SetProjectDescPreview,
                app.project_desc_preview,
                lang,
                i18n::tr(lang, "Project description..."),
                iced::Length::Fixed(140.0),
                crate::views::markdown_view::FIELD_PROJECT_DESC,
            ),
        ]
        .spacing(6),
        column![
            field_label(i18n::tr(lang, "Tags")),
            styled_input(
                i18n::tr(lang, "Tags (comma separated, e.g. personal, company)"),
                &app.project_tags_input,
                Message::ProjectTagsChanged,
            ),
        ]
        .spacing(6),
        column![field_label(i18n::tr(lang, "Color")), color_row.wrap()].spacing(8),
        footer,
    ]
    .spacing(16)
    .padding(24)
    .into()
}

fn view_list_form<'a>(app: &'a BoardmarkApp, list_id: &'a str) -> Element<'a, Message> {
    let lang = app.lang();
    let Some(list) = app.data.lists.iter().find(|l| l.id == list_id) else {
        return container(
            text(i18n::tr(lang, "List not found"))
                .size(14)
                .color(theme::text_secondary()),
        )
        .padding(24)
        .into();
    };
    let archived = list.archived;
    let id = list.id.clone();

    column![
        modal_header(lang, i18n::tr(lang, "Edit list")),
        column![
            field_label(i18n::tr(lang, "List name")),
            styled_input(
                i18n::tr(lang, "List name..."),
                &app.list_title_input,
                Message::ListTitleChanged,
            ),
        ]
        .spacing(6),
        column![
            field_label(i18n::tr(lang, "WIP limit (0 = no limit)")),
            styled_input("5", &app.list_wip_input, Message::ListWipChanged),
        ]
        .spacing(6),
        row![
            button(
                text(i18n::tr(lang, if archived { "Restore" } else { "Archive" }))
                    .size(12)
                    .color(theme::text_secondary()),
            )
            .style(theme::ghost_button)
            .padding([9, 13])
            .on_press(Message::ArchiveList(id.clone())),
            button(
                row![
                    crate::icons::trash(13.0, Color::WHITE),
                    text(i18n::tr(lang, "Delete list")).size(12).color(Color::WHITE),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .style(theme::danger_button)
            .padding([9, 14])
            .on_press(Message::DeleteList(id.clone())),
            iced::widget::horizontal_space(),
            button(text(i18n::tr(lang, "Cancel")).size(13).color(theme::text_secondary()))
                .style(theme::ghost_button)
                .padding([10, 15])
                .on_press(Message::CloseModal),
            button(text(i18n::tr(lang, "Save changes")).size(13).color(Color::WHITE))
                .style(theme::primary_button)
                .padding([10, 18])
                .on_press(Message::SaveList),
        ]
        .spacing(10),
    ]
    .spacing(16)
    .padding(24)
    .into()
}

fn contact_field<'a>(
    label: String,
    placeholder: String,
    value: &'a str,
    field: ContactField,
) -> Element<'a, Message> {
    column![
        field_label(label),
        styled_input(placeholder, value, move |v| {
            Message::ContactFieldChanged(field, v)
        }),
    ]
    .spacing(6)
    .width(Length::Fill)
    .into()
}

fn view_contact_form<'a>(app: &'a BoardmarkApp, contact_id: Option<&'a str>) -> Element<'a, Message> {
    let lang = app.lang();
    let title_str = if contact_id.is_some() {
        i18n::tr(lang, "Edit contact")
    } else {
        i18n::tr(lang, "New contact")
    };
    let i = &app.contact_inputs;

    let name_field = contact_field(
        i18n::tr(lang, "Full name"),
        i18n::tr(lang, "Full name..."),
        &i.name,
        ContactField::Name,
    );
    let nickname_field = contact_field(
        i18n::tr(lang, "Nickname"),
        i18n::tr(lang, "Nickname..."),
        &i.nickname,
        ContactField::Nickname,
    );
    let company_field = contact_field(
        i18n::tr(lang, "Company"),
        i18n::tr(lang, "Company..."),
        &i.company,
        ContactField::Company,
    );
    let address_field = contact_field(
        i18n::tr(lang, "Address"),
        i18n::tr(lang, "Address..."),
        &i.address,
        ContactField::Address,
    );
    let phone_field = contact_field(
        i18n::tr(lang, "Phone"),
        i18n::tr(lang, "Phone number..."),
        &i.phone,
        ContactField::Phone,
    );
    let facebook_field = contact_field(
        i18n::tr(lang, "Facebook"),
        i18n::tr(lang, "Facebook username or URL..."),
        &i.facebook,
        ContactField::Facebook,
    );
    let telegram_field = contact_field(
        i18n::tr(lang, "Telegram"),
        i18n::tr(lang, "@username..."),
        &i.telegram,
        ContactField::Telegram,
    );
    let zalo_field = contact_field(
        i18n::tr(lang, "Zalo"),
        i18n::tr(lang, "Phone or @username..."),
        &i.zalo,
        ContactField::Zalo,
    );
    let whatsapp_field = contact_field(
        i18n::tr(lang, "WhatsApp"),
        i18n::tr(lang, "Phone number..."),
        &i.whatsapp,
        ContactField::Whatsapp,
    );
    let instagram_field = contact_field(
        i18n::tr(lang, "Instagram"),
        i18n::tr(lang, "@username..."),
        &i.instagram,
        ContactField::Instagram,
    );
    let twitter_field = contact_field(
        i18n::tr(lang, "Twitter / X"),
        i18n::tr(lang, "@username..."),
        &i.twitter,
        ContactField::Twitter,
    );

    let mut group_row = row![].spacing(6);
    for &(key, label_key) in CONTACT_GROUPS {
        let active = i.group == key;
        group_row = group_row.push(
            button(text(i18n::tr(lang, label_key)).size(12))
                .style(theme::chip(active))
                .padding([6, 11])
                .on_press(Message::ContactFieldChanged(
                    ContactField::Group,
                    key.to_string(),
                )),
        );
    }

    let favorite_btn = button(
        row![
            crate::icons::pin(
                13.0,
                if i.favorite {
                    Color::WHITE
                } else {
                    theme::text_secondary()
                },
            ),
            text(i18n::tr(
                lang,
                if i.favorite { "Unfavorite" } else { "Favorite" },
            ))
            .size(12)
            .color(if i.favorite {
                Color::WHITE
            } else {
                theme::text_secondary()
            }),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .style(theme::chip(i.favorite))
    .padding([6, 11])
    .on_press(Message::ContactFavoriteToggled);

    let mut color_row = row![].spacing(9);
    for &c in CONTACT_COLORS {
        let active = i.color == c;
        let col = theme::hex_to_color(c);
        color_row = color_row.push(
            button(text(if active { "✓" } else { " " }).size(12).color(Color::WHITE))
                .style(move |_t, _s| button::Style {
                    background: Some(iced::Background::Color(col)),
                    text_color: Color::WHITE,
                    border: iced::Border {
                        radius: 999.0.into(),
                        width: if active { 2.0 } else { 0.0 },
                        color: theme::accent(),
                    },
                    shadow: iced::Shadow::default(),
                })
                .width(Length::Fixed(30.0))
                .height(Length::Fixed(30.0))
                .on_press(Message::ContactFieldChanged(
                    ContactField::Color,
                    c.to_string(),
                )),
        );
    }

    let footer = if let Some(id) = contact_id {
        row![
            button(
                row![
                    crate::icons::trash(13.0, Color::WHITE),
                    text(i18n::tr(lang, "Delete")).size(12).color(Color::WHITE),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .style(theme::danger_button)
            .padding([10, 14])
            .on_press(Message::DeleteContact(id.to_string())),
            iced::widget::horizontal_space(),
            button(text(i18n::tr(lang, "Cancel")).size(13).color(theme::text_secondary()))
                .style(theme::ghost_button)
                .padding([10, 15])
                .on_press(Message::CloseModal),
            button(text(i18n::tr(lang, "Save changes")).size(13).color(Color::WHITE))
                .style(theme::primary_button)
                .padding([10, 18])
                .on_press(Message::SaveContact),
        ]
        .spacing(10)
    } else {
        row![
            button(text(i18n::tr(lang, "Cancel")).size(13).color(theme::text_secondary()))
                .style(theme::ghost_button)
                .padding([10, 15])
                .on_press(Message::CloseModal),
            iced::widget::horizontal_space(),
            button(text(i18n::tr(lang, "Save contact")).size(13).color(Color::WHITE))
                .style(theme::primary_button)
                .padding([10, 18])
                .on_press(Message::SaveContact),
        ]
        .spacing(10)
    };

    column![
        modal_header(lang, title_str),
        row![name_field, nickname_field].spacing(12),
        row![company_field, address_field].spacing(12),
        row![phone_field, facebook_field].spacing(12),
        row![telegram_field, zalo_field].spacing(12),
        row![whatsapp_field, instagram_field].spacing(12),
        twitter_field,
        column![field_label(i18n::tr(lang, "Group")), group_row.wrap()].spacing(8),
        favorite_btn,
        column![field_label(i18n::tr(lang, "Color")), color_row.wrap()].spacing(8),
        crate::views::attachments::view(
            app,
            &AttachmentTarget::ContactForm(i.form_token.clone()),
            &i.attachments,
        ),
        footer,
    ]
    .spacing(14)
    .padding(24)
    .into()
}

fn view_archived_modal(app: &BoardmarkApp) -> Element<'_, Message> {
    let lang = app.lang();
    let mut cards: Vec<_> = app
        .data
        .cards
        .iter()
        .filter(|c| c.archived && c.board_id == app.active_board_id)
        .collect();
    cards.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));

    let mut lists: Vec<_> = app
        .data
        .lists
        .iter()
        .filter(|l| l.board_id == app.active_board_id && l.archived)
        .collect();
    lists.sort_by_key(|l| l.position);

    let is_empty = cards.is_empty() && lists.is_empty();

    let list_name = |list_id: &str| -> String {
        app.data
            .lists
            .iter()
            .find(|l| l.id == list_id)
            .map(|l| l.title.clone())
            .unwrap_or_default()
    };

    let mut list_col = column![].spacing(8);
    for card in cards {
        list_col = list_col.push(
            container(
                row![
                    column![
                        text(&card.title).size(13).color(theme::text_primary()),
                        text(list_name(&card.list_id))
                            .size(11)
                            .color(theme::text_muted()),
                    ]
                    .spacing(2)
                    .width(Length::Fill),
                    button(
                        text(i18n::tr(lang, "Restore"))
                            .size(12)
                            .color(theme::accent_text()),
                    )
                    .style(theme::ghost_button)
                    .padding([7, 12])
                    .on_press(Message::ArchiveCard(card.id.clone())),
                    button(crate::icons::trash(13.0, theme::danger()))
                        .style(theme::ghost_button)
                        .padding(8)
                        .on_press(Message::DeleteCard(card.id.clone())),
                ]
                .spacing(8)
                .align_y(Alignment::Center)
                .padding([10, 12])
                .width(Length::Fill),
            )
            .style(theme::glass_card),
        );
    }

    if !lists.is_empty() {
        list_col = list_col.push(
            container(
                text(i18n::tr(lang, "Archived lists"))
                    .size(12)
                    .color(theme::text_muted()),
            )
            .padding([6.0, 2.0]),
        );
        for list in lists {
            list_col = list_col.push(
                container(
                    row![
                        column![
                            text(&list.title).size(13).color(theme::text_primary()),
                            text(i18n::trf(
                                lang,
                                "{0} cards",
                                &[&app
                                    .data
                                    .cards
                                    .iter()
                                    .filter(|c| c.list_id == list.id)
                                    .count()
                                    .to_string()],
                            ))
                            .size(11)
                            .color(theme::text_muted()),
                        ]
                        .spacing(2)
                        .width(Length::Fill),
                        button(
                            text(i18n::tr(lang, "Restore"))
                                .size(12)
                                .color(theme::accent_text()),
                        )
                        .style(theme::ghost_button)
                        .padding([7, 12])
                        .on_press(Message::ArchiveList(list.id.clone())),
                        button(crate::icons::trash(13.0, theme::danger()))
                            .style(theme::ghost_button)
                            .padding(8)
                            .on_press(Message::DeleteList(list.id.clone())),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center)
                    .padding([10, 12])
                    .width(Length::Fill),
                )
                .style(theme::glass_card),
            );
        }
    }

    let body: Element<'_, Message> = if is_empty {
        container(
            column![
                crate::icons::archive(28.0, theme::text_muted()),
                text(i18n::tr(lang, "No archived items."))
                    .size(14)
                    .color(theme::text_secondary()),
            ]
            .spacing(10)
            .align_x(Alignment::Center),
        )
        .padding(40)
        .width(Length::Fill)
        .style(theme::empty_state)
        .into()
    } else {
        scrollable(list_col)
            .style(theme::scrollable)
            .height(Length::Fixed(380.0))
            .into()
    };

    column![
        modal_header(lang, i18n::tr(lang, "Archived")),
        body,
    ]
    .spacing(16)
    .padding(24)
    .into()
}

fn truncate_title(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    format!("{}…", s.chars().take(max.saturating_sub(1)).collect::<String>())
}

/// Slim header for context menus: truncated title + close button only
/// (no keyboard hint — menus have no submit action).
fn menu_header<'a>(title: String) -> Element<'a, Message> {
    row![
        text(truncate_title(&title, 36))
            .size(15)
            .color(theme::text_primary()),
        iced::widget::horizontal_space(),
        button(crate::icons::x(14.0, theme::text_secondary()))
            .style(theme::ghost_button)
            .padding(7)
            .on_press(Message::CloseModal),
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .into()
}

fn menu_item<'a>(
    icon: iced::widget::svg::Svg<'static>,
    label: String,
    danger: bool,
    msg: Message,
) -> Element<'a, Message> {
    let color = if danger {
        theme::danger()
    } else {
        theme::text_primary()
    };
    button(
        row![icon, text(label).size(13).color(color)]
            .spacing(10)
            .align_y(Alignment::Center),
    )
    .style(theme::ghost_button)
    .width(Length::Fill)
    .padding([9, 12])
    .on_press(msg)
    .into()
}

fn view_card_menu<'a>(app: &'a BoardmarkApp, card_id: &'a str) -> Element<'a, Message> {
    let lang = app.lang();
    let Some(card) = app.data.cards.iter().find(|c| c.id == card_id) else {
        return container(
            text(i18n::tr(lang, "Card not found"))
                .size(14)
                .color(theme::text_secondary()),
        )
        .padding(24)
        .into();
    };
    let title = card.title.clone();
    let is_completed = card.is_completed;
    let archived = card.archived;
    let id = card.id.clone();

    column![
        menu_header(title),
        column![
            menu_item(
                crate::icons::kanban(15.0, theme::accent_text()),
                i18n::tr(lang, "Open details"),
                false,
                Message::OpenCardDetail(id.clone()),
            ),
            menu_item(
                crate::icons::kanban(15.0, theme::text_secondary()),
                i18n::tr(lang, "Move to list"),
                false,
                Message::OpenModal(ActiveModal::MoveCard(id.clone())),
            ),
            menu_item(
                crate::icons::check(15.0, theme::text_secondary()),
                i18n::tr(
                    lang,
                    if is_completed { "Reopen" } else { "Mark done" },
                ),
                false,
                Message::ToggleCardCompleted(id.clone()),
            ),
            menu_item(
                crate::icons::archive(15.0, theme::text_secondary()),
                i18n::tr(lang, if archived { "Restore" } else { "Archive" }),
                false,
                Message::ArchiveCard(id.clone()),
            ),
            menu_item(
                crate::icons::trash(15.0, theme::danger()),
                i18n::tr(lang, "Delete card"),
                true,
                Message::DeleteCard(id.clone()),
            ),
        ]
        .spacing(4),
    ]
    .spacing(12)
    .padding(20)
    .into()
}

/// Modal "Move card": chọn cột đích từ context menu của card.
fn view_move_card_modal<'a>(app: &'a BoardmarkApp, card_id: &'a str) -> Element<'a, Message> {
    let lang = app.lang();
    let Some(card) = app.data.cards.iter().find(|c| c.id == card_id) else {
        return container(
            text(i18n::tr(lang, "Card not found"))
                .size(14)
                .color(theme::text_secondary()),
        )
        .padding(24)
        .into();
    };
    let card_title = card.title.clone();
    let board_id = card.board_id.clone();
    let current_list = card.list_id.clone();
    let cid = card.id.clone();

    let mut list_col = column![].spacing(6);
    for list in app
        .data
        .lists
        .iter()
        .filter(|l| l.board_id == board_id && !l.archived)
    {
        let active = list.id == current_list;
        let count = app
            .data
            .cards
            .iter()
            .filter(|c| c.list_id == list.id && !c.archived)
            .count();
        let count_str = count.to_string();
        let trailing: Element<'a, Message> = if active {
            crate::icons::check(15.0, theme::accent_text()).into()
        } else {
            iced::widget::horizontal_space().into()
        };
        list_col = list_col.push(
            button(
                row![
                    crate::icons::kanban(
                        15.0,
                        if active {
                            theme::accent_text()
                        } else {
                            theme::text_secondary()
                        },
                    ),
                    column![
                        text(&list.title).size(13).color(theme::text_primary()),
                        text(i18n::trf(lang, "{0} cards", &[&count_str]))
                            .size(11)
                            .color(theme::text_muted()),
                    ]
                    .spacing(1),
                    iced::widget::horizontal_space(),
                    trailing,
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            )
                .style(theme::ghost_button)
                .width(Length::Fill)
                .padding([10, 12])
                .on_press(Message::MoveCardToList(cid.clone(), list.id.clone())),
        );
    }

    column![
        modal_header(lang, i18n::tr(lang, "Move card")),
        text(card_title).size(12).color(theme::text_muted()),
        list_col,
    ]
    .spacing(12)
    .padding(20)
    .into()
}

fn view_bookmark_menu<'a>(app: &'a BoardmarkApp, bm_id: &'a str) -> Element<'a, Message> {
    let lang = app.lang();
    let Some(bm) = app.data.bookmarks.iter().find(|b| b.id == bm_id) else {
        return container(
            text(i18n::tr(lang, "Not found"))
                .size(14)
                .color(theme::text_secondary()),
        )
        .padding(24)
        .into();
    };
    let title = bm.title.clone();
    let url = bm.url.clone();
    let id = bm.id.clone();
    let favorite = bm.favorite;
    let archived = bm.archived;

    column![
        menu_header(title),
        column![
            menu_item(
                crate::icons::external(15.0, theme::accent_text()),
                i18n::tr(lang, "Open link"),
                false,
                Message::OpenBookmarkUrl(url),
            ),
            menu_item(
                crate::icons::bookmark(15.0, theme::text_secondary()),
                i18n::tr(lang, "Edit"),
                false,
                Message::OpenModal(ActiveModal::BookmarkForm(Some(id.clone()))),
            ),
            menu_item(
                crate::icons::star(15.0, theme::text_secondary()),
                i18n::tr(lang, if favorite { "Unfavorite" } else { "Favorite" }),
                false,
                Message::ToggleBookmarkFavorite(id.clone()),
            ),
            menu_item(
                crate::icons::archive(15.0, theme::text_secondary()),
                i18n::tr(lang, if archived { "Restore" } else { "Archive" }),
                false,
                Message::ToggleBookmarkArchive(id.clone()),
            ),
            menu_item(
                crate::icons::trash(15.0, theme::danger()),
                i18n::tr(lang, "Delete"),
                true,
                Message::DeleteBookmark(id.clone()),
            ),
        ]
        .spacing(4),
    ]
    .spacing(12)
    .padding(20)
    .into()
}

fn view_note_menu<'a>(app: &'a BoardmarkApp, note_id: &'a str) -> Element<'a, Message> {
    let lang = app.lang();
    let Some(note) = app.data.notes.iter().find(|n| n.id == note_id) else {
        return container(
            text(i18n::tr(lang, "Not found"))
                .size(14)
                .color(theme::text_secondary()),
        )
        .padding(24)
        .into();
    };
    let title = if note.title.trim().is_empty() {
        i18n::tr(lang, "Untitled note")
    } else {
        note.title.clone()
    };
    let id = note.id.clone();
    let pinned = note.pinned;

    column![
        menu_header(title),
        column![
            menu_item(
                crate::icons::note(15.0, theme::accent_text()),
                i18n::tr(lang, "Open"),
                false,
                Message::SelectNote(id.clone()),
            ),
            menu_item(
                crate::icons::pin(15.0, theme::text_secondary()),
                i18n::tr(lang, if pinned { "Unpin" } else { "Pin" }),
                false,
                Message::ToggleNotePin(id.clone()),
            ),
            menu_item(
                crate::icons::trash(15.0, theme::danger()),
                i18n::tr(lang, "Delete note"),
                true,
                Message::DeleteNote(id.clone()),
            ),
        ]
        .spacing(4),
    ]
    .spacing(12)
    .padding(20)
    .into()
}

fn view_command_palette<'a>(app: &'a BoardmarkApp) -> Element<'a, Message> {
    let lang = app.lang();
    let q = app.command_query.trim();
    let search_hits = if q.is_empty() {
        None
    } else {
        Some(app.search_engine.search(q))
    };
    let mut results = column![].spacing(6);

    for card in app.data.cards.iter().filter(|c| !c.archived) {
        if search_hits
            .as_ref()
            .map(|r| r.cards.contains(&card.id))
            .unwrap_or(true)
        {
            results = results.push(
                button(
                    row![
                        crate::icons::kanban(14.0, theme::accent_text()),
                        text(i18n::trf(lang, "Card: {0}", &[&card.title]))
                            .size(13)
                            .color(theme::text_primary()),
                    ]
                    .spacing(9)
                    .align_y(Alignment::Center),
                )
                .style(theme::ghost_button)
                .width(Length::Fill)
                .padding([9, 12])
                .on_press(Message::OpenCardDetail(card.id.clone())),
            );
        }
    }

    for bm in app.data.bookmarks.iter().filter(|b| !b.archived) {
        if search_hits
            .as_ref()
            .map(|r| r.bookmarks.contains(&bm.id))
            .unwrap_or(true)
        {
            results = results.push(
                button(
                    row![
                        crate::icons::bookmark(14.0, theme::accent_text()),
                        text(i18n::trf(
                            lang,
                            "Bookmark: {0} ({1})",
                            &[&bm.title, &bm.domain],
                        ))
                        .size(13)
                        .color(theme::text_primary()),
                    ]
                    .spacing(9)
                    .align_y(Alignment::Center),
                )
                .style(theme::ghost_button)
                .width(Length::Fill)
                .padding([9, 12])
                .on_press(Message::OpenBookmarkUrl(bm.url.clone())),
            );
        }
    }

    for note in app.data.notes.iter().filter(|n| !n.archived) {
        if search_hits
            .as_ref()
            .map(|r| r.notes.contains(&note.id))
            .unwrap_or(true)
        {
            results = results.push(
                button(
                    row![
                        crate::icons::note(14.0, theme::accent_text()),
                        text(i18n::trf(lang, "Note: {0}", &[&note.title]))
                            .size(13)
                            .color(theme::text_primary()),
                    ]
                    .spacing(9)
                    .align_y(Alignment::Center),
                )
                .style(theme::ghost_button)
                .width(Length::Fill)
                .padding([9, 12])
                .on_press(Message::SelectNote(note.id.clone())),
            );
        }
    }

    for project in app.data.projects.iter().filter(|p| !p.archived) {
        if search_hits
            .as_ref()
            .map(|r| r.projects.contains(&project.id))
            .unwrap_or(true)
        {
            results = results.push(
                button(
                    row![
                        crate::icons::folder(14.0, theme::accent_text()),
                        text(i18n::trf(lang, "Project: {0}", &[&project.name]))
                            .size(13)
                            .color(theme::text_primary()),
                    ]
                    .spacing(9)
                    .align_y(Alignment::Center),
                )
                .style(theme::ghost_button)
                .width(Length::Fill)
                .padding([9, 12])
                .on_press(Message::OpenModal(ActiveModal::ProjectForm(Some(
                    project.id.clone(),
                )))),
            );
        }
    }

    for contact in app.data.contacts.iter().filter(|c| !c.archived) {
        if search_hits
            .as_ref()
            .map(|r| r.contacts.contains(&contact.id))
            .unwrap_or(true)
        {
            results = results.push(
                button(
                    row![
                        crate::icons::users(14.0, theme::accent_text()),
                        text(i18n::trf(lang, "Contact: {0}", &[&contact.name]))
                            .size(13)
                            .color(theme::text_primary()),
                    ]
                    .spacing(9)
                    .align_y(Alignment::Center),
                )
                .style(theme::ghost_button)
                .width(Length::Fill)
                .padding([9, 12])
                .on_press(Message::OpenModal(ActiveModal::ContactForm(Some(
                    contact.id.clone(),
                )))),
            );
        }
    }

    for account in app.data.accounts.iter().filter(|a| !a.archived) {
        if search_hits
            .as_ref()
            .map(|r| r.accounts.contains(&account.id))
            .unwrap_or(true)
        {
            results = results.push(
                button(
                    row![
                        crate::icons::key(14.0, theme::accent_text()),
                        text(i18n::trf(lang, "Account: {0}", &[&account.name]))
                            .size(13)
                            .color(theme::text_primary()),
                    ]
                    .spacing(9)
                    .align_y(Alignment::Center),
                )
                .style(theme::ghost_button)
                .width(Length::Fill)
                .padding([9, 12])
                .on_press(Message::OpenModal(ActiveModal::AccountForm(Some(
                    account.id.clone(),
                )))),
            );
        }
    }

    column![
        modal_header(lang, i18n::tr(lang, "Quick search")),
        styled_input(
            i18n::tr(lang, "Type to search cards, bookmarks, notes, projects, contacts, accounts..."),
            &app.command_query,
            Message::CommandQueryChanged,
        ),
        scrollable(results)
            .style(theme::scrollable)
            .height(Length::Fixed(340.0)),
    ]
    .spacing(12)
    .padding(24)
    .into()
}

fn view_trello_import_modal(app: &BoardmarkApp) -> Element<'_, Message> {
    let lang = app.lang();
    let mut content = column![
        modal_header(lang, i18n::tr(lang, "Import from Trello.com")),
        text(i18n::tr(
            lang,
            "Lists and cards will be merged into the current Kanban board.",
        ))
        .size(12)
        .color(theme::text_muted()),
        text(i18n::tr(
            lang,
            "In Trello, open your board, click Show menu, then Print and export → Export as JSON.",
        ))
        .size(12)
        .color(theme::text_muted()),
    ]
    .spacing(12);

    if let Some(err) = &app.trello_error {
        content = content.push(
            container(text(err).size(12).color(theme::danger()))
                .padding([9, 12])
                .width(Length::Fill)
                .style(theme::pill_badge(
                    Color::from_rgba8(244, 63, 94, 0.14),
                    theme::danger(),
                )),
        );
    }

    content = content.push(
        button(
            row![
                crate::icons::external(13.0, theme::text_secondary()),
                text(i18n::tr(lang, "Choose JSON file..."))
                    .size(12)
                    .color(theme::text_secondary()),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .style(theme::ghost_button)
        .padding([9, 14])
        .on_press(Message::ImportTrelloFile),
    );

    scrollable(content.padding(24))
        .style(theme::scrollable)
        .into()
}
