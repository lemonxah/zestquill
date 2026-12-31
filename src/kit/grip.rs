use super::{Style, fade};
use iced::advanced::widget::{Tree, tree};
use iced::advanced::{Clipboard, Layout, Renderer as _, Shell, Widget, layout, mouse, renderer};
use iced::{Color, Element, Event, Length, Rectangle, Size};

pub const GRIP: f32 = 7.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    Left,
    Right,
    Below,
}

pub struct Grip<'a, Message> {
    style: Style,
    value: f32,
    panel: Panel,
    on_drag: Box<dyn Fn(f32) -> Message + 'a>,
}

#[derive(Default)]
struct State {
    held: Option<(iced::Point, f32)>,
}

pub fn grip<'a, Message: 'a>(
    style: Style,
    value: f32,
    panel: Panel,
    on_drag: impl Fn(f32) -> Message + 'a,
) -> Element<'a, Message> {
    Element::new(Grip {
        style,
        value,
        panel,
        on_drag: Box::new(on_drag),
    })
}

impl<Message> Widget<Message, iced::Theme, iced::Renderer> for Grip<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn size(&self) -> Size<Length> {
        match self.panel {
            Panel::Below => Size::new(Length::Fill, Length::Fixed(GRIP)),
            _ => Size::new(Length::Fixed(GRIP), Length::Fill),
        }
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let most = limits.max();
        layout::Node::new(match self.panel {
            Panel::Below => Size::new(most.width, GRIP),
            _ => Size::new(GRIP, most.height),
        })
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &iced::Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<State>();
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if let Some(point) = cursor.position()
                    && cursor.is_over(layout.bounds())
                {
                    state.held = Some((point, self.value));
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => state.held = None,
            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                if let Some((from, value)) = state.held {
                    let by = match self.panel {
                        Panel::Left => position.x - from.x,
                        Panel::Right => from.x - position.x,
                        Panel::Below => from.y - position.y,
                    };
                    shell.publish((self.on_drag)(value + by));
                    shell.capture_event();
                }
            }
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let is_held = tree.state.downcast_ref::<State>().held.is_some();
        if is_held || cursor.is_over(layout.bounds()) {
            match self.panel {
                Panel::Below => mouse::Interaction::ResizingVertically,
                _ => mouse::Interaction::ResizingHorizontally,
            }
        } else {
            mouse::Interaction::default()
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        _theme: &iced::Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let is_held = tree.state.downcast_ref::<State>().held.is_some();
        let is_lit = is_held || cursor.is_over(bounds);
        let ground: Color = self.style.sidebar;
        renderer.fill_quad(
            renderer::Quad {
                bounds,
                ..renderer::Quad::default()
            },
            ground,
        );
        let edge = match self.panel {
            Panel::Left => Rectangle {
                x: bounds.x + bounds.width - 1.0,
                width: 1.0,
                ..bounds
            },
            Panel::Right => Rectangle {
                width: 1.0,
                ..bounds
            },
            Panel::Below => Rectangle {
                height: 1.0,
                ..bounds
            },
        };
        let colour = if is_lit {
            fade(self.style.accent, 0.8)
        } else {
            self.style.border
        };
        renderer.fill_quad(
            renderer::Quad {
                bounds: edge,
                ..renderer::Quad::default()
            },
            colour,
        );
    }
}
