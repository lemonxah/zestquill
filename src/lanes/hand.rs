use super::board::Board;
use super::menu::Aim;
use super::words::Words;
use super::{Act, Hit};
use crate::app::Message;
use crate::app::carry::{Thing, lift};
use crate::app::popup::Target;
use iced::advanced::Shell;
use iced::advanced::mouse::{self, Button, Cursor, Interaction, ScrollDelta};
use iced::keyboard::Modifiers;
use iced::{Event, Point, Rectangle, Vector, keyboard};
use quill_book::lanes::What;

const NOTCH: f32 = 60.0;
const ZOOM: f32 = 1.12;
const FAR: f32 = 6.0;

#[derive(Default)]
pub struct Hand {
    pub words: Words,
    keys: Modifiers,
    pulled: Option<Point>,
    slid: Option<(bool, Point)>,
    held: Option<(Point, Hit)>,
}

impl Board {
    fn wheel(&self, delta: ScrollDelta, keys: Modifiers, at: Option<Point>) -> Act {
        let by = match delta {
            ScrollDelta::Lines { x, y } => Vector::new(x, y) * NOTCH,
            ScrollDelta::Pixels { x, y } => Vector::new(x, y),
        };
        if keys.command() {
            return Act::Zoom(ZOOM.powf(by.y / NOTCH), at);
        }
        let sight = self.sight;
        let is_flat = sight.whole().height <= sight.body().height;
        let is_across = (keys.shift() || is_flat) && by.x == 0.0;
        let by = if is_across {
            Vector::new(by.y, 0.0)
        } else {
            by
        };
        Act::Scroll(by * -1.0)
    }

    fn moved(&self, hand: &mut Hand, over: Option<Point>, cursor: Cursor) -> Option<Message> {
        let to = cursor.land().position()?;
        if let Some(from) = hand.pulled {
            hand.pulled = Some(to);
            return Some(Message::Lanes(Act::Scroll(from - to)));
        }
        if let Some((is_across, from)) = hand.slid {
            hand.slid = Some((is_across, to));
            let by = self.sight.slid(is_across, to - from);
            return Some(Message::Lanes(Act::Scroll(by)));
        }
        if let Some((from, hit)) = hand.held {
            let is_far = from.distance(to) > FAR;
            let thing = match hit {
                Hit::Mark(What::Event(id)) => Thing::Note(id),
                Hit::Mark(What::Point(id)) => Thing::Point(id),
                Hit::Line(_) => return None,
            };
            return is_far.then(|| {
                hand.held = None;
                lift(thing)
            });
        }
        let hit = over.and_then(|point| self.hit(point, &hand.words));
        (hit != self.over).then_some(Message::Lanes(Act::Over(hit)))
    }

    fn pressed(&self, hand: &mut Hand, point: Point, cursor: Cursor) {
        let bars = self.sight.bars();
        let is_on = |bar: Option<Rectangle>| bar.is_some_and(|bar| bar.contains(point));
        let position = cursor.position().unwrap_or(point);
        if let Some(place) = bars.into_iter().position(is_on) {
            hand.slid = Some((place == 0, position));
        } else if let Some(hit) = self.hit(point, &hand.words) {
            hand.held = Some((position, hit));
        } else if self.sight.body().contains(point) {
            hand.pulled = Some(position);
        }
    }

    fn released(&self, hand: &mut Hand, over: Option<Point>) -> Option<Message> {
        (hand.pulled, hand.slid) = (None, None);
        if let Some((_, hit)) = hand.held.take() {
            return Some(Message::Lanes(Act::Click(hit)));
        }
        let (_, spot) = self.goal(over?)?;
        Some(Message::Lanes(Act::Put(self.lifted?, spot)))
    }

    fn asked(&self, hand: &Hand, point: Point, cursor: Cursor) -> Option<Message> {
        let target = match self.hit(point, &hand.words) {
            Some(Hit::Mark(What::Event(id))) => Target::Lanes(Aim::Event(id)),
            Some(Hit::Mark(What::Point(id))) => Target::Point(id),
            Some(Hit::Line(id)) => Target::Lanes(Aim::Line(id)),
            None => Target::Lanes(Aim::Free(self.spot(point)?.1)),
        };
        Some(Message::Menu(target, cursor.position()?))
    }

    fn touched(
        &self,
        hand: &mut Hand,
        event: &mouse::Event,
        over: Option<Point>,
        cursor: Cursor,
    ) -> Option<(Message, bool)> {
        let taken = |message: Option<Message>| message.map(|own| (own, true));
        match event {
            mouse::Event::CursorMoved { .. } => {
                self.moved(hand, over, cursor).map(|own| (own, false))
            }
            mouse::Event::CursorLeft => {
                let is_over = self.over.is_some();
                is_over.then_some((Message::Lanes(Act::Over(None)), false))
            }
            mouse::Event::ButtonPressed(Button::Middle) => {
                hand.pulled = over.and(cursor.position());
                None
            }
            mouse::Event::ButtonPressed(Button::Left) => {
                self.pressed(hand, over?, cursor);
                None
            }
            mouse::Event::ButtonPressed(Button::Right) => taken(self.asked(hand, over?, cursor)),
            mouse::Event::ButtonReleased(Button::Middle) => {
                hand.pulled = None;
                None
            }
            mouse::Event::ButtonReleased(Button::Left) => {
                self.released(hand, over).map(|own| (own, false))
            }
            mouse::Event::WheelScrolled { delta } => {
                over?;
                let act = self.wheel(*delta, hand.keys, over);
                taken(Some(Message::Lanes(act)))
            }
            _ => None,
        }
    }

    pub fn hear(
        &self,
        hand: &mut Hand,
        event: &Event,
        bounds: Rectangle,
        cursor: Cursor,
        shell: &mut Shell<'_, Message>,
    ) {
        let heard = match event {
            Event::Keyboard(keyboard::Event::ModifiersChanged(keys)) => {
                hand.keys = *keys;
                None
            }
            Event::Mouse(event) => self.touched(hand, event, cursor.position_in(bounds), cursor),
            Event::Window(iced::window::Event::RedrawRequested(_)) => {
                let is_new = self.sight.size != bounds.size();
                let size = Message::Lanes(Act::Size(bounds.size()));
                is_new.then_some((size, false))
            }
            _ => None,
        };
        if let Some((message, is_taken)) = heard {
            shell.publish(message);
            if is_taken {
                shell.capture_event();
            }
        }
    }

    pub fn pointer(&self, hand: &Hand, bounds: Rectangle, cursor: Cursor) -> Interaction {
        if hand.pulled.is_some() || self.lifted.is_some() {
            return Interaction::Grabbing;
        }
        let point = cursor.position_in(bounds);
        match point.and_then(|point| self.hit(point, &hand.words)) {
            Some(_) => Interaction::Pointer,
            None => Interaction::None,
        }
    }
}
