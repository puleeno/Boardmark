use iced::widget::{button, column, container, row, scrollable, text, text_input};
use iced::{Alignment, Color, Element, Length};

use crate::app::{ActiveModal, BoardmarkApp, Message};
use crate::i18n;
use crate::models::contact::{Contact, ContactChannel, CONTACT_GROUPS};
use crate::models::kanban::get_initials;
use crate::theme;

/// Avatar tròn theo màu riêng của liên hệ.
fn contact_avatar<'a>(contact: &'a Contact, size: f32) -> Element<'a, Message> {
    let color = theme::hex_to_color(&contact.color);
    container(
        text(get_initials(&contact.name))
            .size(size * 0.36)
            .color(Color::WHITE),
    )
    .width(Length::Fixed(size))
    .height(Length::Fixed(size))
    .align_x(iced::alignment::Horizontal::Center)
    .align_y(iced::alignment::Vertical::Center)
    .style(move |_t| container::Style {
        background: Some(iced::Background::Color(color)),
        border: iced::Border {
            color: Color::from_rgba8(255, 255, 255, 0.22),
            width: 1.0,
            radius: (size / 2.0).into(),
        },
        ..Default::default()
    })
    .into()
}

fn channel_row<'a>(
    app: &'a BoardmarkApp,
    contact: &'a Contact,
    ch: ContactChannel,
) -> Option<Element<'a, Message>> {
    let lang = app.lang();
    let value = contact.channel_value(ch).trim();
    if value.is_empty() {
        return None;
    }
    let url = contact.channel_url(ch)?;
    Some(
        button(
            row![
                container(text(" ").size(4))
                    .width(Length::Fixed(7.0))
                    .height(Length::Fixed(7.0))
                    .style(theme::pill_badge(theme::accent(), theme::accent())),
                text(i18n::tr(lang, ch.label()))
                    .size(10)
                    .color(theme::text_muted()),
                iced::widget::horizontal_space(),
                text(value).size(12).color(theme::accent_text()),
                crate::icons::external(11.0, theme::text_muted()),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .style(theme::ghost_button)
        .width(Length::Fill)
        .padding([5, 8])
        .on_press(Message::OpenExternalUrl(url))
        .into(),
    )
}

fn contact_card<'a>(app: &'a BoardmarkApp, contact: &'a Contact) -> Element<'a, Message> {
    let lang = app.lang();

    let mut info = column![
        text(&contact.name).size(15).color(theme::text_primary()),
    ]
    .spacing(1);
    if !contact.nickname.is_empty() {
        info = info.push(
            text(format!("@{}", contact.nickname))
                .size(11)
                .color(theme::accent_text()),
        );
    }
    if !contact.company.is_empty() {
        info = info.push(
            row![
                crate::icons::folder(11.0, theme::text_muted()),
                text(&contact.company).size(11).color(theme::text_muted()),
            ]
            .spacing(4)
            .align_y(Alignment::Center),
        );
    }
    if !contact.address.is_empty() {
        info = info.push(
            row![
                crate::icons::note(11.0, theme::text_muted()),
                text(&contact.address).size(11).color(theme::text_muted()),
            ]
            .spacing(4)
            .align_y(Alignment::Center),
        );
    }

    let mut channels = column![].spacing(2);
    let mut has_channels = false;
    for ch in ContactChannel::ALL {
        if let Some(row_el) = channel_row(app, contact, *ch) {
            channels = channels.push(row_el);
            has_channels = true;
        }
    }

    let channels_el: Element<'_, Message> = if has_channels {
        channels.into()
    } else {
        text(i18n::tr(lang, "No contact methods yet."))
            .size(11)
            .color(theme::text_muted())
            .into()
    };

    let content = column![
        row![
            contact_avatar(contact, 42.0),
            info.width(Length::Fill),
            button(
                crate::icons::pin(
                    13.0,
                    if contact.favorite {
                        theme::accent()
                    } else {
                        theme::text_muted()
                    },
                ),
            )
            .style(theme::ghost_button)
            .padding(6)
            .on_press(Message::ToggleContactFavorite(contact.id.clone())),
            button(crate::icons::pencil(13.0, theme::text_muted()))
                .style(theme::ghost_button)
                .padding(6)
                .on_press(Message::OpenModal(ActiveModal::ContactForm(Some(
                    contact.id.clone(),
                )))),
            button(crate::icons::trash(13.0, theme::danger()))
                .style(theme::ghost_button)
                .padding(6)
                .on_press(Message::DeleteContact(contact.id.clone())),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
        channels_el,
    ]
    .spacing(10)
    .padding(16);

    container(content)
        .width(Length::Fixed(320.0))
        .style(theme::glass_card)
        .into()
}

fn group_key(contact: &Contact) -> &str {
    if CONTACT_GROUPS.iter().any(|(k, _)| *k == contact.group) {
        contact.group.as_str()
    } else {
        "other"
    }
}

fn contact_grid<'a>(app: &'a BoardmarkApp, items: &[&'a Contact]) -> Element<'a, Message> {
    let mut grid = row![].spacing(16);
    for contact in items {
        grid = grid.push(contact_card(app, contact));
    }
    grid.wrap().into()
}

fn group_header(label: String, count: usize) -> Element<'static, Message> {
    row![
        text(label).size(14).color(theme::text_primary()),
        container(
            text(count.to_string()).size(11).color(theme::text_secondary()),
        )
        .padding([2, 9])
        .style(theme::pill_badge(
            theme::surface_strong(),
            theme::text_secondary(),
        )),
    ]
    .spacing(8)
    .into()
}

fn group_section<'a>(
    lang: crate::i18n::Lang,
    label_key: &str,
    items: &[&'a Contact],
    app: &'a BoardmarkApp,
) -> Element<'a, Message> {
    column![
        group_header(i18n::tr(lang, label_key), items.len()),
        contact_grid(app, items),
    ]
    .spacing(10)
    .into()
}

pub fn view(app: &BoardmarkApp) -> Element<'_, Message> {
    let lang = app.lang();

    let header = row![
        column![
            text(i18n::tr(lang, "Contacts")).size(22).color(theme::text_primary()),
            text(i18n::tr(lang, "All the ways to reach someone, in one place"))
                .size(13)
                .color(theme::text_muted()),
        ]
        .spacing(3),
        iced::widget::horizontal_space(),
        text_input(&i18n::tr(lang, "Search contacts..."), &app.contact_query)
            .on_input(Message::ContactQueryChanged)
            .padding([7, 12])
            .width(Length::Fixed(220.0))
            .size(13)
            .style(theme::input),
        button(
            row![
                crate::icons::plus(14.0, Color::WHITE),
                text(i18n::tr(lang, "New contact")).size(13).color(Color::WHITE),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .style(theme::primary_button)
        .padding([9, 15])
        .on_press(Message::OpenModal(ActiveModal::ContactForm(None))),
    ]
    .spacing(12)
    .align_y(Alignment::Center);

    let q = app.contact_query.trim().to_lowercase();
    let mut contacts: Vec<&Contact> = app
        .data
        .contacts
        .iter()
        .filter(|c| !c.archived)
        .filter(|c| {
            q.is_empty()
                || c.name.to_lowercase().contains(&q)
                || c.nickname.to_lowercase().contains(&q)
                || c.company.to_lowercase().contains(&q)
                || c.phone.contains(&app.contact_query.trim())
        })
        .collect();
    contacts.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

    let contacts_area: Element<'_, Message> = if contacts.is_empty() {
        container(
            column![
                crate::icons::users(28.0, theme::text_muted()),
                text(if app.contact_query.trim().is_empty() {
                    i18n::tr(lang, "No contacts yet.")
                } else {
                    i18n::tr(lang, "No contacts match your search.")
                })
                .size(15)
                .color(theme::text_secondary()),
                button(
                    row![
                        crate::icons::plus(14.0, Color::WHITE),
                        text(i18n::tr(lang, "Create first contact")).size(13).color(Color::WHITE),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .style(theme::primary_button)
                .padding([10, 18])
                .on_press(Message::OpenModal(ActiveModal::ContactForm(None))),
            ]
            .spacing(12)
            .align_x(Alignment::Center),
        )
        .padding(48)
        .style(theme::empty_state)
        .into()
    } else {
        // Contact yêu thích (pin) nằm trong mục "Đã ghim" trên cùng,
        // phần còn lại được chia theo nhóm.
        let mut sections = column![].spacing(24);

        let pinned: Vec<&Contact> =
            contacts.iter().copied().filter(|c| c.favorite).collect();
        if !pinned.is_empty() {
            sections = sections.push(group_section(lang, "Pinned", &pinned, app));
        }

        for (key, label_key) in CONTACT_GROUPS {
            let group_contacts: Vec<&Contact> = contacts
                .iter()
                .copied()
                .filter(|c| !c.favorite && group_key(c) == *key)
                .collect();
            if group_contacts.is_empty() {
                continue;
            }
            sections = sections.push(group_section(lang, label_key, &group_contacts, app));
        }

        sections.into()
    };

    let content = column![header, contacts_area]
        .spacing(22)
        .padding(28)
        .width(Length::Fill);

    container(scrollable(content).style(theme::scrollable))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(theme::app_background)
        .into()
}
