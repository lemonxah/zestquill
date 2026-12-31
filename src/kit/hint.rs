use iced::advanced::widget::{Operation, Tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, mouse, overlay, renderer};
use iced::widget::{space, tooltip};
use iced::{Element, Event, Fill, Length, Rectangle, Size, Vector};
use std::time::Duration;

const WAIT: Duration = Duration::from_millis(500);

struct Hint<'a, Message> {
    content: Element<'a, Message>,
    words: Element<'a, Message>,
}

pub fn hint<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
    words: impl Into<Element<'a, Message>>,
    side: tooltip::Position,
) -> Element<'a, Message> {
    let place = space().width(Fill).height(Fill);
    Element::new(Hint {
        content: content.into(),
        words: tooltip(place, words, side).gap(4).delay(WAIT).into(),
    })
}

impl<Message> Widget<Message, iced::Theme, iced::Renderer> for Hint<'_, Message> {
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content), Tree::new(&self.words)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[&self.content, &self.words]);
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let content = self.content.as_widget_mut();
        let content = content.layout(&mut tree.children[0], renderer, limits);
        let size = content.size();
        let same = layout::Limits::new(size, size);
        let words = self.words.as_widget_mut();
        let words = words.layout(&mut tree.children[1], renderer, &same);
        layout::Node::with_children(size, vec![content, words])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let content = self.content.as_widget_mut();
        content.operate(&mut tree.children[0], layout.child(0), renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let parts = [&mut self.content, &mut self.words];
        let places = tree.children.iter_mut().zip(layout.children());
        for (part, (inside, layout)) in parts.into_iter().zip(places) {
            part.as_widget_mut().update(
                inside, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let (inside, layout) = (&tree.children[0], layout.child(0));
        let content = self.content.as_widget();
        content.mouse_interaction(inside, layout, cursor, viewport, renderer)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let (inside, layout) = (&tree.children[0], layout.child(0));
        let content = self.content.as_widget();
        content.draw(inside, renderer, theme, style, layout, cursor, viewport);
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, iced::Theme, iced::Renderer>> {
        let [inside, beside] = tree.children.as_mut_slice() else {
            return None;
        };
        let content = self.content.as_widget_mut();
        let opened = content.overlay(inside, layout.child(0), renderer, viewport, translation);
        opened.or_else(|| {
            let words = self.words.as_widget_mut();
            words.overlay(beside, layout.child(1), renderer, viewport, translation)
        })
    }
}
