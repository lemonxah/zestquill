use super::wrap::{Care, Heard, Hearing, wrap};
use iced::advanced::mouse;
use iced::{Element, Event, Point};
use std::cell::Cell;

struct Aim<'a>(&'a Cell<Option<Point>>);

impl<Message> Care<Message> for Aim<'_> {
    type State = ();

    fn hear(&self, (): &mut (), heard: Heard<'_, '_, Message>) -> Hearing {
        if matches!(heard.event, Event::Mouse(mouse::Event::ButtonPressed(_))) {
            self.0.set(heard.cursor.position());
        }
        Hearing::Pass
    }
}

pub fn aimed<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
    aim: &'a Cell<Option<Point>>,
) -> Element<'a, Message> {
    wrap(content, Aim(aim))
}
