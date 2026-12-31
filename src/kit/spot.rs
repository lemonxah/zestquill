use super::wrap::{Care, Heard, Hearing, wrap};
use iced::advanced::mouse::{self, Button};
use iced::{Element, Event, Point};

struct Spot<F> {
    is_left: bool,
    on_press: F,
}

impl<Message, F: Fn(Point) -> Message> Care<Message> for Spot<F> {
    type State = ();

    fn hear(&self, (): &mut (), heard: Heard<'_, '_, Message>) -> Hearing {
        let Event::Mouse(mouse::Event::ButtonPressed(button)) = heard.event else {
            return Hearing::Pass;
        };
        let is_wanted = *button == Button::Right || self.is_left && *button == Button::Left;
        let Some(point) = heard.cursor.position_over(heard.bounds) else {
            return Hearing::Pass;
        };
        if !is_wanted {
            return Hearing::Pass;
        }
        heard.shell.publish((self.on_press)(point));
        heard.shell.capture_event();
        Hearing::Keep
    }
}

pub fn spot<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
    is_left: bool,
    on_press: impl Fn(Point) -> Message + 'a,
) -> Element<'a, Message> {
    wrap(content, Spot { is_left, on_press })
}
