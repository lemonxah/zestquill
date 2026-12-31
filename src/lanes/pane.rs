use super::board::Board;
use super::hand::Hand;
use super::paint::layers;
use crate::app::Message;
use iced::advanced::graphics::geometry::Renderer as _;
use iced::advanced::widget::{Tree, tree};
use iced::advanced::{Clipboard, Layout, Renderer as _, Shell, Widget, layout, mouse, renderer};
use iced::window::Event::RedrawRequested;
use iced::{Element, Event, Fill, Length, Rectangle, Renderer, Size, Theme, Vector};

pub struct Pane(pub Board);

#[derive(Default)]
struct State {
    hand: Hand,
    pointer: Option<mouse::Interaction>,
}

impl Widget<Message, Theme, Renderer> for Pane {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(Fill, Fill)
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::atomic(limits, Fill, Fill)
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let state = tree.state.downcast_mut::<State>();
        self.0.hear(&mut state.hand, event, bounds, cursor, shell);
        let pointer = Some(self.0.pointer(&state.hand, bounds, cursor));
        if matches!(event, Event::Window(RedrawRequested(_))) {
            state.pointer = pointer;
        } else if state.pointer != pointer {
            shell.request_redraw();
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        let state = tree.state.downcast_ref::<State>();
        self.0.pointer(&state.hand, layout.bounds(), cursor)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        if bounds.width < 1.0 || bounds.height < 1.0 {
            return;
        }
        let state = tree.state.downcast_ref::<State>();
        let own = self.0.sized(bounds.size());
        let layers = layers(
            &own,
            &state.hand.words,
            cursor.position_in(bounds),
            renderer,
        );
        let start = Vector::new(bounds.x, bounds.y);
        renderer.with_translation(start, |renderer| {
            for (part, picture) in layers {
                renderer.with_layer(part, |renderer| renderer.draw_geometry(picture));
            }
        });
    }
}

impl From<Pane> for Element<'_, Message> {
    fn from(pane: Pane) -> Self {
        Self::new(pane)
    }
}
