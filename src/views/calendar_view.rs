use chrono::{Datelike, NaiveDate};
use iced::widget::{button, column, container, row, scrollable, text};
use iced::{Alignment, Color, Element, Length};

use crate::app::{BoardmarkApp, Message};
use crate::i18n;
use crate::models::kanban::{get_due_state, DueState, ViewMode};
use crate::theme;

pub fn view(app: &BoardmarkApp) -> Element<'_, Message> {
    let lang = app.lang();
    let header = row![
        column![
            text(i18n::tr(lang, "Calendar")).size(20).color(theme::text_primary()),
            text(i18n::trf(
                lang,
                "Month {0} / {1}",
                &[
                    &i18n::month_name(lang, app.calendar_month).to_string(),
                    &app.calendar_year.to_string(),
                ],
            ))
            .size(12)
            .color(theme::text_muted()),
        ]
        .spacing(2),
        iced::widget::horizontal_space(),
        button(text(i18n::tr(lang, "Prev")).size(12).color(theme::text_secondary()))
            .style(theme::ghost_button)
            .padding([7, 13])
            .on_press(Message::CalendarPrevMonth),
        button(text(i18n::tr(lang, "Today")).size(12).color(theme::accent_text()))
            .style(theme::chip(false))
            .padding([7, 13])
            .on_press(Message::CalendarToday),
        button(text(i18n::tr(lang, "Next")).size(12).color(theme::text_secondary()))
            .style(theme::ghost_button)
            .padding([7, 13])
            .on_press(Message::CalendarNextMonth),
        button(
            row![
                crate::icons::kanban(13.0, Color::WHITE),
                text(i18n::tr(lang, "Back to board")).size(12).color(Color::WHITE),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .style(theme::primary_button)
        .padding([8, 14])
        .on_press(Message::SwitchViewMode(ViewMode::Board)),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    let first_day = NaiveDate::from_ymd_opt(app.calendar_year, app.calendar_month, 1)
        .unwrap_or_else(|| NaiveDate::from_ymd_opt(2026, 1, 1).unwrap());
    let days_in_month = days_in_month(app.calendar_year, app.calendar_month);
    let start_offset = first_day.weekday().num_days_from_monday();

    let today_str = chrono::Local::now().format("%Y-%m-%d").to_string();

    let mut weekday_row = row![].spacing(8);
    for i in 0..7 {
        weekday_row = weekday_row.push(
            container(
                text(i18n::weekday_short(lang, i))
                    .size(11)
                    .color(theme::text_muted()),
            )
                .width(Length::Fill)
                .align_x(Alignment::Center)
                .padding(6),
        );
    }

    let cards = app.filtered_cards();
    let mut grid = column![].spacing(8);
    let mut current_row = row![].spacing(8);
    let mut cell_count = 0;

    for _ in 0..start_offset {
        current_row = current_row.push(container(text(" ").size(1)).width(Length::Fill).height(Length::Fixed(104.0)));
        cell_count += 1;
    }

    for day in 1..=days_in_month {
        let date_str = format!("{:04}-{:02}-{:02}", app.calendar_year, app.calendar_month, day);
        let is_today = date_str == today_str;

        let day_number_color = if is_today {
            theme::accent_text()
        } else {
            theme::text_primary()
        };
        let day_badge: Element<'_, Message> = if is_today {
            container(
                text(format!("{}", day))
                    .size(12)
                    .color(theme::accent_text()),
            )
            .padding([2, 8])
            .style(theme::pill_badge(theme::accent_soft(), theme::accent_text()))
            .into()
        } else {
            text(format!("{}", day))
                .size(12)
                .color(day_number_color)
                .into()
        };
        let mut day_col = column![day_badge].spacing(5);

        for card in cards.iter().filter(|c| c.due_date == date_str).take(3) {
            let state = get_due_state(&card.due_date, card.is_completed);
            let chip_bg = match state {
                DueState::Overdue => Color::from_rgba8(244, 63, 94, 0.85),
                DueState::Completed => Color::from_rgba8(34, 197, 94, 0.8),
                _ => theme::hex_to_color(card.priority.color_hex()),
            };
            day_col = day_col.push(
                button(
                    text(&card.title)
                        .size(10)
                        .color(Color::WHITE)
                        .width(Length::Fill),
                )
                .style(theme::solid_chip(chip_bg))
                .padding([4, 7])
                .width(Length::Fill)
                .on_press(Message::OpenCardDetail(card.id.clone())),
            );
        }

        let cell_style = move |_t: &iced::Theme| container::Style {
            background: Some(iced::Background::Color(if is_today {
                Color::from_rgba8(139, 124, 255, 0.08)
            } else {
                theme::surface()
            })),
            border: iced::Border {
                color: if is_today {
                    Color::from_rgba8(139, 124, 255, 0.5)
                } else {
                    theme::border()
                },
                width: 1.0,
                radius: 12.0.into(),
            },
            ..Default::default()
        };

        current_row = current_row.push(
            container(day_col)
                .width(Length::Fill)
                .height(Length::Fixed(104.0))
                .padding(8)
                .style(cell_style),
        );
        cell_count += 1;

        if cell_count % 7 == 0 {
            grid = grid.push(current_row);
            current_row = row![].spacing(8);
        }
    }

    if cell_count % 7 != 0 {
        while cell_count % 7 != 0 {
            current_row = current_row.push(
                container(text(" ").size(1))
                    .width(Length::Fill)
                    .height(Length::Fixed(104.0)),
            );
            cell_count += 1;
        }
        grid = grid.push(current_row);
    }

    let content = column![header, weekday_row, grid].spacing(18).padding(28);

    container(scrollable(content).style(theme::scrollable))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(theme::app_background)
        .into()
}

fn days_in_month(year: i32, month: u32) -> u32 {
    let next_month = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1)
    };
    next_month
        .and_then(|d| d.pred_opt())
        .map(|d| d.day())
        .unwrap_or(30)
}
