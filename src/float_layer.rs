//! A widget that fills its parent and draws its child at an arbitrary
//! position inside those bounds. Used to render the dragged card "ghost"
//! following the cursor, since iced has no absolute positioning.
//!
//! The child is visual-only: it ignores all events so drop targets below
//! keep working while the ghost is under the cursor.

use iced::advanced::layout::{self, Limits, Node};
use iced::advanced::mouse;
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, Widget};
use iced::advanced::{Clipboard, Layout, Shell};
use iced::event::{self, Event};
use iced::{Element, Length, Point, Rectangle, Size, Vector};

/// Fills the available space and draws `content` with its top-left corner at
/// `position` (clamped inside the bounds). `width` is the desired child width;
/// height is determined by the child's natural size.
pub struct FloatAt<'a, Message, Theme = iced::Theme, Renderer = iced::Renderer> {
    position: Point,
    width: f32,
    content: Element<'a, Message, Theme, Renderer>,
}

impl<'a, Message, Theme, Renderer> FloatAt<'a, Message, Theme, Renderer> {
    pub fn new(
        position: Point,
        width: f32,
        content: Element<'a, Message, Theme, Renderer>,
    ) -> Self {
        Self {
            position,
            width,
            content,
        }
    }
}

impl<'a, Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for FloatAt<'a, Message, Theme, Renderer>
where
    Message: Clone,
    Renderer: renderer::Renderer,
{
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn size_hint(&self) -> Size<Length> {
        self.size()
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn layout(
        &self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let area = limits.max();
        let child_limits = Limits::new(
            Size::ZERO,
            Size::new(self.width, f32::INFINITY),
        );
        let child = self.content.as_widget().layout(
            &mut tree.children[0],
            renderer,
            &child_limits,
        );
        let child_size = child.size();

        let x = self
            .position
            .x
            .clamp(0.0, (area.width - child_size.width).max(0.0));
        let y = self
            .position
            .y
            .clamp(0.0, (area.height - child_size.height).max(0.0));

        Node::with_children(area, vec![child.move_to((x, y))])
    }

    fn operate(
        &self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content.as_widget().operate(
            &mut tree.children[0],
            layout.children().next().unwrap(),
            renderer,
            operation,
        );
    }

    fn on_event(
        &mut self,
        _state: &mut Tree,
        _event: Event,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        _shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) -> event::Status {
        event::Status::Ignored
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout.children().next().unwrap(),
            cursor,
            viewport,
        );
    }

    fn overlay<'b>(
        &'b mut self,
        state: &'b mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut state.children[0],
            layout.children().next().unwrap(),
            renderer,
            translation,
        )
    }
}

impl<'a, Message, Theme, Renderer> From<FloatAt<'a, Message, Theme, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a + Clone,
    Theme: 'a,
    Renderer: 'a + renderer::Renderer,
{
    fn from(area: FloatAt<'a, Message, Theme, Renderer>) -> Self {
        Element::new(area)
    }
}
