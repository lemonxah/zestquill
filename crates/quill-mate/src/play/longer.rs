use super::Play;
use crate::checks::{self, Fault, Wanted};
use crate::sparks;
use crate::style::Style;
use quill_book::book::{Book, By};
use quill_book::words::count;

const PART: usize = 350;
const PARTS: usize = 14;
const LEAST: usize = 8;
const SMALL: usize = 40;
const TRIES: usize = 4;
const NEAR: usize = 2;
const REMEMBERED: usize = 1500;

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

fn is_enough(style: Style, words: usize) -> bool {
    !style.is_long() || words * 10 >= style.length * 9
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
        let Some(round) = &mut self.round else {
            return;
        };
        let told = &mut round.told;
        if is_enough(style, count(&text)) || told.parts + 1 >= PARTS {
            self.accept(text);
            return;
        }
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
        assert!(is_enough(style(60), 9) && is_enough(style(360), 324));
        assert!(!is_enough(style(360), 279) && !is_enough(style(360), 323));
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
