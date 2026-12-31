use super::{Style, fade};
use iced::advanced::widget::{Tree, tree};
use iced::advanced::{Clipboard, Layout, Renderer as _, Shell, Widget, layout, mouse, renderer};
use iced::{Color, Element, Event, Length, Rectangle, Size};

const WIDE: f32 = 7.0;

pub struct Grip<'a, Message> {
    style: Style,
    value: f32,
    is_right: bool,
    on_drag: Box<dyn Fn(f32) -> Message + 'a>,
}

#[derive(Default)]
struct State {
    held: Option<(f32, f32)>,
}

pub fn grip<'a, Message: 'a>(
    style: Style,
    value: f32,
    is_right: bool,
    on_drag: impl Fn(f32) -> Message + 'a,
) -> Element<'a, Message> {
    Element::new(Grip {
        style,
        value,
        is_right,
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
        Size::new(Length::Fixed(WIDE), Length::Fill)
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(Size::new(WIDE, limits.max().height))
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
                    state.held = Some((point.x, self.value));
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => state.held = None,
            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                if let Some((from, value)) = state.held {
                    let by = if self.is_right {
                        from - position.x
                    } else {
                        position.x - from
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
            mouse::Interaction::ResizingHorizontally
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
        let ground: Color = self.style.background;
        renderer.fill_quad(
            renderer::Quad {
                bounds,
                ..renderer::Quad::default()
            },
            ground,
        );
        let edge = Rectangle {
            x: if self.is_right {
                bounds.x + bounds.width - 1.0
            } else {
                bounds.x
            },
            width: 1.0,
            ..bounds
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
