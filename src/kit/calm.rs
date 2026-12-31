use super::wrap::{Care, Heard, Hearing, wrap};
use iced::advanced::mouse;
use iced::{Element, Event};

struct Calm;

impl<Message> Care<Message> for Calm {
    type State = ();

    fn hear(&self, (): &mut (), heard: Heard<'_, '_, Message>) -> Hearing {
        match heard.event {
            Event::Mouse(mouse::Event::WheelScrolled { .. }) => Hearing::Keep,
            _ => Hearing::Pass,
        }
    }
}

pub fn calm<'a, Message: 'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    wrap(content, Calm)
}
