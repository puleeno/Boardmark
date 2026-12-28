use iced::widget::{button, column, container, row, scrollable, text};
use iced::{Alignment, Color, Element, Length};

use crate::app::{ActiveModal, BoardmarkApp, Message};
use crate::i18n;
use crate::theme;

pub fn view(app: &BoardmarkApp) -> Element<'_, Message> {
    let lang = app.lang();
    let header = row![
        column![
            text(i18n::tr(lang, "Projects")).size(22).color(theme::text_primary()),
            text(i18n::tr(lang, "Attach projects to cards to organize work"))
                .size(13)
                .color(theme::text_muted()),
        ]
        .spacing(3),
        iced::widget::horizontal_space(),
        button(
            row![
                crate::icons::kanban(14.0, theme::text_secondary()),
                text(i18n::tr(lang, "Import Trello")).size(13).color(theme::text_secondary()),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .style(theme::ghost_button)
        .padding([9, 15])
        .on_press(Message::OpenModal(ActiveModal::TrelloImport)),
        button(
            row![
                crate::icons::plus(14.0, Color::WHITE),
                text(i18n::tr(lang, "New project")).size(13).color(Color::WHITE),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .style(theme::primary_button)
        .padding([9, 15])
        .on_press(Message::OpenModal(ActiveModal::ProjectForm(None))),
    ]
    .spacing(12)
    .align_y(Alignment::Center);

    let projects: Vec<_> = app.data.projects.iter().filter(|p| !p.archived).collect();

    let mut project_cards = row![].spacing(16);
    for proj in &projects {
        let color = theme::hex_to_color(&proj.color);
        let card_count = app
            .data
            .cards
            .iter()
            .filter(|c| c.project_id == proj.id && !c.archived)
            .count();

        let tags_el: Element<'_, Message> = if proj.tags.is_empty() {
            container(text("")).into()
        } else {
            let mut tag_row = row![].spacing(5);
            for tag in &proj.tags {
                tag_row = tag_row.push(
                    container(text(tag).size(10).color(theme::text_secondary()))
                        .padding([2, 8])
                        .style(theme::pill_badge(
                            theme::surface_strong(),
                            theme::text_secondary(),
                        )),
                );
            }
            tag_row.wrap().into()
        };

        let p_content = column![
            row![
                container(text(" ").size(10))
                    .width(Length::Fixed(12.0))
                    .height(Length::Fixed(12.0))
                    .style(theme::pill_badge(color, Color::WHITE)),
                text(&proj.name).size(16).color(theme::text_primary()),
                iced::widget::horizontal_space(),
                container(
                    text(i18n::trf(lang, "{0} cards", &[&card_count.to_string()]))
                        .size(11)
                        .color(theme::text_secondary()),
                )
                    .padding([3, 10])
                    .style(theme::pill_badge(
                        theme::surface_strong(),
                        theme::text_secondary(),
                    )),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
            text(&proj.description)
                .size(13)
                .color(theme::text_secondary()),
            tags_el,
            {
                let mut actions = row![
                    button(text(i18n::tr(lang, "Edit")).size(12).color(theme::text_secondary()))
                        .style(theme::ghost_button)
                        .padding([7, 12])
                        .on_press(Message::OpenModal(ActiveModal::ProjectForm(Some(
                            proj.id.clone(),
                        )))),
                ]
                .spacing(8);
                if !proj.is_default {
                    actions = actions.push(
                        button(crate::icons::trash(13.0, theme::danger()))
                            .style(theme::ghost_button)
                            .padding(8)
                            .on_press(Message::DeleteProject(proj.id.clone())),
                    );
                }
                actions
            },
        ]
        .spacing(12)
        .padding(18);

        project_cards = project_cards.push(
            container(p_content)
                .width(Length::Fixed(320.0))
                .style(theme::glass_card),
        );
    }

    let projects_area: Element<'_, Message> = if projects.is_empty() {
        container(
            column![
                crate::icons::folder(28.0, theme::text_muted()),
                text(i18n::tr(lang, "No projects yet.")).size(15).color(theme::text_secondary()),
                text(i18n::tr(lang, "Create a project to attach to your Kanban cards."))
                    .size(12)
                    .color(theme::text_muted()),
                button(
                    row![
                        crate::icons::plus(14.0, Color::WHITE),
                        text(i18n::tr(lang, "Create first project")).size(13).color(Color::WHITE),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .style(theme::primary_button)
                .padding([10, 18])
                .on_press(Message::OpenModal(ActiveModal::ProjectForm(None))),
            ]
            .spacing(12)
            .align_x(Alignment::Center),
        )
        .padding(48)
        .style(theme::empty_state)
        .into()
    } else {
        project_cards.wrap().into()
    };

    let content = column![header, projects_area]
        .spacing(22)
        .padding(28)
        .width(Length::Fill);

    container(scrollable(content).style(theme::scrollable))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(theme::app_background)
        .into()
}
