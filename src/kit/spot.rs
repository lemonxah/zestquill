use super::wrap::{Care, Heard, Hearing, wrap};
use iced::advanced::mouse::{self, Button};
use iced::{Element, Event, Point};

struct Spot<F> {
    is_left: bool,
    on_press: F,
}

impl<F> Spot<F> {
    fn press<Message>(&self, heard: Heard<'_, '_, Message>) -> bool
    where
        F: Fn(Point) -> Message,
    {
        let Event::Mouse(mouse::Event::ButtonPressed(button)) = heard.event else {
            return false;
        };
        let is_wanted = *button == Button::Right || self.is_left && *button == Button::Left;
        let point = heard.cursor.position_over(heard.bounds);
        let Some(point) = point.filter(|_| is_wanted) else {
            return false;
        };
        heard.shell.publish((self.on_press)(point));
        heard.shell.capture_event();
        true
    }
}

impl<Message, F: Fn(Point) -> Message> Care<Message> for Spot<F> {
    type State = ();

    fn hear(&self, (): &mut (), heard: Heard<'_, '_, Message>) -> Hearing {
        if self.is_left && self.press(heard) {
            Hearing::Keep
        } else {
            Hearing::Pass
        }
    }

    fn end(&self, heard: Heard<'_, '_, Message>) {
        if !self.is_left && !heard.shell.is_event_captured() {
            self.press(heard);
        }
    }
}

pub fn spot<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
    is_left: bool,
    on_press: impl Fn(Point) -> Message + 'a,
) -> Element<'a, Message> {
    wrap(content, Spot { is_left, on_press })
}
