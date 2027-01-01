use super::Message as Own;
use crate::app::Message;
use crate::kit::Element;
use iced::advanced::widget::operation::Scrollable;
use iced::advanced::widget::operation::scrollable::RelativeOffset;
use iced::advanced::widget::{Id, Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, mouse, overlay, renderer};
use iced::{Event, Length, Rectangle, Size, Vector};

struct Follow<'a> {
    content: Element<'a>,
    is_at_end: bool,
}

#[derive(Default)]
struct State {
    offset: f32,
    heights: [f32; 2],
}

struct ToEnd<'a> {
    heights: &'a mut [f32; 2],
    is_at_end: bool,
}

impl Operation for ToEnd<'_> {
    fn traverse(&mut self, _operate: &mut dyn FnMut(&mut dyn Operation)) {}

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        bounds: Rectangle,
        content: Rectangle,
        _translation: Vector,
        state: &mut dyn Scrollable,
    ) {
        let heights = [bounds.height, content.height];
        let is_other = std::mem::replace(self.heights, heights) != heights;
        if is_other && self.is_at_end {
            state.snap_to(RelativeOffset {
                x: None,
                y: Some(1.0),
            });
        }
    }
}

pub fn follow<'a>(content: impl Into<Element<'a>>, is_at_end: bool) -> Element<'a> {
    Element::new(Follow {
        content: content.into(),
        is_at_end,
    })
}

impl Follow<'_> {
    fn is_news(&mut self, state: &mut State, message: &mut Message) -> bool {
        let Message::Play(Own::At(offset, is_near)) = message else {
            return true;
        };
        let is_at_end = *is_near || self.is_at_end && *offset >= state.offset;
        let is_moved = !is_at_end && *offset != state.offset;
        let is_changed = self.is_at_end != is_at_end;
        (state.offset, self.is_at_end, *is_near) = (*offset, is_at_end, is_at_end);
        is_moved || is_changed
    }
}

impl Widget<Message, iced::Theme, iced::Renderer> for Follow<'_> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let content = self.content.as_widget_mut();
        let node = content.layout(&mut tree.children[0], renderer, limits);
        let mut to_end = ToEnd {
            heights: &mut tree.state.downcast_mut::<State>().heights,
            is_at_end: self.is_at_end,
        };
        let inside = &mut tree.children[0];
        content.operate(inside, Layout::new(&node), renderer, &mut to_end);
        node
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let content = self.content.as_widget_mut();
        content.operate(&mut tree.children[0], layout, renderer, operation);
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
        let mut messages = Vec::new();
        let mut inner = Shell::new(&mut messages);
        if shell.is_event_captured() {
            inner.capture_event();
        }
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            &mut inner,
            viewport,
        );
        if inner.is_event_captured() {
            shell.capture_event();
        }
        if inner.is_layout_invalid() {
            shell.invalidate_layout();
        }
        if inner.are_widgets_invalid() {
            shell.invalidate_widgets();
        }
        shell.request_redraw_at(inner.redraw_request());
        shell.request_input_method(inner.input_method());
        let state = tree.state.downcast_mut::<State>();
        messages.retain_mut(|message| self.is_news(state, message));
        for message in messages {
            shell.publish(message);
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
        let content = self.content.as_widget();
        content.mouse_interaction(&tree.children[0], layout, cursor, viewport, renderer)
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
        let (inside, content) = (&tree.children[0], self.content.as_widget());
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
        let (inside, content) = (&mut tree.children[0], self.content.as_widget_mut());
        content.overlay(inside, layout, renderer, viewport, translation)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(list: &mut Follow<'_>, state: &mut State, offset: f32, is_near: bool) -> Option<bool> {
        let mut message = Message::Play(Own::At(offset, is_near));
        let is_news = list.is_news(state, &mut message);
        let Message::Play(Own::At(_, is_at_end)) = message else {
            panic!("another message");
        };
        is_news.then_some(is_at_end)
    }

    #[test]
    fn only_what_the_reader_does_is_told() {
        let mut state = State::default();
        let mut list = Follow {
            content: iced::widget::space().into(),
            is_at_end: true,
        };
        for offset in [100.0, 104.0, 140.0] {
            assert_eq!(told(&mut list, &mut state, offset, true), None);
        }
        assert_eq!(told(&mut list, &mut state, 170.0, false), None);
        assert_eq!(told(&mut list, &mut state, 120.0, false), Some(false));
        assert_eq!(told(&mut list, &mut state, 120.0, false), None);
        assert_eq!(told(&mut list, &mut state, 130.0, false), Some(false));
        assert_eq!(told(&mut list, &mut state, 180.0, true), Some(true));
        assert_eq!(told(&mut list, &mut state, 184.0, true), None);
        assert!(list.is_news(&mut state, &mut Message::Nothing));
    }
}
