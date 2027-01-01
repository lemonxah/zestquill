use crate::book::{Book, Piece};
use crate::files::{Loose, More};
use crate::words::{cut, short};
use serde::{Deserialize, Serialize};
use std::ops::Range;
use std::sync::Arc;

const TITLE: usize = 300;
const SUM: usize = 1600;
const MOST_SUMS: usize = 8;
const MOST_LINES: usize = 60;
const MOST: usize = 10_000;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sum {
    pub until: usize,
    pub text: String,
    #[serde(flatten)]
    pub more: Loose,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Chapter {
    pub id: u32,
    pub title: String,
    pub is_proposed: bool,
    pub is_plain: bool,
    pub is_out: bool,
    pub tail: String,
    pub sums: Vec<Sum>,
    #[serde(skip)]
    pub more: More,
    #[serde(skip)]
    pub listed: More,
    #[serde(skip)]
    pub told: Loose,
}

fn is_gap(text: &str) -> bool {
    text.chars().all(char::is_whitespace)
}

impl Chapter {
    pub fn new(id: u32, title: &str) -> Self {
        Self {
            id,
            title: short(title, TITLE),
            ..Self::default()
        }
    }

    pub fn take_tail(&mut self) -> String {
        std::mem::take(&mut self.tail)
    }
}

fn titled(title: &str, number: Option<u32>) -> String {
    match number {
        _ if !title.is_empty() => title.to_owned(),
        Some(number) => format!("Chapter {number}"),
        None => "Without a title".into(),
    }
}

impl Book {
    pub fn check_chapters(&mut self) {
        let mut known = std::collections::BTreeSet::new();
        self.chapters.retain(|chapter| known.insert(chapter.id));
        self.chapters.truncate(MOST);
        let pieces = self.pieces.iter().map(|piece| piece.id);
        let stage = self.notes.iter().map(|note| note.id);
        let chapters = self.chapters.iter().map(|chapter| chapter.id);
        let chats = self.chats.iter().flat_map(|chat| {
            let pieces = chat.pieces.iter().map(|piece| piece.id);
            pieces.chain(std::iter::once(chat.id))
        });
        let last = pieces.chain(stage).chain(chapters).chain(chats).max();
        let last = last.unwrap_or(0);
        self.next = self.next.max(last);
        if !self.chapters.iter().any(|chapter| chapter.id == self.now) {
            self.now = self.chapters.last().map_or(0, |chapter| chapter.id);
        }
        for place in 0..self.chapters.len() {
            let count = self.range(self.chapters[place].id).len();
            let chapter = &mut self.chapters[place];
            chapter.title = short(&chapter.title, TITLE);
            if !is_gap(&chapter.tail) {
                chapter.tail.clear();
            }
            chapter.sums.retain(|sum| sum.until <= count);
            for sum in &mut chapter.sums {
                sum.text = short(&sum.text, SUM);
            }
        }
        self.arrange();
    }

    pub fn order(&self, id: u32) -> usize {
        let place = self.chapters.iter().position(|chapter| chapter.id == id);
        place.unwrap_or(self.chapters.len())
    }

    pub fn chapter(&self, id: u32) -> Option<&Chapter> {
        self.chapters.iter().find(|chapter| chapter.id == id)
    }

    pub fn chapter_mut(&mut self, id: u32) -> Option<&mut Chapter> {
        self.chapters.iter_mut().find(|chapter| chapter.id == id)
    }

    pub fn range(&self, chapter: u32) -> Range<usize> {
        let is_own = |piece: &Arc<Piece>| piece.chapter == chapter;
        let from = self.pieces.iter().position(is_own);
        let from = from.unwrap_or_else(|| self.place_for(chapter));
        let own = self.pieces[from..].iter().take_while(|piece| is_own(piece));
        from..from + own.count()
    }

    fn place_for(&self, chapter: u32) -> usize {
        let (now, own) = (self.order(self.now), self.order(chapter));
        let key = |place: usize| (place <= now, place);
        let later = |piece: &Arc<Piece>| key(self.order(piece.chapter)) > key(own);
        let place = self.pieces.iter().position(later);
        place.unwrap_or(self.pieces.len())
    }

    pub fn arrange(&mut self) {
        let now = self.order(self.now);
        let mut pieces = std::mem::take(&mut self.pieces);
        pieces.sort_by_key(|piece| {
            let place = self.order(piece.chapter);
            (place <= now, place)
        });
        self.pieces = pieces;
    }

    pub fn text(&self, chapter: u32) -> String {
        let pieces = self.pieces[self.range(chapter)].iter();
        let mut text = String::new();
        for piece in pieces.filter(|piece| !piece.is_out) {
            text.push_str(&piece.gap);
            text.push_str(&piece.text);
        }
        if let Some(chapter) = self.chapter(chapter) {
            text.push_str(&chapter.tail);
        }
        text
    }

    pub fn heading(&self, id: u32) -> String {
        match self.chapter(id) {
            Some(own) if !own.title.is_empty() => own.title.clone(),
            _ => titled("", self.number(id)),
        }
    }

    pub fn headings(&self) -> Vec<(u32, String)> {
        let chapters = self.chapters.iter().zip(self.numbers());
        let headings = chapters.map(|(own, number)| (own.id, titled(&own.title, number)));
        headings.collect()
    }

    pub fn new_chapter(&mut self, title: &str) -> u32 {
        if self.chapters.len() >= MOST {
            return self.now;
        }
        let id = self.next_id();
        let place = self.order(self.now) + 1;
        let place = place.min(self.chapters.len());
        self.chapters.insert(place, Chapter::new(id, title));
        self.now = id;
        self.kept.clear();
        self.arrange();
        id
    }

    pub fn go_to(&mut self, id: u32) -> bool {
        if self.now == id || self.chapter(id).is_none() {
            return false;
        }
        self.now = id;
        self.kept.clear();
        self.arrange();
        true
    }

    pub fn name_chapter(&mut self, id: u32, title: &str, is_proposed: bool) {
        if let Some(chapter) = self.chapter_mut(id) {
            chapter.title = short(title, TITLE);
            chapter.is_proposed = is_proposed;
        }
    }

    pub fn set_title(&mut self, id: u32, title: &str) -> bool {
        let title = cut(&title.replace('\n', " "), TITLE);
        let Some(chapter) = self.chapter_mut(id) else {
            return false;
        };
        chapter.is_proposed = false;
        std::mem::replace(&mut chapter.title, title.clone()) != title
    }

    pub fn move_chapter(&mut self, id: u32, is_down: bool) -> bool {
        let place = self.order(id);
        let other = if is_down {
            place + 1
        } else {
            place.wrapping_sub(1)
        };
        if place >= self.chapters.len() || other >= self.chapters.len() {
            return false;
        }
        self.chapters.swap(place, other);
        self.kept.clear();
        self.arrange();
        true
    }

    pub fn remove_chapter(&mut self, id: u32) -> bool {
        let place = self.order(id);
        if place >= self.chapters.len() {
            return false;
        }
        self.leave_chapter(id);
        let range = self.range(id);
        let gone = self.pieces.drain(range).map(|piece| piece.id).collect();
        self.chapters.remove(place);
        self.forget(&gone);
        self.kept.clear();
        if self.now == id {
            let place = place.min(self.chapters.len().saturating_sub(1));
            self.now = self.chapters.get(place).map_or(0, |chapter| chapter.id);
        }
        self.arrange();
        true
    }

    pub fn set_out(&mut self, place: usize, is_out: bool) {
        let Some(piece) = self.piece_mut(place) else {
            return;
        };
        piece.is_out = is_out;
        let range = self.range(self.pieces[place].chapter);
        let mut is_first = true;
        for place in range {
            let is_open = self.pieces[place].gap.is_empty();
            if self.pieces[place].is_out {
                continue;
            }
            if is_first != is_open
                && let Some(piece) = self.piece_mut(place)
            {
                piece.gap = if is_first { "" } else { "\n\n" }.into();
            }
            is_first = false;
        }
    }

    pub fn cut_sums(&mut self, chapter: u32, count: usize) {
        if let Some(chapter) = self.chapter_mut(chapter) {
            chapter.sums.retain(|sum| sum.until <= count);
        }
    }

    pub fn sum_up(&mut self, chapter: u32, until: usize, text: &str) {
        let is_now = chapter == self.now;
        if let Some(chapter) = self.chapter_mut(chapter) {
            chapter.sums.push(Sum {
                until,
                text: short(text, SUM),
                more: Loose::new(),
            });
            let most = if is_now { MOST_SUMS } else { 1 };
            let many = chapter.sums.len().saturating_sub(most);
            chapter.sums.drain(..many);
        }
    }

    pub fn told_until(&self, chapter: u32, until: usize) -> String {
        let range = self.range(chapter);
        let sums = self.chapter(chapter).map(|chapter| &chapter.sums);
        let known = sums.and_then(|sums| sums.iter().rfind(|sum| sum.until <= until));
        let from = known.map_or(0, |sum| sum.until);
        let from = from.max(until.saturating_sub(MOST_LINES));
        let later = self.pieces[range.start + from..range.start + until].iter();
        let later = later.map(|piece| piece.happened.as_str());
        let known = known.map(|sum| sum.text.as_str()).into_iter();
        let parts = known.chain(later).filter(|part| !part.is_empty());
        parts.collect::<Vec<_>>().join(" ")
    }

    pub fn past(&self) -> String {
        let range = self.range(self.now);
        let until = self.recent().clamp(range.start, range.end) - range.start;
        self.told_until(self.now, until)
    }

    pub fn summary(&self, chapter: u32) -> String {
        self.told_until(chapter, self.range(chapter).len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::book::By;
    use crate::samples::book;

    fn told(book: &mut Book, count: usize) {
        for _ in 0..count {
            let place = book.pieces.len();
            book.add(By::Writer, &format!("Piece {place}."), Vec::new());
            book.piece_mut(place).unwrap().happened = format!("Thing {place}.");
        }
    }

    fn all(book: &Book) -> Vec<&str> {
        let pieces = book.pieces.iter();
        pieces.map(|piece| piece.text.as_str()).collect()
    }

    #[test]
    fn old_pieces_are_known_by_one_line_each() {
        let mut book = book();
        told(&mut book, 40);
        assert_eq!(book.recent(), 28);
        assert!(book.past().starts_with("Thing 0. Thing 1."));
        assert!(book.past().ends_with("Thing 27."));
        book.sum_up(book.now, 8, "Something happened.");
        book.sum_up(book.now, 20, "Much happened.");
        assert!(book.past().starts_with("Much happened. Thing 20."));
        book.piece_mut(35).unwrap().text = "x".repeat(5000);
        assert_eq!(book.recent(), 36);
        for _ in 0..25 {
            book.take_back();
        }
        assert!(book.chapters[0].sums.len() == 1 && book.kept.is_empty());
    }

    #[test]
    fn a_new_chapter_goes_on_from_the_one_before() {
        let mut book = book();
        told(&mut book, 3);
        let first = book.now;
        let second = book.new_chapter("The Bell");
        told(&mut book, 2);
        assert_eq!(book.recent(), 0);
        assert_eq!(book.range(second), 3..5);
        assert_eq!(book.text(second), "Piece 3.\n\nPiece 4.");
        assert_eq!(book.heading(first), "Chapter 1");
        assert_eq!(book.heading(second), "The Bell");
        assert_eq!(book.summary(first), "Thing 0. Thing 1. Thing 2.");
        book.take_back();
        book.take_back();
        assert!(book.take_back().is_none());
        assert_eq!(book.pieces.len(), 3);
    }

    #[test]
    fn an_older_chapter_can_be_gone_on_with() {
        let mut book = book();
        told(&mut book, 1);
        let first = book.now;
        let second = book.new_chapter("");
        told(&mut book, 1);
        let third = book.new_chapter("");
        told(&mut book, 1);
        assert!(book.go_to(second) && !book.go_to(second) && !book.go_to(99));
        assert_eq!(all(&book), ["Piece 2.", "Piece 0.", "Piece 1."]);
        assert_eq!(book.recent(), 1);
        book.add(By::Mate, "New.", Vec::new());
        assert_eq!(book.text(second), "Piece 1.\n\nNew.");
        assert!(book.move_chapter(third, false) && !book.move_chapter(first, false));
        let order: Vec<u32> = book.chapters.iter().map(|chapter| chapter.id).collect();
        assert_eq!(order, [first, third, second]);
        assert_eq!(book.recent(), 0);
        assert!(book.remove_chapter(second));
        assert_eq!((book.now, book.pieces.len()), (third, 2));
        assert!(book.remove_chapter(first) && book.remove_chapter(third));
        assert!(!book.remove_chapter(third) && book.now == 0 && book.pieces.is_empty());
        book.add(By::Writer, "New.", Vec::new());
        assert_eq!(
            (book.chapters.len(), book.text(book.now).as_str()),
            (1, "New.")
        );
    }

    #[test]
    fn a_part_that_is_left_out_stays_in_the_play() {
        let mut book = book();
        told(&mut book, 3);
        book.set_out(0, true);
        assert_eq!(book.text(book.now), "Piece 1.\n\nPiece 2.");
        assert_eq!(all(&book).len(), 3);
        book.set_out(1, true);
        book.set_out(0, false);
        assert_eq!(book.text(book.now), "Piece 0.\n\nPiece 2.");
        book.set_out(1, false);
        assert_eq!(book.text(book.now), "Piece 0.\n\nPiece 1.\n\nPiece 2.");
    }
}
