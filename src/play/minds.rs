use super::{Message, Partner};
use crate::app::{self, App};
use crate::kit::{
    Element, Look, SMALL, clipped, label, line, muted, scroll, small, symbol_button, text_button,
    wrapped,
};
use crate::settings::Settings;
use crate::view::popups::{sheet, title};
use iced::widget::{Column, column, container, row, space};
use iced::{Center, Fill, Right};
use quill_book::Book;
use quill_local::{Mind, State, States};
use quill_mate::Job;

const ROOM: f32 = 11.5;
pub(super) const NO_PROGRAM: &str =
    "The program \u{201c}ollama\u{201d} is missing. Install the package.";
pub(super) const NO_MIND: &str = "There is no model on this computer yet that could answer.";
const AROUND: f32 = 13.0;
const WIDE: f32 = 1040.0;
const NARROW: f32 = 620.0;
const HERE: &str = "Nothing that these models get leaves this computer. They also read the text, \
                    take the notes and check the answers, whoever writes. \u{201c}Check against the \
                    book\u{201d}, \u{201c}Check facts\u{201d} and the import of lore use Mistral Nemo if it is here, \
                    because it found more in tests. While a game holds the graphics card, they wait.";
const LEAST: f32 = 12.0;

pub fn ready(states: &States, settings: &Settings) -> Option<Mind> {
    let is_ready = |mind: &Mind| states[*mind as usize].is_ready();
    let chosen = settings.mind.filter(is_ready);
    chosen.or_else(|| order().into_iter().find(is_ready))
}

pub fn judge(states: &States, settings: &Settings) -> Option<Mind> {
    let best = Some(Mind::Nemo).filter(|mind| states[*mind as usize].is_ready());
    best.or_else(|| ready(states, settings))
}

fn order() -> Vec<Mind> {
    let mut minds = Mind::ALL.to_vec();
    minds.reverse();
    minds
}

fn gigabytes(bytes: u64) -> String {
    format!("{:.1} GB", bytes as f64 / 1e9)
}

pub enum Need {
    Program,
    Coming(Mind, u8),
    Mind,
}

impl Partner {
    pub fn mind(&self, settings: &Settings) -> Option<Mind> {
        ready(&self.states, settings)
    }

    pub fn judge(&self, settings: &Settings) -> Option<Mind> {
        judge(&self.states, settings)
    }

    pub fn need(&self, settings: &Settings, book: &Book) -> Option<Need> {
        if self.writers(settings, book).program.is_some() {
            return None;
        }
        self.need_here(settings)
    }

    fn need_here(&self, settings: &Settings) -> Option<Need> {
        if self.mind(settings).is_some() {
            return (!self.has_program).then_some(Need::Program);
        }
        let coming = Mind::ALL.into_iter().zip(self.states);
        let mut coming = coming.filter_map(|(mind, state)| match state {
            State::Coming(percent) => Some(Need::Coming(mind, percent)),
            _ => None,
        });
        Some(coming.next_back().unwrap_or(Need::Mind))
    }

    pub(crate) fn lack(&self, settings: &Settings) -> Option<String> {
        self.need_here(settings).map(|need| match need {
            Need::Program => NO_PROGRAM.into(),
            Need::Coming(mind, percent) => {
                format!("{} is downloaded: {percent} %", mind.entry().name)
            }
            Need::Mind => NO_MIND.into(),
        })
    }
}

impl App {
    fn mind_buttons(&self, mind: Mind) -> Element<'_> {
        let style = self.style;
        let partner = &self.partner;
        let button = |name: String, look: Look, message: Option<Message>| {
            text_button(style, name, look, message.map(app::Message::Play))
        };
        let is_free = !partner.shelf.is_busy();
        let get = || is_free.then_some(Message::Get(mind));
        let state = partner.states[mind as usize];
        let is_used = partner.mind(&self.settings) == Some(mind);
        let buttons = match state {
            State::Missing => row![button("Download".into(), Look::Primary, get())],
            State::Begun(percent) => {
                let name = format!("Go on ({percent} %)");
                row![button(name, Look::Primary, get())]
            }
            State::Coming(percent) => row![
                label(style, format!("{percent} %")),
                button("Stop".into(), Look::Outlined, Some(Message::Halt)),
            ],
            State::Lent | State::Here => {
                let is_doomed = partner.doomed == Some(mind);
                let use_it = if is_used {
                    button("In use".into(), Look::Selected, None)
                } else {
                    let message = (!is_doomed).then_some(Message::Mind(mind));
                    button("Use".into(), Look::Outlined, message)
                };
                let last: Element = if state == State::Lent {
                    space().width(32).into()
                } else if is_doomed {
                    let hint = "Press once more: this model is deleted from the disk";
                    let red = crate::kit::Style {
                        text: style.danger,
                        ..style
                    };
                    let message = Some(app::Message::Play(Message::Remove(mind)));
                    symbol_button(red, "trash-2", hint, false, message)
                } else {
                    let message = Some(app::Message::Play(Message::Doom(mind)));
                    symbol_button(style, "trash-2", "Delete from the disk", false, message)
                };
                row![use_it, last]
            }
        };
        container(buttons.spacing(8).align_y(Center))
            .width(style.size * ROOM)
            .align_x(Right)
            .into()
    }

    fn mind_row(&self, mind: Mind) -> Element<'_> {
        let style = self.style;
        let entry = mind.entry();
        let is_small = self.partner.card.is_some_and(|card| !mind.fits(card));
        let state = self.partner.states[mind as usize];
        let about = match state {
            State::Lent => "Shared with zestmate".into(),
            _ => gigabytes(mind.size()),
        };
        let card = f64::from(entry.on_card) / 1000.0;
        let about = format!("{about}, needs {card:.0} GB on the graphics card");
        let (about, colour) = if is_small {
            let text = format!("{about}. This one has less, so it answers slowly");
            (text, style.warning)
        } else {
            (about, style.muted)
        };
        let texts = column![
            label(style, entry.name).font(style.strong),
            muted(style, entry.good_for).size(style.size * SMALL),
            wrapped(style, about).size(style.size * SMALL).color(colour),
        ];
        row![clipped(texts.spacing(2)), self.mind_buttons(mind)]
            .spacing(10)
            .align_y(Center)
            .height(style.size * 5.6)
            .into()
    }

    pub(crate) fn minds_sheet(&self) -> Element<'_> {
        let style = self.style;
        let is_wide = self.size.width > WIDE * style.size / 14.0 + style.size * 4.0;
        let mut rows = self.part_head("On this computer", HERE, is_wide);
        for mind in order() {
            rows = rows.push(line(style)).push(self.mind_row(mind));
        }
        let trouble = match (&self.partner.refused, self.partner.has_program) {
            (Some(refused), _) => refused.as_str(),
            (None, false) => {
                "The program \u{201c}ollama\u{201d} is needed as well. It is a package."
            }
            (None, true) => "",
        };
        let trouble = wrapped(style, trouble)
            .size(style.size * SMALL)
            .color(style.danger)
            .height(style.size * SMALL * 2.8)
            .width(Fill);
        let (rows, programs) = (rows.spacing(8), self.programs_part(is_wide).spacing(8));
        let parts: Element = if is_wide {
            row![rows, programs].spacing(28).into()
        } else {
            column![rows, programs].spacing(20).into()
        };
        let parts = container(parts).padding(iced::Padding {
            right: 16.0,
            ..iced::Padding::ZERO
        });
        let room = (self.size.height - style.size * AROUND).max(style.size * LEAST);
        let parts = container(scroll(style, parts)).max_height(room);
        let parts = column![title(style, "Who writes"), parts, trouble];
        sheet(style, if is_wide { WIDE } else { NARROW }, parts)
    }

    pub(super) fn part_head<'a>(
        &self,
        name: &'a str,
        about: &'a str,
        is_wide: bool,
    ) -> Column<'a, app::Message> {
        let style = self.style;
        let lines = if is_wide { 4.0 } else { 3.0 };
        let about = wrapped(style, about)
            .size(style.size * SMALL)
            .color(style.muted)
            .width(Fill)
            .height(style.size * SMALL * 1.35 * lines);
        column![label(style, name).font(style.strong), about].width(Fill)
    }

    pub(super) fn mind_name(&self) -> Element<'_> {
        let style = self.style;
        let writers = self.writers();
        let who = writers.of(Job::Tell, true);
        let name = who.map_or("Nobody yet", |who| who.name());
        let choose = Some(app::Message::Play(Message::Minds));
        let choose = text_button(style, "Choose", Look::Outlined, choose);
        row![clipped(small(style, name).size(style.size)), choose]
            .spacing(8)
            .align_y(Center)
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_chosen_model_writes_and_otherwise_the_first_one_that_is_there() {
        let mut states = States::default();
        let mut settings = Settings::default();
        assert_eq!(ready(&states, &settings), None);
        states[Mind::Bolt as usize] = State::Lent;
        assert_eq!(ready(&states, &settings), Some(Mind::Bolt));
        states[Mind::Nemo as usize] = State::Here;
        assert_eq!(ready(&states, &settings), Some(Mind::Nemo));
        settings.mind = Some(Mind::Rocinante);
        assert_eq!(ready(&states, &settings), Some(Mind::Nemo));
        states[Mind::Rocinante as usize] = State::Coming(99);
        assert_eq!(ready(&states, &settings), Some(Mind::Nemo));
        states[Mind::Rocinante as usize] = State::Here;
        assert_eq!(ready(&states, &settings), Some(Mind::Rocinante));
        assert_eq!(order().len(), Mind::ALL.len());
    }

    #[test]
    fn the_checks_use_the_model_that_finds_more() {
        let settings = Settings {
            mind: Some(Mind::Rocinante),
            ..Settings::default()
        };
        let mut states = States::default();
        assert_eq!(judge(&states, &settings), None);
        states[Mind::Rocinante as usize] = State::Here;
        assert_eq!(judge(&states, &settings), Some(Mind::Rocinante));
        states[Mind::Nemo as usize] = State::Lent;
        assert_eq!(judge(&states, &settings), Some(Mind::Nemo));
        assert_eq!(ready(&states, &settings), Some(Mind::Rocinante));
    }
}
