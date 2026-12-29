use iced::widget::{
    button, column, container, markdown, row, scrollable, text, text_editor,
};
use iced::widget::text_editor::Content;
use iced::Padding;

use crate::app::Message;
use crate::i18n::{self, Lang};
use crate::theme;

#[derive(Debug, Clone, Copy)]
pub enum FormatKind {
    Bold,
    Italic,
    Strike,
    Code,
    H2,
    Bullet,
    Number,
}

pub fn parse_items(source: &str) -> Vec<markdown::Item> {
    // Keep single line breaks visible in preview (CommonMark treats them as spaces).
    let mut out = String::with_capacity(source.len() + 16);
    let lines: Vec<&str> = source.split('\n').collect();
    for (i, line) in lines.iter().enumerate() {
        out.push_str(line);
        if i + 1 < lines.len() {
            let next = lines[i + 1];
            if !line.trim().is_empty() && !next.trim().is_empty() {
                out.push_str("  ");
            }
            out.push('\n');
        }
    }
    markdown::parse(&out).collect()
}

pub fn apply_format(content: &Content, kind: FormatKind) -> String {
    let raw = content.text();
    let text = raw.strip_suffix('\n').unwrap_or(&raw);
    let selection = content.selection();
    transform(text, selection.as_deref(), kind)
}

fn transform(text: &str, selection: Option<&str>, kind: FormatKind) -> String {
    let base = selection.filter(|s| !s.is_empty()).unwrap_or(text);
    let replaced = match kind {
        FormatKind::Bold => format!("**{base}**"),
        FormatKind::Italic => format!("*{base}*"),
        FormatKind::Strike => format!("~~{base}~~"),
        FormatKind::Code => format!("`{base}`"),
        FormatKind::H2 => prefix_first_line(base, "## "),
        FormatKind::Bullet => prefix_lines(base, "- "),
        FormatKind::Number => prefix_lines(base, "1. "),
    };
    match text.find(base) {
        Some(idx) => {
            let mut out = String::new();
            out.push_str(&text[..idx]);
            out.push_str(&replaced);
            out.push_str(&text[idx + base.len()..]);
            out
        }
        None => replaced,
    }
}

fn prefix_lines(text: &str, marker: &str) -> String {
    text.lines()
        .map(|line| format!("{marker}{line}"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn prefix_first_line(text: &str, marker: &str) -> String {
    match text.split_once('\n') {
        Some((first, rest)) => format!("{marker}{first}\n{rest}"),
        None => format!("{marker}{text}"),
    }
}

#[allow(clippy::too_many_arguments)]
pub fn editor<'a>(
    content: &'a Content,
    items: &'a [markdown::Item],
    on_action: impl Fn(text_editor::Action) -> Message + 'a,
    on_format: impl Fn(FormatKind) -> Message + 'a,
    set_mode: impl Fn(bool) -> Message + 'a,
    preview: bool,
    lang: Lang,
    placeholder: String,
    height: iced::Length,
) -> iced::Element<'a, Message> {
    let toggle: iced::Element<'a, Message> = if preview {
        button(text(i18n::tr(lang, "Edit")).size(11))
            .style(theme::chip(false))
            .padding([4, 10])
            .on_press(set_mode(false))
            .into()
    } else {
        button(text(i18n::tr(lang, "Done")).size(11))
            .style(theme::chip(true))
            .padding([4, 10])
            .on_press(set_mode(true))
            .into()
    };

    let toolbar = row![
        button(text("B").size(11))
            .style(theme::ghost_button)
            .padding([3, 7])
            .on_press(on_format(FormatKind::Bold)),
        button(text("I").size(11))
            .style(theme::ghost_button)
            .padding([3, 7])
            .on_press(on_format(FormatKind::Italic)),
        button(text("S").size(11))
            .style(theme::ghost_button)
            .padding([3, 7])
            .on_press(on_format(FormatKind::Strike)),
        button(text("<>").size(11))
            .style(theme::ghost_button)
            .padding([3, 7])
            .on_press(on_format(FormatKind::Code)),
        button(text("H").size(11))
            .style(theme::ghost_button)
            .padding([3, 7])
            .on_press(on_format(FormatKind::H2)),
        button(text("•").size(11))
            .style(theme::ghost_button)
            .padding([3, 7])
            .on_press(on_format(FormatKind::Bullet)),
        button(text("1.").size(11))
            .style(theme::ghost_button)
            .padding([3, 7])
            .on_press(on_format(FormatKind::Number)),
    ]
    .spacing(2)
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

    let mut col = column![toggle].spacing(8);
    if !preview {
        col = col.push(toolbar);
    }
    col = col.push(body);
    col.width(iced::Length::Fill)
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