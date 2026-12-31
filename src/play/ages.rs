use super::{Message, seat::Tab};
use crate::app::{self, App};
use crate::kit::{Element, Look, SMALL, input, label, text_button, wrapped};
use crate::view::popups::{sheet, title};
use iced::widget::{Id, column, container, row};
use iced::{Center, Fill, Right};
use quill_book::Field;

const ABOUT: &str = "An intimate scene is only told of grown-ups, 18 or older. You brought these \
                     people into the story, so only you know how old they are. The age is kept on \
                     the card of the character.";
const DIGITS: usize = 4;

impl App {
    pub(super) fn set_age(&mut self, name: &str, text: &str) {
        let digits = text.chars().filter(char::is_ascii_digit).take(DIGITS);
        let digits: String = digits.collect();
        let Some(project) = &mut self.project else {
            return;
        };
        project.change_things(|book| {
            if let Some(card) = book.stage.card_mut(name) {
                card.set(Field::Age, &digits);
                card.is_kept = true;
            }
        });
        let seat = self.partner.seat.as_mut();
        let Some(seat) = seat else {
            return;
        };
        let has_age = |name: &String| {
            let card = project.book.stage.card(name);
            card.is_none_or(|card| card.age.is_some())
        };
        if seat.ages.iter().all(has_age) {
            seat.story.trouble = None;
        }
    }

    pub(crate) fn ages_sheet(&self) -> Element<'_> {
        let style = self.style;
        let seat = self.partner.seat.as_ref();
        let names = seat.map(|seat| &seat.ages[..]).unwrap_or_default();
        let stage = self.project.as_ref().map(|project| &project.book.stage);
        let rows = names.iter().enumerate().map(|(place, name)| {
            let age = stage.and_then(|stage| stage.card(name)?.age);
            let age = age.map(|age| age.to_string()).unwrap_or_default();
            let id = Id::from(format!("age {place}"));
            let field = input(style, id, "Age", &age, move |text| {
                app::Message::Play(Message::Age(name.clone(), text))
            });
            let name = container(label(style, name.as_str())).width(Fill);
            row![name, field.width(style.size * 6.0)]
                .align_y(Center)
                .spacing(12)
                .into()
        });
        let about = wrapped(style, ABOUT)
            .size(style.size * SMALL)
            .color(style.muted);
        let done = text_button(style, "Done", Look::Primary, Some(app::Message::Close));
        let parts = column![
            title(style, "How old are they?"),
            about,
            column(rows).spacing(8),
            container(done).width(Fill).align_x(Right),
        ];
        sheet(style, 420.0, parts.spacing(14))
    }

    pub(super) fn asks_ages(&self, tab: Tab) -> bool {
        let seat = self.partner.seat.as_ref();
        tab == Tab::Story && seat.is_some_and(|seat| !seat.ages.is_empty())
    }
}
