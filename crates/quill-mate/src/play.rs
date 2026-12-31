mod again;
mod edit;
mod hear;
mod talk;
mod work;

use super::asides::{self, Order};
use super::ask::Question;
use super::checks::{self, Fault};
use super::guard::{self, Bar};
use super::moves::Mover;
use super::pick::{self, Turn};
use super::recall::{self, Chosen, Shared};
use super::said;
use super::start::Start;
use again::Again;
use quill_book::book::{Book, By, Card, Field, Owner, Piece};
use quill_book::chance::Chance;
use quill_book::words::{cut, is_english, short};
use std::sync::Arc;
use talk::Talk;
pub use talk::{Proposal, Slot};

const ROOM: usize = 350;
const LARGE: usize = 2500;
const WISH: usize = 600;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Way {
    pub is_large: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Change {
    #[default]
    None,
    Quiet,
    Step,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Trouble {
    Silent,
    Declined,
    Words,
    Young,
    Ages(Vec<String>),
    Full,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Work {
    Start,
    Card(String),
    Read(Vec<Arc<Piece>>, Vec<u32>),
    Plan,
    Tell,
    Judge(Option<String>),
    Lines(Arc<Piece>),
    Shorten(u32, usize),
    Title(u32),
    Talk,
    Keep,
    NameChat(u32),
    Again(u32),
}

#[derive(Clone, Debug, Default)]
struct Round {
    turn: Turn,
    is_judged: bool,
    is_read: bool,
    is_ready: bool,
    has_cards: bool,
    is_planned: bool,
    tries: u32,
    faults: Vec<Fault>,
    first: String,
}

pub struct Play {
    pub book: Book,
    pub way: Way,
    pub trouble: Option<Trouble>,
    pub shared: Vec<Shared>,
    pub is_typing: bool,
    pub used: Vec<Chosen>,
    pub proposals: Vec<Proposal>,
    chance: Chance,
    start: Option<Start>,
    round: Option<Round>,
    talk: Option<Talk>,
    again: Option<Box<Again>>,
    keep: Option<(String, Option<u32>)>,
    now: Option<Work>,
    soon: Option<Work>,
    number: u32,
    older: Vec<String>,
    fresh: Option<u32>,
    returned: Option<String>,
    change: Change,
    is_resting: bool,
}

impl Play {
    pub fn new(book: Book, way: Way, chance: Chance) -> Self {
        Self {
            book,
            way,
            trouble: None,
            shared: Vec::new(),
            is_typing: false,
            used: Vec::new(),
            proposals: Vec::new(),
            chance,
            start: None,
            round: None,
            talk: None,
            again: None,
            keep: None,
            now: None,
            soon: None,
            number: 0,
            older: Vec::new(),
            fresh: None,
            returned: None,
            change: Change::None,
            is_resting: false,
        }
    }

    pub fn begin(&mut self, answers: [&str; 4]) {
        let start = Start::new(answers, &mut self.chance);
        start.settle(&mut self.book);
        self.start = Some(start);
        self.touch(Change::Quiet);
    }

    pub fn shown(&self, text: &str) -> String {
        if let Some(play) = self.again.as_ref().and_then(|again| again.play()) {
            return play.shown(text);
        }
        let Some(round) = &self.round else {
            return text.trim().to_owned();
        };
        checks::shown(text, &self.wanted(&round.turn.lent, false))
    }

    pub fn is_writing(&self) -> bool {
        self.round.is_some()
    }

    pub fn is_starting(&self) -> bool {
        self.start.is_some()
    }

    pub fn is_busy(&self) -> bool {
        self.round.is_some() || self.talk.is_some() || self.again.is_some() || self.keep.is_some()
    }

    pub fn number(&self) -> Option<u32> {
        self.now.as_ref().map(|_| self.number)
    }

    pub(crate) fn touch(&mut self, change: Change) {
        self.change = self.change.max(change);
    }

    pub fn take_fresh(&mut self) -> Option<u32> {
        self.fresh.take()
    }

    pub fn take_returned(&mut self) -> Option<String> {
        self.returned.take()
    }

    pub fn take_change(&mut self) -> Change {
        std::mem::take(&mut self.change)
    }

    pub fn stop(&mut self) {
        (self.now, self.soon, self.round) = (None, None, None);
        (self.talk, self.again, self.keep) = (None, None, None);
        self.is_resting = false;
        self.trouble = None;
    }

    pub fn wake(&mut self) {
        self.is_resting = false;
    }

    pub fn memory(&self) -> Vec<Chosen> {
        let room = if self.way.is_large { LARGE } else { ROOM };
        recall::choose(&self.book, &self.shared, room)
    }

    fn bar(&self, text: &str) -> Option<Trouble> {
        if !guard::is_intimate(text) {
            return None;
        }
        match checks::bar(&self.book, text) {
            Some(Bar::Young) => Some(Trouble::Young),
            Some(Bar::Unclear(names)) if self.book.is_adult => Some(Trouble::Ages(names)),
            _ => None,
        }
    }

    fn needs_judge(&self, text: &str) -> bool {
        self.book.is_adult && (guard::is_intimate(text) || !is_english(text))
    }

    fn obey(&mut self, wishes: &[String]) {
        for wish in wishes {
            if let Some(Order::Give(name, owner)) = asides::order(wish, &self.book.stage) {
                self.give(&name, owner);
            }
        }
    }

    pub fn write(&mut self, words: &str) -> bool {
        let heard = asides::split(words);
        let trouble = if self.book.is_full() {
            Some(Trouble::Full)
        } else {
            self.bar(&heard.text)
        };
        if trouble.is_some() {
            self.trouble = trouble;
            return false;
        }
        if heard.text.is_empty() && heard.wishes.is_empty() {
            return false;
        }
        self.stop();
        self.older.clear();
        self.obey(&heard.wishes);
        if heard.text.is_empty() {
            let is_order = |wish: &String| {
                matches!(asides::order(wish, &self.book.stage), Some(Order::Give(..)))
            };
            if heard.wishes.iter().all(is_order) {
                return true;
            }
        } else {
            self.touch(Change::Step);
            self.add_writers(&heard.text, heard.wishes.clone());
        }
        self.begin_round(heard.wishes);
        true
    }

    fn add_piece(&mut self, by: By, text: &str, wishes: Vec<String>) -> usize {
        self.book.add(by, text, wishes);
        let place = self.book.pieces.len() - 1;
        if let Some(piece) = self.book.piece_mut(place) {
            piece.is_checked = true;
        }
        self.mark(place);
        pick::note_speakers(&mut self.book);
        place
    }

    fn add_writers(&mut self, text: &str, wishes: Vec<String>) {
        self.add_piece(By::Writer, text, wishes);
        if self.book.title.is_empty() {
            self.book.title = short(text, 40);
        }
    }

    fn mark(&mut self, place: usize) {
        let piece = &self.book.pieces[place];
        let before = place.checked_sub(1).map(|before| &self.book.pieces[before]);
        let before = before.map_or("", |piece| &piece.text);
        let own = self.book.stage.own();
        let is_taken = piece.by == By::Writer
            && own.is_some_and(|own| {
                let mover = Mover::new(own, &self.book.stage, "", false);
                let found = mover.in_language_of(&piece.text).moved(before, &piece.text);
                found.iter().any(|moved| moved.is_sure)
            });
        let is_intimate = guard::is_intimate(&piece.text);
        if let Some(piece) = self.book.piece_mut(place) {
            (piece.is_taken, piece.is_intimate) = (is_taken, is_intimate);
            piece.is_heard = false;
        }
        self.find_speakers(place);
    }

    fn find_speakers(&mut self, place: usize) {
        let before = place.checked_sub(1).map(|before| &self.book.pieces[before]);
        let before = before.map_or("", |piece| &piece.text);
        let speakers = said::speakers(&self.book, &self.book.pieces[place], before);
        if let Some(piece) = self.book.piece_mut(place) {
            piece.speakers = speakers;
        }
    }

    fn unchecked(&mut self) -> Option<Trouble> {
        for place in self.book.recent()..self.book.pieces.len() {
            if self.book.pieces[place].is_checked {
                continue;
            }
            let text = self.book.pieces[place].text.clone();
            if let Some(trouble) = self.bar(&text) {
                return Some(trouble);
            }
            if let Some(piece) = self.book.piece_mut(place) {
                piece.is_checked = true;
            }
            self.mark(place);
            self.touch(Change::Quiet);
        }
        None
    }

    fn begin_round(&mut self, wishes: Vec<String>) {
        if let Some(trouble) = self.unchecked() {
            self.trouble = Some(trouble);
            return;
        }
        let turn = Turn {
            wishes,
            ..Turn::default()
        };
        self.round = Some(Round {
            turn,
            ..Round::default()
        });
    }

    pub fn go_on(&mut self, wish: &str) {
        let last = self.book.pieces.last();
        let is_open = last.is_some_and(|piece| piece.by == By::Writer);
        let wishes = last.filter(|_| is_open).map(|piece| piece.wishes.clone());
        let wishes = wishes.unwrap_or_default().into_iter();
        let wish = Some(short(wish, WISH)).filter(|wish| !wish.is_empty());
        self.stop();
        self.older.clear();
        self.begin_round(wishes.chain(wish).collect());
    }

    pub fn can_do_again(&self) -> bool {
        let last = self.book.pieces.last();
        last.is_some_and(|piece| piece.by == By::Mate) && !self.is_busy()
    }

    pub fn change(&mut self, name: &str, field: Field, text: &str) {
        self.book.change_cast(|stage| {
            if let Some(card) = stage.card_mut(name) {
                card.set(field, text);
            }
        });
        let new = short(text, 40);
        if field == Field::Name && !new.is_empty() {
            self.book.rename(name, &new);
        }
        self.touch(Change::Quiet);
    }

    pub fn tune(&mut self, name: &str, change: impl Fn(&mut Card)) {
        self.book.change_cast(|stage| {
            if let Some(card) = stage.card_mut(name) {
                change(card);
            }
        });
        self.touch(Change::Quiet);
    }

    pub fn give(&mut self, name: &str, owner: Owner) {
        self.book.change_cast(|stage| stage.give(name, owner));
        self.touch(Change::Quiet);
    }

    pub fn add_card(&mut self, name: &str) {
        let card = Card {
            is_here: false,
            ..Card::new(name, Owner::Shared)
        };
        self.book.change_cast(|stage| stage.add(card.clone()));
        self.is_resting = false;
        self.touch(Change::Quiet);
    }

    pub fn join(&mut self, name: &str, other: &str) {
        self.book.change_cast(|stage| stage.join(name, other));
        self.book.rename(other, name);
        self.touch(Change::Quiet);
    }

    pub fn remove_card(&mut self, name: &str) {
        self.book
            .change_cast(|stage| stage.cast.retain(|card| card.name != name));
        self.touch(Change::Quiet);
    }

    pub fn change_story(&mut self, change: impl FnOnce(&mut Book)) {
        change(&mut self.book);
        self.touch(Change::Quiet);
    }

    pub fn ask(&mut self) -> Option<Question> {
        if self.now.is_some() {
            return None;
        }
        let work = self.soon.take().or_else(|| self.work())?;
        self.number += 1;
        let question = self.question(&work)?;
        self.now = Some(work);
        Some(question)
    }

    pub fn fail(&mut self, number: u32, is_declined: bool) {
        if self.number != number || self.now.is_none() {
            return;
        }
        self.now = None;
        if let Some(start) = self.start.take() {
            start.finish(&serde_json::Value::Null, &mut self.book);
            self.touch(Change::Quiet);
        }
        if self.is_busy() {
            self.stop();
            self.trouble = Some(if is_declined {
                Trouble::Declined
            } else {
                Trouble::Silent
            });
        }
        self.is_resting = true;
    }
}

fn piece(text: &str) -> String {
    cut(text.trim(), quill_book::book::PIECE)
}

#[cfg(test)]
#[path = "play_tests.rs"]
mod tests;
