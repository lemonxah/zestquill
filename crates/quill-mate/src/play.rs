mod again;
mod edit;
mod errand;
mod hear;
mod leave;
mod longer;
mod mend;
mod place;
mod talk;
mod work;

use super::asides::{self, Order};
use super::ask::Question;
use super::checks::{self, Fault};
use super::fellow;
use super::gather::Part;
use super::guard::{self, Bar};
use super::lengths::Lengths;
use super::moves::Mover;
use super::opening;
use super::outside::{self, Home};
use super::pick::{self, Turn};
use super::present;
use super::recall::{self, Chosen, Shared};
use super::stale::Stale;
use super::start::Start;
use super::{reading, said};
use again::Again;
pub use errand::Errand;
pub use leave::Pen;
use longer::Told;
use quill_book::Degree;
use quill_book::book::{Book, By, Card, Field, Owner, Piece};
use quill_book::chance::Chance;
use quill_book::chats::Desk;
use quill_book::words::{cut, is_english, short};
use std::sync::Arc;
use talk::Keep;
pub use talk::{Proposal, Slot};

const ROOM: usize = 350;
const LARGE: usize = 2500;
const WISH: usize = 600;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Way {
    pub pen: Pen,
    pub is_staying: bool,
    pub openness: Degree,
    pub is_silent: bool,
    pub lengths: Lengths,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Change {
    #[default]
    None,
    Quiet,
    Things,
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
    Alone,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Work {
    Start,
    Place,
    Scene,
    Card(String),
    Read(Vec<Arc<Piece>>, Vec<u32>),
    Tell,
    Mend(String),
    Judge(Option<String>),
    Lines(Arc<Piece>),
    Shorten(u32, usize),
    Title(u32),
    Talk,
    Keep,
    NameChat(u32),
    Again(u32),
    Gather(Vec<Arc<Piece>>, Part),
    Soften(Vec<Arc<Piece>>),
    Errand,
}

#[derive(Clone, Debug, Default)]
struct Round {
    turn: Turn,
    is_judged: bool,
    is_ready: bool,
    has_looked: bool,
    has_cue: bool,
    place: Option<String>,
    tries: u32,
    mends: u32,
    faults: Vec<Fault>,
    first: String,
    told: Told,
    home: Option<Home>,
}

pub struct Play {
    pub book: Book,
    pub way: Way,
    pub trouble: Option<Trouble>,
    pub shared: Vec<Shared>,
    pub stale: Stale,
    pub is_typing: bool,
    pub is_leading: bool,
    pub used: Vec<Chosen>,
    pub proposals: Vec<Proposal>,
    chance: Chance,
    start: Option<Start>,
    round: Option<Round>,
    talks: Vec<u32>,
    again: Option<Box<Again>>,
    keep: Option<Keep>,
    errand: Option<Errand>,
    brought: Option<Option<serde_json::Value>>,
    now: Option<Work>,
    soon: Option<Work>,
    number: u32,
    older: Vec<String>,
    faced: Option<(u32, String)>,
    ahead: Option<String>,
    fresh: Option<u32>,
    returned: Option<String>,
    change: Change,
    is_resting: bool,
    is_out: bool,
    is_talk_home: bool,
    misquote: Option<String>,
    late: present::Late,
    rests: u8,
}

impl Play {
    pub fn new(book: Book, way: Way, chance: Chance) -> Self {
        Self {
            book,
            way,
            trouble: None,
            shared: Vec::new(),
            stale: Stale::none(),
            is_typing: false,
            is_leading: true,
            used: Vec::new(),
            proposals: Vec::new(),
            chance,
            start: None,
            round: None,
            talks: Vec::new(),
            again: None,
            keep: None,
            errand: None,
            brought: None,
            now: None,
            soon: None,
            number: 0,
            older: Vec::new(),
            faced: None,
            ahead: None,
            fresh: None,
            returned: None,
            change: Change::None,
            is_resting: false,
            is_out: false,
            is_talk_home: false,
            misquote: None,
            late: present::Late::default(),
            rests: 0,
        }
    }

    pub fn begin(&mut self, answers: [&str; 4]) {
        let asked = answers.join(" ");
        let usual = opening::drawn(&mut self.book, &asked, false, &mut self.chance);
        let start = Start::new(answers, usual, &mut self.chance);
        start.settle(&mut self.book);
        self.start = Some(start).filter(|start| !start.is_whole());
        self.touch(Change::Quiet);
    }

    pub fn shown(&self, text: &str) -> String {
        let again = self.again.as_ref().and_then(|again| again.play());
        match (&self.now, &self.round, again) {
            (Some(Work::Again(_)), _, Some(play)) => play.shown(text),
            (Some(Work::Tell), Some(round), _) => {
                let text = checks::shown(text, &self.wanted(&round.turn.lent, false));
                round.told.with(&text)
            }
            (Some(Work::Mend(text)), ..) => text.clone(),
            (Some(Work::Talk | Work::Again(_)), ..) => fellow::labelled(&self.book, text.trim()),
            _ => text.trim().to_owned(),
        }
    }

    pub fn is_writing(&self) -> bool {
        self.round.is_some()
    }

    pub fn is_starting(&self) -> bool {
        self.start.is_some()
    }

    pub fn is_busy(&self) -> bool {
        let is_talking = !self.talks.is_empty() || self.keep.is_some();
        self.round.is_some() || self.again.is_some() || is_talking
    }

    pub fn is_busy_at(&self, desk: Desk) -> bool {
        let is_again = self.again.as_ref().is_some_and(|again| again.desk == desk);
        let is_asked = match desk {
            Desk::Story => self.round.is_some() || self.start.is_some(),
            Desk::Chat(chat) => {
                let keep = self.keep.as_ref().and_then(|keep| keep.chat);
                self.talks.contains(&chat) || keep == Some(chat)
            }
        };
        is_again || is_asked
    }

    pub fn is_talking(&self) -> bool {
        let again = self.again.as_ref();
        let is_again = again.is_some_and(|again| again.desk != Desk::Story);
        is_again || !self.talks.is_empty() || self.keep.is_some()
    }

    fn desk_of(&self, work: &Work) -> Option<Desk> {
        match work {
            Work::Start
            | Work::Place
            | Work::Scene
            | Work::Judge(_)
            | Work::Tell
            | Work::Mend(_) => Some(Desk::Story),
            Work::Talk => self.talks.first().copied().map(Desk::Chat),
            Work::Keep => {
                let chat = self.keep.as_ref().and_then(|keep| keep.chat);
                Some(Desk::Chat(chat.unwrap_or(0)))
            }
            Work::Again(_) => self.again.as_ref().map(|again| again.desk),
            _ => None,
        }
    }

    pub fn desk_now(&self) -> Option<Desk> {
        self.now.as_ref().and_then(|work| self.desk_of(work))
    }

    pub fn stop_at(&mut self, desk: Desk) {
        let now = self.desk_now();
        if now == Some(desk) || now.is_none() {
            self.now = None;
        }
        if self.again.as_ref().is_some_and(|again| again.desk == desk) {
            self.again = None;
        }
        match desk {
            Desk::Story => (self.round, self.soon) = (None, None),
            Desk::Chat(chat) => {
                (self.is_talk_home, self.misquote) = (false, None);
                self.talks.retain(|own| *own != chat);
                let is_other = |keep: &Keep| keep.chat != Some(chat);
                self.keep = self.keep.take().filter(is_other);
            }
        }
        (self.is_resting, self.trouble) = (false, None);
    }

    pub fn end_start(&mut self) {
        if let Some(start) = self.start.take() {
            start.finish(&serde_json::Value::Null, &mut self.book);
            self.touch(Change::Quiet);
        }
    }

    pub fn forget_start(&mut self) {
        self.start = None;
    }

    fn stop_idle(&mut self) {
        if self.desk_now().is_none() {
            self.now = None;
        }
        (self.is_resting, self.trouble) = (false, None);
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
        (self.again, self.keep) = (None, None);
        self.talks.clear();
        (self.errand, self.brought) = (None, None);
        self.is_resting = false;
        self.trouble = None;
    }

    pub fn wake(&mut self) {
        self.is_resting = false;
    }

    pub fn memory(&self) -> Vec<Chosen> {
        let then = self.book.at(self.book.moment());
        recall::choose(&then, &self.shared, ROOM)
    }

    fn bar(&self, text: &str) -> Option<Trouble> {
        if !guard::is_intimate(text) {
            return None;
        }
        match checks::bar(&self.book, text) {
            Some(Bar::Young) => Some(Trouble::Young),
            Some(Bar::Unclear(names)) if self.book.is_adult => {
                let asked = names.into_iter().filter(|name| !self.can_find_age(name));
                let asked: Vec<String> = asked.collect();
                (!asked.is_empty()).then_some(Trouble::Ages(asked))
            }
            _ => None,
        }
    }

    fn can_find_age(&self, name: &str) -> bool {
        let card = self.book.stage.card(name);
        card.is_some_and(|card| {
            let is_open = card.owner != Owner::Writer && !card.is_filled;
            is_open && reading::is_hers(card, &self.book)
        })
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
        self.look_around();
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
        self.stop_at(Desk::Story);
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
            if !piece.neutral.is_empty() && !outside::is_hot(&piece.text, true) {
                piece.neutral.clear();
            }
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
        let home = self.first_home();
        self.round = Some(Round {
            turn,
            home,
            ..Round::default()
        });
    }

    pub(super) fn look_around(&mut self) {
        if present::leave_out_unseen(&mut self.book) {
            self.touch(Change::Quiet);
        }
    }

    pub fn go_on(&mut self, wish: &str) {
        self.look_around();
        let last = self.book.pieces.last();
        let is_open = last.is_some_and(|piece| piece.by == By::Writer);
        let wishes = last.filter(|_| is_open).map(|piece| piece.wishes.clone());
        let wishes = wishes.unwrap_or_default().into_iter();
        let wish = Some(short(wish, WISH)).filter(|wish| !wish.is_empty());
        self.stop_at(Desk::Story);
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
        self.is_out = question.can_leave;
        if self.way.pen == Pen::Hosted && !self.is_out {
            self.end_alone(&work);
            return None;
        }
        self.now = Some(work);
        Some(question)
    }

    fn keep_unplaced(&mut self) -> bool {
        let is_scene = self.now == Some(Work::Scene);
        let is_placing = self.now == Some(Work::Place);
        if is_placing || is_scene {
            self.now = None;
        }
        if let Some(round) = self.round.as_mut().filter(|_| is_placing) {
            round.place = Some(String::new());
        }
        is_placing || is_scene
    }

    pub fn fail(&mut self, number: u32, is_declined: bool) {
        if self.number != number || self.now.is_none() {
            return;
        }
        if is_declined && self.comes_home() {
            return;
        }
        let desk = self.desk_now();
        if self.now == Some(Work::Errand) {
            self.now = None;
            return self.bring(None);
        }
        if self.keep_unmended() || self.keep_unplaced() {
            return;
        }
        if let Some(Work::Soften(pieces)) = &self.now {
            let pieces = pieces.clone();
            self.soften(&pieces, &serde_json::Value::Null);
            self.touch(Change::Quiet);
        }
        let is_keeping = matches!(self.now, Some(Work::Keep));
        self.now = None;
        match desk {
            _ if is_keeping => self.propose(&serde_json::Value::Null),
            Some(desk) => {
                self.end_start();
                self.stop_at(desk);
                self.trouble = Some(if is_declined {
                    Trouble::Declined
                } else {
                    Trouble::Silent
                });
            }
            None => {}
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
