use super::Message;
use super::sheets::length;
use crate::app::{self, App};
use crate::kit::{Element, Look, input, muted, text_button};
use iced::widget::{Id, column, container, row};
use iced::{Fill, Right};
use quill_book::Degree;
use quill_mate::Lengths;

const WIDE: f32 = 72.0;
const DIGITS: usize = 4;
const FIELDS: [&str; 3] = ["words short", "words medium", "words long"];
pub const LENGTHS: &str = "How many words the AI is asked for in one answer. The numbers can be \
                           changed in \u{201c}How this book is written\u{201d}.";

pub struct Typed([String; 3]);

impl Typed {
    pub fn of(lengths: Lengths) -> Self {
        Self(lengths.words().map(|own| own.to_string()))
    }

    fn set(&mut self, turns: Degree, text: &str) -> Option<usize> {
        let digits = text.chars().filter(char::is_ascii_digit).take(DIGITS);
        let text: String = digits.collect();
        let words = text.parse().ok();
        self.0[turns as usize] = text;
        words
    }

    fn is_fine(&self, turns: Degree) -> bool {
        let words = self.0[turns as usize].parse();
        words.is_ok_and(|words| (Lengths::LEAST..=Lengths::MOST).contains(&words))
    }
}

pub fn hint() -> String {
    format!(
        "Words for one answer of the AI, {} to {}, for all books. A long answer is written in \
         several steps, up to 350 words in one. It can come out shorter or longer.",
        Lengths::LEAST,
        Lengths::MOST
    )
}

impl App {
    pub(super) fn set_words(&mut self, turns: Degree, text: &str) {
        let mut lengths = self.settings.lengths();
        if let Some(words) = self.partner.typed.set(turns, text)
            && lengths.set(turns, words)
        {
            self.settings.answers = lengths.words();
        }
    }

    pub(super) fn reset_words(&mut self) {
        self.settings.answers = Lengths::default().words();
        self.partner.typed = Typed::of(self.settings.lengths());
    }

    pub(super) fn length_rows(&self, now: Degree) -> Element<'_> {
        let style = self.style;
        let typed = &self.partner.typed;
        let wide = WIDE * (style.size / 14.0);
        let parts = Degree::ALL.map(|own| -> Element<'_> {
            let look = if own == now {
                Look::Selected
            } else {
                Look::Outlined
            };
            let message = app::Message::Play(Message::Turns(own));
            let button = text_button(style, length(own), look, Some(message));
            let field = input(
                style,
                Id::new(FIELDS[own as usize]),
                "words",
                &typed.0[own as usize],
                move |text| app::Message::Play(Message::Words(own, text)),
            );
            column![button.width(Fill), field.width(Fill)]
                .spacing(6)
                .width(wide)
                .into()
        });
        let is_fine = Degree::ALL.iter().all(|own| typed.is_fine(*own));
        let unit = if is_fine {
            muted(style, "words")
        } else {
            muted(style, "10 to 2000").color(style.warning)
        };
        let is_first = self.settings.lengths() == Lengths::default();
        let reset = (!is_first).then_some(app::Message::Play(Message::FirstWords));
        let high = (style.size * 1.3 + 12.0).round();
        let end = column![
            container(text_button(style, "Reset", Look::Outlined, reset)).height(high),
            container(unit).center_y(high),
        ];
        row(parts)
            .push(end.spacing(6).align_x(Right).width(Fill))
            .spacing(6)
            .into()
    }
}
