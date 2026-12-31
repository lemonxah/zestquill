use super::wrap::{Care, Heard, Hearing, wrap};
use iced::keyboard::Event::KeyPressed;
use iced::{Element, Event};

struct Hush(bool);

impl<Message> Care<Message> for Hush {
    type State = ();

    fn hear(&self, (): &mut (), heard: Heard<'_, '_, Message>) -> Hearing {
        let is_typed = matches!(
            heard.event,
            Event::Keyboard(KeyPressed { .. }) | Event::InputMethod(_)
        );
        if self.0 && is_typed {
            Hearing::Keep
        } else {
            Hearing::Pass
        }
    }
}

pub fn hushed<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
    is_quiet: bool,
) -> Element<'a, Message> {
    wrap(content, Hush(is_quiet))
}
