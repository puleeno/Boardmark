use iced::widget::{
    button, column, container, markdown, row, scrollable, text, text_editor,
};
use iced::widget::text_editor::Content;
use iced::Padding;

use crate::app::Message;
use crate::i18n::{self, Lang};
use crate::theme;

pub fn parse_items(source: &str) -> Vec<markdown::Item> {
    markdown::parse(source).collect()
}

pub fn editor<'a>(
    content: &'a Content,
    items: &'a [markdown::Item],
    on_action: impl Fn(text_editor::Action) -> Message + 'a,
    set_mode: impl Fn(bool) -> Message + 'a,
    preview: bool,
    lang: Lang,
    placeholder: String,
    height: iced::Length,
) -> iced::Element<'a, Message> {
    let edit_btn = button(text(i18n::tr(lang, "Edit")).size(11))
        .style(theme::chip(!preview))
        .padding([4, 10])
        .on_press(set_mode(false));
    let preview_btn = button(text(i18n::tr(lang, "Preview")).size(11))
        .style(theme::chip(preview))
        .padding([4, 10])
        .on_press(set_mode(true));

    let toggle = row![edit_btn, preview_btn]
        .spacing(4)
        .align_y(iced::Alignment::Center);

    let body: iced::Element<'a, Message> = if preview {
        preview_view(items)
    } else {
        text_editor(content)
            .placeholder(placeholder)
            .on_action(on_action)
            .style(theme::editor)
            .height(iced::Length::Fill)
            .padding(16)
            .into()
    };

    column![toggle, body]
        .spacing(8)
        .width(iced::Length::Fill)
        .height(height)
        .into()
}

fn preview_view<'a>(items: &'a [markdown::Item]) -> iced::Element<'a, Message> {
    let settings = markdown::Settings::with_text_size(14.0);
    let style = markdown::Style {
        inline_code_color: theme::text_primary(),
        inline_code_highlight: markdown::Highlight {
            background: iced::Background::Color(if theme::is_dark() {
                iced::Color::from_rgba8(255, 255, 255, 0.08)
            } else {
                iced::Color::from_rgba8(0, 0, 0, 0.06)
            }),
            border: iced::Border::default(),
        },
        inline_code_padding: Padding::new(2.0),
        link_color: theme::accent(),
    };
    let view = markdown::view(items.iter(), settings, style)
        .map(|u| Message::MarkdownLink(u.to_string()));
    scrollable(container(view).padding(12))
        .height(iced::Length::Fill)
        .style(theme::scrollable)
        .into()
}