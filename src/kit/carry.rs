use super::wrap::{Care, Heard, Hearing, wrap};
use super::{Style, fade, raised};
use iced::advanced::text::{self, Renderer as _};
use iced::advanced::{Renderer as _, mouse, renderer};
use iced::mouse::Button;
use iced::{
    Border, Color, Element, Event, Pixels, Point, Rectangle, Size, Vector, alignment, keyboard,
};
use quill_book::Side;

const FAR: f32 = 6.0;
const LABEL: f32 = 260.0;

struct Grab<Message> {
    lift: Message,
}

#[derive(Default)]
struct Held(Option<Point>);

#[derive(Default)]
struct Over(bool);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Down,
    Across,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Room {
    Shut,
    Inside,
    Beside,
    Any,
}

struct Land<F> {
    style: Style,
    way: Way,
    room: Room,
    on_drop: F,
}

struct Carry<Message> {
    style: Style,
    label: Option<String>,
    drop: Message,
}

impl<Message: Clone> Care<Message> for Grab<Message> {
    type State = Held;

    fn hear(&self, state: &mut Held, heard: Heard<'_, '_, Message>) -> Hearing {
        match heard.event {
            Event::Mouse(mouse::Event::ButtonPressed(Button::Left)) => {
                state.0 = heard.cursor.position_over(heard.bounds);
            }
            Event::Mouse(mouse::Event::ButtonReleased(Button::Left)) => state.0 = None,
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                let from = state.0.zip(heard.cursor.land().position());
                if from.is_some_and(|(from, to)| from.distance(to) > FAR) {
                    state.0 = None;
                    heard.shell.publish(self.lift.clone());
                    return Hearing::LetGo;
                }
            }
            _ => {}
        }
        Hearing::Pass
    }
}

impl<F> Land<F> {
    fn side(&self, bounds: Rectangle, cursor: mouse::Cursor) -> Option<Side> {
        let point = cursor.position_over(bounds)?;
        let part = match self.way {
            Way::Down => (point.y - bounds.y) / bounds.height,
            Way::Across => (point.x - bounds.x) / bounds.width,
        };
        let is_first = part < 0.5;
        let beside = if is_first { Side::Before } else { Side::After };
        match self.room {
            Room::Shut => None,
            Room::Inside => Some(Side::Inside),
            Room::Beside => Some(beside),
            Room::Any if (0.3..=0.7).contains(&part) => Some(Side::Inside),
            Room::Any => Some(beside),
        }
    }
}

impl<Message, F: Fn(Side) -> Message> Care<Message> for Land<F> {
    type State = Over;

    fn hear(&self, state: &mut Self::State, heard: Heard<'_, '_, Message>) -> Hearing {
        if self.room == Room::Shut {
            return Hearing::Pass;
        }
        let side = self.side(heard.bounds, heard.cursor);
        match heard.event {
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                if side.is_some() || state.0 {
                    heard.shell.request_redraw();
                }
                state.0 = side.is_some();
            }
            Event::Mouse(mouse::Event::ButtonReleased(Button::Left)) => {
                if let Some(side) = side {
                    heard.shell.publish((self.on_drop)(side));
                }
            }
            _ => {}
        }
        Hearing::Pass
    }

    fn paint(
        &self,
        _state: &Self::State,
        renderer: &mut iced::Renderer,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) {
        let Some(side) = self.side(bounds, cursor) else {
            return;
        };
        let accent = self.style.mark;
        let is_after = side == Side::After;
        let (shape, fill, edge) = match (side, self.way) {
            (Side::Inside, _) => (bounds, fade(accent, 0.12), accent),
            (_, Way::Down) => {
                let y = bounds.y + if is_after { bounds.height - 1.0 } else { -1.0 };
                let shape = Rectangle {
                    y,
                    height: 2.0,
                    ..bounds
                };
                (shape, accent, Color::TRANSPARENT)
            }
            (_, Way::Across) => {
                let x = bounds.x + if is_after { bounds.width + 3.0 } else { -5.0 };
                let shape = Rectangle {
                    x,
                    width: 2.0,
                    ..bounds
                };
                (shape, accent, Color::TRANSPARENT)
            }
        };
        let around = shape.expand(1.0);
        renderer.with_layer(around, |renderer| {
            let border = Border {
                color: edge,
                width: 1.0,
                radius: if side == Side::Inside {
                    self.style.radius.into()
                } else {
                    1.0.into()
                },
            };
            let quad = renderer::Quad {
                bounds: shape,
                border,
                ..renderer::Quad::default()
            };
            renderer.fill_quad(quad, fill);
        });
    }
}

impl<Message: Clone> Care<Message> for Carry<Message> {
    type State = ();

    fn hear(&self, (): &mut (), heard: Heard<'_, '_, Message>) -> Hearing {
        let is_key = matches!(
            heard.event,
            Event::Keyboard(keyboard::Event::KeyPressed { .. })
        );
        if self.label.is_some() && is_key {
            heard.shell.publish(self.drop.clone());
            heard.shell.capture_event();
            return Hearing::Keep;
        }
        Hearing::Pass
    }

    fn end(&self, heard: Heard<'_, '_, Message>) {
        if self.label.is_none() {
            return;
        }
        match heard.event {
            Event::Mouse(mouse::Event::ButtonReleased(Button::Left)) => {
                heard.shell.publish(self.drop.clone());
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) => heard.shell.request_redraw(),
            _ => {}
        }
    }

    fn paint(
        &self,
        (): &(),
        renderer: &mut iced::Renderer,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) {
        let (Some(label), Some(point)) = (&self.label, cursor.land().position()) else {
            return;
        };
        let style = self.style;
        let wide = label.chars().count() as f32 * style.size * 0.56 + 24.0;
        let card = Rectangle::new(
            point + Vector::new(14.0, 10.0),
            Size::new(wide.min(LABEL), style.size * 2.0),
        );
        let look = raised(style);
        renderer.with_layer(bounds, |renderer| {
            let quad = renderer::Quad {
                bounds: card,
                border: look.border,
                shadow: look.shadow,
                snap: true,
            };
            renderer.fill_quad(quad, style.raised);
            let inside = card.shrink([0.0, 12.0]);
            let text = text::Text {
                content: label.clone(),
                bounds: inside.size(),
                size: Pixels(style.size),
                line_height: text::LineHeight::default(),
                font: style.font,
                align_x: text::Alignment::Left,
                align_y: alignment::Vertical::Center,
                shaping: text::Shaping::Advanced,
                wrapping: text::Wrapping::None,
            };
            let start = Point::new(inside.x, card.center_y());
            renderer.fill_text(text, start, style.text, inside);
        });
    }

    fn pointer(&self, (): &(), _is_over: bool) -> Option<mouse::Interaction> {
        self.label.as_ref().map(|_| mouse::Interaction::Grabbing)
    }
}

pub fn grab<'a, Message: Clone + 'a>(
    content: impl Into<Element<'a, Message>>,
    lift: Message,
) -> Element<'a, Message> {
    wrap(content, Grab { lift })
}

pub fn land<'a, Message: 'a>(
    style: Style,
    content: impl Into<Element<'a, Message>>,
    way: Way,
    room: Room,
    on_drop: impl Fn(Side) -> Message + 'a,
) -> Element<'a, Message> {
    let land = Land {
        style,
        way,
        room,
        on_drop,
    };
    wrap(content, land)
}

pub fn carry<'a, Message: Clone + 'a>(
    style: Style,
    content: impl Into<Element<'a, Message>>,
    label: Option<String>,
    drop: Message,
) -> Element<'a, Message> {
    wrap(content, Carry { style, label, drop })
}
