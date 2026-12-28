use chrono::{Datelike, NaiveDate};
use iced::widget::{button, column, container, row, scrollable, text};
use iced::{Alignment, Color, Element, Length};

use crate::app::{BoardmarkApp, Message};
use crate::models::kanban::ViewMode;
use crate::theme;

pub fn view(app: &BoardmarkApp) -> Element<'_, Message> {
    let header = row![
        text(format!("Lịch biểu — Tháng {}/{}", app.calendar_month, app.calendar_year))
            .size(20)
            .color(Color::from_rgb8(15, 23, 42)),
        iced::widget::horizontal_space(),
        button(text("Tháng trước").size(13))
            .style(theme::ghost_button)
            .padding([6, 12])
            .on_press(Message::CalendarPrevMonth),
        button(text("Hôm nay").size(13))
            .style(theme::ghost_button)
            .padding([6, 12])
            .on_press(Message::CalendarToday),
        button(text("Tháng sau").size(13))
            .style(theme::ghost_button)
            .padding([6, 12])
            .on_press(Message::CalendarNextMonth),
        button(text("Quay lại Bảng").size(13))
            .style(theme::primary_button)
            .padding([6, 14])
            .on_press(Message::SwitchViewMode(ViewMode::Board)),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    let first_day = NaiveDate::from_ymd_opt(app.calendar_year, app.calendar_month, 1)
        .unwrap_or_else(|| NaiveDate::from_ymd_opt(2026, 1, 1).unwrap());
    let days_in_month = days_in_month(app.calendar_year, app.calendar_month);
    let start_offset = first_day.weekday().num_days_from_monday();

    let weekdays = ["T2", "T3", "T4", "T5", "T6", "T7", "CN"];
    let mut weekday_row = row![].spacing(8);
    for wd in weekdays {
        weekday_row = weekday_row.push(
            container(text(wd).size(13).color(Color::from_rgb8(100, 116, 139)))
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
        current_row = current_row.push(
            container(text(" "))
                .width(Length::Fill)
                .height(Length::Fixed(100.0)),
        );
        cell_count += 1;
    }

    for day in 1..=days_in_month {
        let date_str = format!("{:04}-{:02}-{:02}", app.calendar_year, app.calendar_month, day);
        let mut day_col = column![
            text(format!("{}", day))
                .size(13)
                .color(Color::from_rgb8(15, 23, 42)),
        ]
        .spacing(4);

        for card in cards.iter().filter(|c| c.due_date == date_str).take(3) {
            day_col = day_col.push(
                button(text(&card.title).size(11).color(Color::WHITE))
                    .style(theme::primary_button)
                    .padding([3, 6])
                    .width(Length::Fill)
                    .on_press(Message::OpenCardDetail(card.id.clone())),
            );
        }

        current_row = current_row.push(
            container(day_col)
                .width(Length::Fill)
                .height(Length::Fixed(100.0))
                .padding(8)
                .style(theme::surface_card),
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
                container(text(" "))
                    .width(Length::Fill)
                    .height(Length::Fixed(100.0)),
            );
            cell_count += 1;
        }
        grid = grid.push(current_row);
    }

    let content = column![header, weekday_row, grid].spacing(16).padding(24);

    container(scrollable(content))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|_t| container::Style {
            background: Some(iced::Background::Color(Color::from_rgb8(248, 250, 252))),
            ..Default::default()
        })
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
