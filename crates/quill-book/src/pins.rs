use crate::book::Book;
use crate::mark::unmarked;
use crate::splice::Cut;
use crate::words::{cut, short};
use serde::{Deserialize, Serialize};
use std::ops::Range;

const GAP: &str = "\n\n";
const WORDS: usize = 60;

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default)]
pub struct Pin {
    pub chapter: u32,
    pub at: usize,
    pub words: String,
    pub is_after: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fate {
    At(usize),
    Gone(usize),
}

pub fn paragraphs(text: &str) -> impl Iterator<Item = Range<usize>> {
    let mut from = 0;
    text.split(GAP).map(move |own| {
        let range = from..from + own.len();
        from = range.end + GAP.len();
        range
    })
}

fn paragraph_at(text: &str, at: usize) -> Range<usize> {
    let own = paragraphs(text).find(|own| own.end >= at);
    own.unwrap_or_else(|| paragraphs(text).last().unwrap_or_default())
}

pub(crate) fn is_blank(text: &str, own: &Range<usize>) -> bool {
    text[own.clone()].trim().is_empty()
}

fn first_words(text: &str) -> String {
    cut(text.trim(), WORDS)
}

pub(crate) fn quote(text: &str) -> String {
    let words = unmarked(&first_words(text));
    let is_mark = |letter: char| "\u{201c}\u{201d}\u{201e}\u{2018}\u{ab}\u{bb}\"".contains(letter);
    short(words.trim_matches(is_mark), WORDS / 2)
}

fn fate(old: &str, new: &str, cut: &Cut, own: &Range<usize>) -> Fate {
    let (mut from, mut until) = (cut.from, cut.until);
    let (gone, long) = (until - from, cut.new.len());
    if let Some(by) = from.checked_sub(own.start) {
        let is_same = |text: &str, wide: usize| {
            text.get(own.start..from) == text.get(own.start + wide..from + wide)
        };
        if long == 0 && is_same(old, gone) || gone == 0 && is_same(new, long) {
            (from, until) = (own.start, until - by);
        }
    }
    let middle = new.get(from..from + long).unwrap_or_default();
    if until <= own.start && from < own.start {
        Fate::At(own.start - gone + long)
    } else if from > own.end {
        Fate::At(own.start)
    } else if gone == 0 && from == own.start && middle.ends_with(GAP) {
        Fate::At(own.start + long)
    } else if gone > 0 && from <= own.start && until >= own.end && middle.trim().is_empty() {
        Fate::Gone(from)
    } else {
        Fate::At(from.min(own.start))
    }
}

impl Pin {
    fn on(chapter: u32, text: &str, own: &Range<usize>, is_after: bool) -> Self {
        Self {
            chapter,
            at: own.start,
            words: first_words(&text[own.clone()]),
            is_after,
        }
    }

    pub fn quote(&self) -> String {
        quote(&self.words)
    }

    fn beside_what_is_left(&mut self, text: &str, at: usize) {
        let full = paragraphs(text).filter(|own| !is_blank(text, own));
        let (before, after): (Vec<_>, Vec<_>) = full.partition(|own| own.start < at);
        *self = match (before.last(), after.first()) {
            (Some(own), _) => Self::on(self.chapter, text, own, true),
            (None, Some(own)) => Self::on(self.chapter, text, own, false),
            (None, None) => Self::on(self.chapter, text, &(0..0), true),
        };
    }

    pub(crate) fn carry(&mut self, old: &str, new: &str, cut: &Cut) -> bool {
        if old.trim().is_empty() {
            return self.find(new);
        }
        match fate(old, new, cut, &paragraph_at(old, self.at)) {
            Fate::At(at) => {
                let own = paragraph_at(new, at);
                *self = Self::on(self.chapter, new, &own, self.is_after);
                false
            }
            Fate::Gone(at) => {
                self.beside_what_is_left(new, at);
                true
            }
        }
    }

    pub(crate) fn carry_end(&mut self, old: &str, new: &str, cut: &Cut) {
        let own = paragraph_at(old, self.at);
        let is_inside = cut.from >= own.start && cut.from < own.end && cut.until <= own.end;
        if is_inside {
            let end = own.end - (cut.until - cut.from) + cut.new.len();
            let last = paragraph_at(new, end);
            if !is_blank(new, &last) {
                *self = Self::on(self.chapter, new, &last, true);
                return;
            }
        }
        self.carry(old, new, cut);
    }

    pub(crate) fn find(&mut self, text: &str) -> bool {
        let own = paragraph_at(text, self.at);
        let is_there = own.start == self.at;
        if is_there && first_words(&text[own.clone()]) == self.words {
            return false;
        }
        let same = paragraphs(text)
            .filter(|own| !self.words.is_empty() && first_words(&text[own.clone()]) == self.words);
        let nearest = same.min_by_key(|own| own.start.abs_diff(self.at));
        let known = nearest.or(Some(own).filter(|own| is_there && !is_blank(text, own)));
        match &known {
            Some(own) => *self = Self::on(self.chapter, text, own, self.is_after),
            None => self.beside_what_is_left(text, self.at),
        }
        known.is_none()
    }
}

impl Book {
    pub fn pin(&self, chapter: u32, at: usize, is_after: bool) -> Option<Pin> {
        self.chapter(chapter)?;
        let text = self.text(chapter);
        let own = paragraph_at(&text, at);
        Some(Pin::on(chapter, &text, &own, is_after))
    }

    pub fn pin_end(&self, chapter: u32) -> Option<Pin> {
        self.pin(chapter, usize::MAX, true)
    }

    pub fn spot(&self, pin: &Pin) -> Option<usize> {
        self.chapter(pin.chapter)?;
        let own = paragraph_at(&self.text(pin.chapter), pin.at);
        Some(if pin.is_after { own.end } else { own.start })
    }

    pub fn piece_at(&self, pin: &Pin) -> Option<u32> {
        let mut start = 0;
        let own = self.pieces[self.range(pin.chapter)].iter();
        let mut own = own.filter(|piece| !piece.is_out);
        let own = own.find(|piece| {
            start += piece.gap.len() + piece.text.len();
            pin.at < start
        });
        own.map(|piece| piece.id)
    }

    pub fn told_before(&self, pin: &Pin) -> impl Fn(u32) -> bool + '_ {
        let at = self.spot(pin).unwrap_or(usize::MAX);
        let (place, inside) = self.cut_at(pin.chapter, at);
        let until = (self.order(pin.chapter), place + usize::from(inside > 0));
        move |id| {
            let own = self.place_of(id);
            own.is_some_and(|own| (self.order(self.pieces[own].chapter), own) < until)
        }
    }

    pub fn last_chapter(&self) -> Option<u32> {
        let own = self.chapters.iter().rfind(|own| !own.is_out);
        own.or(self.chapters.last()).map(|own| own.id)
    }

    pub fn put_at(&mut self, pin: Option<&Pin>, text: &str) -> Option<Pin> {
        let text = text.trim();
        if text.is_empty() {
            return None;
        }
        let known = pin.filter(|pin| self.chapter(pin.chapter).is_some());
        let pin = match known {
            Some(pin) => pin.clone(),
            None => {
                let last = self.last_chapter();
                let last = last.unwrap_or_else(|| self.new_chapter(""));
                self.pin_end(last)?
            }
        };
        let old = self.text(pin.chapter);
        let own = paragraph_at(&old, pin.at);
        let (left, right) = match (is_blank(&old, &own), pin.is_after) {
            (true, _) => (old[..own.start].to_owned(), old[own.end..].to_owned()),
            (_, true) => (format!("{}{GAP}", &old[..own.end]), old[own.end..].into()),
            (_, false) => (
                old[..own.start].into(),
                format!("{GAP}{}", &old[own.start..]),
            ),
        };
        let end = left.len() + text.len();
        let new = [&left, text, &right].concat();
        self.rewrite(pin.chapter, &new);
        self.pin(pin.chapter, end, true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::book::By;

    const TEXT: &str = "Rain fell.\n\nMara waits at the door.\n\nMara opens.\n\nNobody asked.";

    fn book() -> (Book, u32) {
        let mut book = Book::new("a");
        let id = book.new_chapter("One");
        book.rewrite(id, TEXT);
        (book, id)
    }

    fn after(old: &str, new: &str, words: &str, is_after: bool) -> (String, bool, bool) {
        let at = old.find(words).unwrap();
        let mut pin = Pin::on(1, old, &paragraph_at(old, at), is_after);
        let is_gone = pin.carry(old, new, &crate::splice::difference(old, new).unwrap());
        assert_eq!(new[pin.at..].find(pin.words.as_str()), Some(0));
        (pin.words, pin.is_after, is_gone)
    }

    #[test]
    fn a_pin_keeps_to_its_paragraph() {
        let same = |new: &str| {
            let (words, is_after, is_gone) = after(TEXT, new, "Mara opens", false);
            assert_eq!(
                (words.as_str(), is_after, is_gone),
                ("Mara opens.", false, false)
            );
        };
        same(&TEXT.replace("Rain", "Heavy rain"));
        same(&TEXT.replace("Mara waits at the door.\n\n", ""));
        same(&TEXT.replace("Mara opens.", "Mara knocks.\n\nMara opens."));
        same(&TEXT.replace("Mara opens.", "Mara opens.\n\nMara looks out."));
        same(&TEXT.replace("Nobody asked.", ""));
        let (words, ..) = after(TEXT, &TEXT.replace("opens", "sleeps"), "Mara opens", false);
        assert_eq!(words, "Mara sleeps.");
        let joined = TEXT.replace("door.\n\nMara opens", "door. Mara opens");
        let (words, _, is_gone) = after(TEXT, &joined, "Mara opens", false);
        assert_eq!(
            (words.as_str(), is_gone),
            ("Mara waits at the door. Mara opens.", false)
        );
    }

    #[test]
    fn a_pin_without_its_paragraph_goes_to_the_one_before() {
        for is_after in [false, true] {
            for (gone, left) in [
                ("\n\nMara opens.", "Mara waits at the door."),
                ("Mara opens.", "Mara waits at the door."),
                ("Mara opens.\n\nNobody asked.", "Mara waits at the door."),
                ("Mara waits at the door.\n\nMara opens.\n\n", "Rain fell."),
            ] {
                let own = after(TEXT, &TEXT.replace(gone, ""), "Mara opens", is_after);
                assert_eq!(own, (left.to_owned(), true, true), "{gone:?}");
            }
        }
        let own = after(TEXT, &TEXT.replace("Rain fell.\n\n", ""), "Rain", true);
        assert_eq!(own, ("Mara waits at the door.".to_owned(), false, true));
        let own = after(TEXT, "", "Rain", true);
        assert_eq!(own, (String::new(), true, true));
    }

    #[test]
    fn a_pin_finds_its_paragraph_after_a_change_from_outside() {
        let (book, id) = book();
        let own = book
            .pin(id, TEXT.find("Mara opens").unwrap() + 3, false)
            .unwrap();
        let mut pin = own.clone();
        assert!(!pin.find(TEXT));
        assert_eq!(pin, own);
        assert!(!pin.find(&format!("It is late.\n\n{TEXT}")));
        assert_eq!(pin.at, own.at + 13);
        let mut pin = own;
        assert!(pin.find("It is late."));
        assert_eq!((pin.words.as_str(), pin.is_after), ("It is late.", true));
    }

    #[test]
    fn text_goes_in_before_or_after_a_paragraph() {
        let (mut book, id) = book();
        let at = TEXT.find("Mara waits").unwrap();
        let pin = book.pin(id, at + 4, false).unwrap();
        let next = book.put_at(Some(&pin), "\n\nOne.\n\nTwo.\n\n").unwrap();
        assert_eq!((next.words.as_str(), next.is_after), ("Two.", true));
        let next = book.put_at(Some(&next), "Three.").unwrap();
        assert_eq!(next.words, "Three.");
        let new = TEXT.replace("Mara waits", "One.\n\nTwo.\n\nThree.\n\nMara waits");
        assert_eq!(book.text(id), new);
        let piece = book
            .piece_at(&next)
            .and_then(|id| book.place_of(id))
            .unwrap();
        assert_eq!(book.pieces[piece].by, By::Writer);
        assert!(book.pieces[piece].text.contains("Three."));
        assert_eq!(book.spot(&next), new.find("\n\nMara waits"));
        assert!(book.put_at(Some(&next), " \n").is_none());
    }

    #[test]
    fn text_without_a_pin_goes_to_the_end_of_the_book() {
        let (mut book, id) = book();
        let last = book.new_chapter("Two");
        let pin = book.put_at(None, "It is quiet.").unwrap();
        assert_eq!(
            (book.text(last).as_str(), pin.chapter),
            ("It is quiet.", last)
        );
        book.put_at(None, "Too quiet.").unwrap();
        assert_eq!(book.text(last), "It is quiet.\n\nToo quiet.");
        let lost = Pin {
            chapter: 900,
            ..pin
        };
        book.put_at(Some(&lost), "Later.").unwrap();
        assert!(book.text(last).ends_with("Too quiet.\n\nLater."));
        assert_eq!(book.text(id), TEXT);
        let mut empty = Book::new("b");
        empty.put_at(None, "First.").unwrap();
        assert_eq!(empty.text(empty.chapters[0].id), "First.");
    }

    #[test]
    fn what_was_told_before_a_place_is_known() {
        let (mut book, one) = book();
        let two = book.new_chapter("Two");
        book.add(By::Writer, "Morning came. The door was shut.", Vec::new());
        let (first, id) = (book.pieces[0].id, book.pieces[1].id);
        let is_told = |book: &Book, chapter, at, is_after| {
            let pin = book.pin(chapter, at, is_after).unwrap();
            let is_told = book.told_before(&pin);
            [is_told(first), is_told(id)]
        };
        assert_eq!(is_told(&book, one, 0, false), [false, false]);
        assert_eq!(is_told(&book, one, 14, false), [true, false]);
        assert_eq!(is_told(&book, two, 0, false), [true, false]);
        assert_eq!(is_told(&book, two, 0, true), [true, true]);
        let end = book.pin_end(two).unwrap();
        assert!(!book.told_before(&end)(9999));
    }
}
