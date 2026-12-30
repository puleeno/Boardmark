use std::sync::Mutex;

use iced::advanced::widget::{self, Tree, Widget};
use iced::advanced::{layout, renderer, Clipboard, Layout, Shell};
use iced::widget::{
    button, column, container, markdown, mouse_area, row, scrollable, text, text_editor,
};
use iced::widget::text_editor::Content;
use iced::{Element, Event, Length, Padding, Point, Rectangle, Size};

use crate::app::Message;
use crate::i18n::Lang;
use crate::theme;

// Field ids used to remember the on-screen bounds of each markdown field so a
// click outside the field can leave edit mode (iced's text_editor does not
// report focus loss to the app).
pub const FIELD_CARD_DESC: u8 = 0;
pub const FIELD_BOARD_DESC: u8 = 1;
pub const FIELD_PROJECT_DESC: u8 = 2;
pub const FIELD_ACCOUNT_NOTES: u8 = 3;
pub const FIELD_NOTE: u8 = 4;
static FIELD_BOUNDS: Mutex<[Option<Rectangle>; 5]> = Mutex::new([None; 5]);
static FIELD_EDITING: Mutex<[bool; 5]> = Mutex::new([false; 5]);
static CURSOR_POS: Mutex<Option<(f32, f32)>> = Mutex::new(None);

/// Which fields are currently in edit mode (used by the global click/Escape
/// subscription in `app.rs` to leave edit mode).
pub fn set_editing(flags: [bool; 5]) {
    if let Ok(mut g) = FIELD_EDITING.lock() {
        *g = flags;
    }
}

pub fn is_editing(id: u8) -> bool {
    FIELD_EDITING
        .lock()
        .ok()
        .and_then(|g| g.get(id as usize).copied())
        .unwrap_or(false)
}

pub fn set_cursor(p: Point) {
    if let Ok(mut c) = CURSOR_POS.lock() {
        *c = Some((p.x, p.y));
    }
}

pub fn cursor_pos() -> Option<Point> {
    CURSOR_POS
        .lock()
        .ok()
        .and_then(|c| c.map(|(x, y)| Point::new(x, y)))
}

pub fn bounds(id: u8) -> Option<Rectangle> {
    FIELD_BOUNDS
        .lock()
        .ok()
        .and_then(|g| g.get(id as usize).copied().flatten())
}

struct FieldBox<'a, Message> {
    content: Element<'a, Message>,
    id: u8,
}

impl<'a, Message> Widget<Message, iced::Theme, iced::Renderer> for FieldBox<'a, Message> {
    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(
        &self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content.as_widget().layout(&mut tree.children[0], renderer, limits)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: iced::mouse::Cursor,
        viewport: &Rectangle,
    ) {
        if let Ok(mut g) = FIELD_BOUNDS.lock() {
            if (self.id as usize) < g.len() {
                g[self.id as usize] = Some(layout.bounds());
            }
        }
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(self.content.as_widget())]
    }

    fn diff(&self, tree: &mut Tree) {
        self.content.as_widget().diff(&mut tree.children[0]);
    }

    fn operate(
        &self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        self.content
            .as_widget()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn on_event(
        &mut self,
        tree: &mut Tree,
        event: Event,
        layout: Layout<'_>,
        cursor: iced::mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) -> iced::event::Status {
        self.content.as_widget_mut().on_event(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        )
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: iced::mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> iced::mouse::Interaction {
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }
}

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

/// Height for a field with a minimum: starts at `min_h`, grows with the text
/// (about 64 characters per line) and is capped at `min_h + 220` so the field
/// scrolls inside instead of pushing the dialog off-screen.
fn field_height(text: &str, min_h: f32) -> f32 {
    let mut lines = 0usize;
    for line in text.lines() {
        let len = line.chars().count();
        lines += (len / 64) + 1;
    }
    let est = lines.max(1) as f32 * 23.0 + 46.0;
    est.clamp(min_h, min_h + 220.0)
}

#[allow(clippy::too_many_arguments)]
pub fn editor<'a>(
    content: &'a Content,
    items: &'a [markdown::Item],
    on_action: impl Fn(text_editor::Action) -> Message + 'a,
    on_format: impl Fn(FormatKind) -> Message + 'a,
    set_mode: impl Fn(bool) -> Message + 'a,
    preview: bool,
    _lang: Lang,
    placeholder: String,
    height: iced::Length,
    field_id: u8,
) -> iced::Element<'a, Message> {
    let effective_height = match height {
        iced::Length::Fixed(min_h) => iced::Length::Fixed(field_height(&content.text(), min_h)),
        other => other,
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
        // Preview is the default state. Clicking directly on the rendered
        // markdown switches the field to edit mode.
        mouse_area(
            container(preview_view(items))
                .width(iced::Length::Fill)
                .height(iced::Length::Fill),
        )
        .on_press(set_mode(false))
        .into()
    } else {
        text_editor(content)
            .placeholder(placeholder)
            .on_action(on_action)
            .style(theme::editor)
            .height(iced::Length::Fill)
            .padding(16)
            .into()
    };

    let mut col = column![].spacing(8);
    if !preview {
        col = col.push(toolbar);
    }
    col = col.push(body);
    let col: Element<'a, Message> = col
        .width(iced::Length::Fill)
        .height(effective_height)
        .into();
    Element::new(FieldBox {
        content: col,
        id: field_id,
    })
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