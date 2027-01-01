use super::Play;
use crate::checks::{self, Fault, Wanted};
use crate::style::{BRIEF, Form, Style};
use crate::{marks, sparks};
use quill_book::book::{Book, By};
use quill_book::way::Mode;
use quill_book::words::count;

const PART: usize = 350;
const PARTS: usize = 14;
const LEAST: usize = 8;
const SMALL: usize = 40;
const TRIES: usize = 4;
const NEAR: usize = 2;
const REMEMBERED: usize = 1500;
const OPENED: usize = 3;

#[derive(Clone, Debug, Default)]
pub(super) struct Told {
    text: String,
    parts: usize,
    tries: usize,
}

fn joined(told: &str, text: &str) -> String {
    match (told.is_empty(), text.is_empty()) {
        (true, _) => text.to_owned(),
        (_, true) => told.to_owned(),
        _ => format!("{told}\n\n{text}"),
    }
}

fn is_enough(style: Style, words: usize, mode: Mode) -> bool {
    let part = match mode {
        _ if style.length < BRIEF => return true,
        _ if !style.is_long() => 60,
        Mode::Play => 85,
        _ => 90,
    };
    words * 100 >= style.length * part
}

fn tries(style: Style, words: usize) -> usize {
    if words * 5 >= style.length * 4 {
        NEAR
    } else {
        TRIES
    }
}

pub(super) fn part(style: Style, told: usize) -> Style {
    let left = style.length.saturating_sub(told);
    let left = left.max(style.length / 5).max(SMALL);
    Style {
        length: left.min(PART),
        ..style
    }
}

pub(super) fn first(style: Style, mode: Mode) -> Style {
    let part = part(style, 0);
    let is_more = mode == Mode::Play && style.is_long() && !style.is_staying;
    Style {
        length: if is_more {
            part.length * 6 / 5
        } else {
            part.length
        },
        ..part
    }
}

pub(super) fn is_last(style: Style, told: usize) -> bool {
    told + PART >= style.length
}

impl Told {
    pub(super) fn is_begun(&self) -> bool {
        self.parts > 0
    }

    pub(super) fn is_tried(&self) -> bool {
        self.tries > 0
    }

    pub(super) fn count(&self) -> usize {
        count(&self.text)
    }

    pub(super) fn end(&self) -> &str {
        let mut words = 0;
        let mut from = self.text.len();
        for paragraph in self.text.rsplit("\n\n") {
            words += count(paragraph);
            if words > REMEMBERED && from < self.text.len() {
                break;
            }
            from = paragraph.as_ptr() as usize - self.text.as_ptr() as usize;
        }
        &self.text[from..]
    }

    pub(super) fn with(&self, text: &str) -> String {
        joined(&self.text, text)
    }

    fn in_book(&self, book: &Book) -> Book {
        let mut book = book.clone();
        book.add(By::Mate, &self.text, Vec::new());
        book
    }
}

impl Play {
    pub(super) fn take(&mut self, text: String) {
        let style = self.style();
        let mode = self.book.way.mode;
        let Some(round) = &mut self.round else {
            return;
        };
        let told = &mut round.told;
        if is_enough(style, count(&text), mode) || told.parts + 1 >= PARTS {
            self.accept(text);
            return;
        }
        let is_open = mode == Mode::Play && style.form == Form::Prose && !style.is_staying;
        let text = if is_open && told.parts < OPENED {
            marks::without_handover(&text)
        } else {
            text
        };
        (told.text, told.tries) = (text, 0);
        told.parts += 1;
        round.faults.clear();
        (round.tries, round.first) = (0, String::new());
        if round.turn.is_staying {
            round.turn.spark = sparks::close(&mut self.book, &mut self.chance, true);
        }
    }

    pub(super) fn hear_more(&mut self, text: &str) {
        if checks::is_refusal(text) && self.round_comes_home() {
            return;
        }
        let Some(round) = &self.round else {
            return;
        };
        let book = round.told.in_book(&self.book);
        let wanted = Wanted {
            book: &book,
            ..self.wanted(&round.turn.lent, true)
        };
        let text = checks::cleaned(text, &wanted);
        let mut faults = checks::faults(&text, &wanted);
        faults.retain(|fault| *fault != Fault::Asks || checks::asks(&text));
        let is_new = |text: &String| count(text) >= LEAST && !checks::is_refusal(text);
        let told = round.told.text.clone();
        let is_last = round.told.tries + 1 >= tries(wanted.style, round.told.count());
        let found = if faults.is_empty() {
            Some(text)
        } else if is_last {
            checks::repaired(&text, &wanted)
        } else {
            checks::kept(&text, &wanted)
        };
        match found.filter(is_new) {
            Some(text) => self.take(joined(&told, &text)),
            None if is_last => self.accept(told),
            None => {
                if let Some(round) = &mut self.round {
                    round.told.tries += 1;
                    round.faults = faults;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_turn_is_told_in_parts() {
        let style = |length| Style {
            length,
            ..Style::default()
        };
        let lengths = [0, 340, 480].map(|told| part(style(500), told).length);
        assert_eq!(lengths, [350, 160, 100]);
        assert!(!is_last(style(500), 0) && is_last(style(500), 340));
        assert_eq!(part(style(140), 125).length, 40);
        let help = |length, words| is_enough(style(length), words, Mode::Help);
        let play = |length, words| is_enough(style(length), words, Mode::Play);
        assert!(help(30, 9) && help(360, 324) && play(30, 9) && play(360, 306));
        assert!(!help(360, 279) && !help(360, 323) && !play(360, 305));
        assert!(play(60, 36) && !play(60, 35) && help(60, 36) && !help(60, 18));
        assert_eq!(first(style(180), Mode::Play).length, 216);
        assert_eq!(first(style(180), Mode::Help).length, 180);
        assert_eq!(first(style(60), Mode::Play).length, 60);
        assert_eq!([279, 300].map(|words| tries(style(360), words)), [4, 2]);
    }

    #[test]
    fn the_end_of_what_was_told_begins_with_a_paragraph() {
        let long = |word: &str| format!("{word} ").repeat(900).trim().to_owned();
        let text = [long("one"), long("two"), long("three")].join("\n\n");
        let told = Told {
            text,
            ..Told::default()
        };
        assert_eq!(told.end(), long("three"));
        assert_eq!(told.count(), 2700);
        assert_eq!(Told::default().end(), "");
    }
}
