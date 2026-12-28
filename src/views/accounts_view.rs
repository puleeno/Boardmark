use iced::widget::{button, column, container, row, scrollable, text, text_input};
use iced::{Alignment, Color, Element, Length};

use crate::app::{ActiveModal, BoardmarkApp, Message};
use crate::i18n;
use crate::models::account::Account;
use crate::models::kanban::get_initials;
use crate::theme;

fn account_type<'a>(app: &'a BoardmarkApp, account: &'a Account) -> Option<&'a crate::models::account::AccountType> {
    app.data
        .account_types
        .iter()
        .find(|t| t.id == account.type_id)
}

fn type_chip<'a>(app: &'a BoardmarkApp, account: &'a Account) -> Element<'a, Message> {
    let lang = app.lang();
    match account_type(app, account) {
        Some(t) => {
            let col = theme::hex_to_color(&t.color);
            container(
                row![
                    container(text(" ").size(4))
                        .width(Length::Fixed(7.0))
                        .height(Length::Fixed(7.0))
                        .style(theme::pill_badge(col, col)),
                    text(&t.name).size(10).color(theme::text_secondary()),
                ]
                .spacing(5)
                .align_y(Alignment::Center),
            )
            .padding([3, 8])
            .style(move |_t| container::Style {
                background: Some(iced::Background::Color(Color::from_rgba8(
                    255, 255, 255, 0.04,
                ))),
                border: iced::Border {
                    color: col,
                    width: 1.0,
                    radius: 999.0.into(),
                },
                ..Default::default()
            })
            .into()
        }
        None => container(
            text(i18n::tr(lang, "Uncategorized")).size(10).color(theme::text_muted()),
        )
        .padding([3, 8])
        .into(),
    }
}

fn info_line<'a>(icon: iced::widget::svg::Svg<'static>, value: &'a str) -> Option<Element<'a, Message>> {
    let v = value.trim();
    if v.is_empty() {
        return None;
    }
    Some(
        row![
            icon,
            text(v).size(11).color(theme::text_muted()),
        ]
        .spacing(5)
        .align_y(Alignment::Center)
        .into(),
    )
}

fn copy_btn<'a>(msg: Message) -> Element<'a, Message> {
    button(crate::icons::copy(12.0, theme::text_muted()))
        .style(theme::ghost_button)
        .padding(5)
        .on_press(msg)
        .into()
}

fn account_card<'a>(app: &'a BoardmarkApp, account: &'a Account) -> Element<'a, Message> {
    let lang = app.lang();
    let revealed = app.revealed_account.as_deref() == Some(account.id.as_str());

    // Password row: masked hoặc plaintext đã giải mã (giải mã một lần trong
    // handler ToggleAccountReveal, giữ ở app.revealed_password) + copy.
    let password_el: Element<'_, Message> = if account.password.is_empty() {
        text("—").size(12).color(theme::text_muted()).into()
    } else if revealed {
        let plain = app.revealed_password.as_deref().unwrap_or("");
        row![
            text(plain).size(12).color(theme::text_primary()),
            iced::widget::horizontal_space(),
            button(crate::icons::eye_off(12.0, theme::text_muted()))
                .style(theme::ghost_button)
                .padding(5)
                .on_press(Message::ToggleAccountReveal(account.id.clone())),
            copy_btn(Message::CopyAccountPassword(account.id.clone())),
        ]
        .spacing(6)
        .align_y(Alignment::Center)
        .into()
    } else {
        row![
            text("••••••••").size(12).color(theme::text_muted()),
            iced::widget::horizontal_space(),
            button(crate::icons::eye(12.0, theme::text_muted()))
                .style(theme::ghost_button)
                .padding(5)
                .on_press(Message::ToggleAccountReveal(account.id.clone())),
            copy_btn(Message::CopyAccountPassword(account.id.clone())),
        ]
        .spacing(2)
        .align_y(Alignment::Center)
        .into()
    };

    let mut secrets = row![].spacing(4);
    if !account.backup_codes.is_empty() {
        secrets = secrets.push(
            button(
                row![
                    crate::icons::key(11.0, theme::text_muted()),
                    text(i18n::tr(lang, "Backup codes")).size(10).color(theme::text_muted()),
                ]
                .spacing(4)
                .align_y(Alignment::Center),
            )
            .style(theme::ghost_button)
            .padding([4, 7])
            .on_press(Message::CopyAccountBackupCodes(account.id.clone())),
        );
    }
    if !account.login_code.is_empty() {
        secrets = secrets.push(
            button(
                row![
                    crate::icons::key(11.0, theme::text_muted()),
                    text(i18n::tr(lang, "Login code")).size(10).color(theme::text_muted()),
                ]
                .spacing(4)
                .align_y(Alignment::Center),
            )
            .style(theme::ghost_button)
            .padding([4, 7])
            .on_press(Message::CopyAccountLoginCode(account.id.clone())),
        );
    }

    let mut info = column![].spacing(4);
    if !account.username.is_empty() {
        info = info.push(
            row![
                text(&account.username).size(12).color(theme::accent_text()),
                iced::widget::horizontal_space(),
                copy_btn(Message::CopyAccountUsername(account.id.clone())),
            ]
            .spacing(4)
            .align_y(Alignment::Center),
        );
    }
    if !account.url.is_empty() {
        info = info.push(
            button(
                row![
                    crate::icons::external(11.0, theme::text_muted()),
                    text(&account.url).size(11).color(theme::accent_text()),
                ]
                .spacing(5)
                .align_y(Alignment::Center),
            )
            .style(theme::ghost_button)
            .padding([3, 6])
            .on_press(Message::OpenExternalUrl(account.url.clone())),
        );
    }
    if let Some(l) = info_line(crate::icons::settings(11.0, theme::text_muted()), &account.app) {
        info = info.push(l);
    }
    if let Some(l) = info_line(crate::icons::note(11.0, theme::text_muted()), &account.password_hint) {
        info = info.push(l);
    }
    if !account.attachments.is_empty() {
        info = info.push(
            row![
                crate::icons::paperclip(11.0, theme::text_muted()),
                text(i18n::trf(
                    lang,
                    "{0} attachments",
                    &[&account.attachments.len().to_string()],
                ))
                .size(10)
                .color(theme::text_muted()),
            ]
            .spacing(5)
            .align_y(Alignment::Center),
        );
    }
    if !account.sec_q1.is_empty() || !account.sec_q2.is_empty() || !account.sec_q3.is_empty() {
        let n = [account.sec_q1.is_empty(), account.sec_q2.is_empty(), account.sec_q3.is_empty()]
            .iter()
            .filter(|e| !**e)
            .count();
        info = info.push(
            text(i18n::trf(lang, "{0} security questions", &[&n.to_string()]))
                .size(10)
                .color(theme::text_muted()),
        );
    }

    let type_color = account_type(app, account)
        .map(|t| theme::hex_to_color(&t.color))
        .unwrap_or_else(theme::text_muted);

    let header_row = row![
        container(
            text(get_initials(&account.name)).size(13).color(Color::WHITE),
        )
        .width(Length::Fixed(36.0))
        .height(Length::Fixed(36.0))
        .align_x(iced::alignment::Horizontal::Center)
        .align_y(iced::alignment::Vertical::Center)
        .style(move |_t| container::Style {
            background: Some(iced::Background::Color(type_color)),
            border: iced::Border {
                radius: 10.0.into(),
                ..Default::default()
            },
            ..Default::default()
        }),
        column![
            text(&account.name).size(15).color(theme::text_primary()),
            type_chip(app, account),
        ]
        .spacing(3)
        .width(Length::Fill),
        button(
            crate::icons::pin(
                13.0,
                if account.favorite {
                    theme::accent()
                } else {
                    theme::text_muted()
                },
            ),
        )
        .style(theme::ghost_button)
        .padding(6)
        .on_press(Message::ToggleAccountFavorite(account.id.clone())),
        button(crate::icons::pencil(13.0, theme::text_muted()))
            .style(theme::ghost_button)
            .padding(6)
            .on_press(Message::OpenModal(ActiveModal::AccountForm(Some(
                account.id.clone(),
            )))),
        button(crate::icons::trash(13.0, theme::danger()))
            .style(theme::ghost_button)
            .padding(6)
            .on_press(Message::DeleteAccount(account.id.clone())),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    let content = column![
        header_row,
        info,
        row![password_el, iced::widget::horizontal_space(), secrets]
            .spacing(8)
            .align_y(Alignment::Center),
    ]
    .spacing(10)
    .padding(16);

    container(content)
        .width(Length::Fixed(340.0))
        .style(theme::glass_card)
        .into()
}

fn account_grid<'a>(app: &'a BoardmarkApp, items: &[&'a Account]) -> Element<'a, Message> {
    let mut grid = row![].spacing(16);
    for account in items {
        grid = grid.push(account_card(app, account));
    }
    grid.wrap().into()
}

fn group_header(label: String, count: usize) -> Element<'static, Message> {
    row![
        text(label).size(14).color(theme::text_primary()),
        container(text(count.to_string()).size(11).color(theme::text_secondary()))
            .padding([2, 9])
            .style(theme::pill_badge(theme::surface_strong(), theme::text_secondary())),
    ]
    .spacing(8)
    .into()
}

pub fn view(app: &BoardmarkApp) -> Element<'_, Message> {
    let lang = app.lang();

    let header = row![
        column![
            text(i18n::tr(lang, "Accounts")).size(22).color(theme::text_primary()),
            text(i18n::tr(lang, "All your logins, codes and backup codes in one place"))
                .size(13)
                .color(theme::text_muted()),
        ]
        .spacing(3),
        iced::widget::horizontal_space(),
        text_input(&i18n::tr(lang, "Search accounts..."), &app.account_query)
            .on_input(Message::AccountQueryChanged)
            .padding([7, 12])
            .width(Length::Fixed(220.0))
            .size(13)
            .style(theme::input),
        button(
            row![
                crate::icons::folder(13.0, theme::text_secondary()),
                text(i18n::tr(lang, "Manage types")).size(12).color(theme::text_secondary()),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .style(theme::ghost_button)
        .padding([8, 13])
        .on_press(Message::OpenModal(ActiveModal::AccountTypes)),
        button(
            row![
                crate::icons::plus(14.0, Color::WHITE),
                text(i18n::tr(lang, "New account")).size(13).color(Color::WHITE),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .style(theme::primary_button)
        .padding([9, 15])
        .on_press(Message::OpenModal(ActiveModal::AccountForm(None))),
    ]
    .spacing(12)
    .align_y(Alignment::Center);

    let q = app.account_query.trim().to_lowercase();
    let type_name = |a: &Account| {
        account_type(app, a).map(|t| t.name.to_lowercase()).unwrap_or_default()
    };
    let mut accounts: Vec<&Account> = app
        .data
        .accounts
        .iter()
        .filter(|a| !a.archived)
        .filter(|a| {
            q.is_empty()
                || a.name.to_lowercase().contains(&q)
                || a.username.to_lowercase().contains(&q)
                || a.url.to_lowercase().contains(&q)
                || a.app.to_lowercase().contains(&q)
                || a.notes.to_lowercase().contains(&q)
                || type_name(a).contains(&q)
        })
        .collect();
    accounts.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

    let accounts_area: Element<'_, Message> = if accounts.is_empty() {
        container(
            column![
                crate::icons::key(28.0, theme::text_muted()),
                text(if app.account_query.trim().is_empty() {
                    i18n::tr(lang, "No accounts yet.")
                } else {
                    i18n::tr(lang, "No accounts match your search.")
                })
                .size(15)
                .color(theme::text_secondary()),
                button(
                    row![
                        crate::icons::plus(14.0, Color::WHITE),
                        text(i18n::tr(lang, "Create first account")).size(13).color(Color::WHITE),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .style(theme::primary_button)
                .padding([10, 18])
                .on_press(Message::OpenModal(ActiveModal::AccountForm(None))),
            ]
            .spacing(12)
            .align_x(Alignment::Center),
        )
        .padding(48)
        .style(theme::empty_state)
        .into()
    } else {
        let mut sections = column![].spacing(24);

        let pinned: Vec<&Account> = accounts.iter().copied().filter(|a| a.favorite).collect();
        if !pinned.is_empty() {
            sections = sections.push(
                column![
                    group_header(i18n::tr(lang, "Pinned"), pinned.len()),
                    account_grid(app, &pinned),
                ]
                .spacing(10),
            );
        }

        // Group theo loại tài khoản (theo position), phần chưa phân loại
        // xếp cuối dưới mục "Other".
        let mut types: Vec<&crate::models::account::AccountType> =
            app.data.account_types.iter().collect();
        types.sort_by_key(|t| t.position);
        for t in types {
            let group: Vec<&Account> = accounts
                .iter()
                .copied()
                .filter(|a| !a.favorite && a.type_id == t.id)
                .collect();
            if group.is_empty() {
                continue;
            }
            sections = sections.push(
                column![
                    group_header(t.name.clone(), group.len()),
                    account_grid(app, &group),
                ]
                .spacing(10),
            );
        }
        let other: Vec<&Account> = accounts
            .iter()
            .copied()
            .filter(|a| {
                !a.favorite
                    && (a.type_id.is_empty()
                        || !app.data.account_types.iter().any(|t| t.id == a.type_id))
            })
            .collect();
        if !other.is_empty() {
            sections = sections.push(
                column![
                    group_header(i18n::tr(lang, "Other"), other.len()),
                    account_grid(app, &other),
                ]
                .spacing(10),
            );
        }

        sections.into()
    };

    let content = column![header, accounts_area]
        .spacing(22)
        .padding(28)
        .width(Length::Fill);

    container(scrollable(content).style(theme::scrollable))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(theme::app_background)
        .into()
}
