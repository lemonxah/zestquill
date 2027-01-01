use super::{Play, Trouble, Work};
use crate::ask::{self, Job, Question};
use crate::outside::{self, Home, LEFT_OUT};
use crate::{asides, known, prompts};
use quill_book::book::{Book, Piece, prose};
use quill_book::chats::Desk;
use serde_json::Value;
use std::sync::Arc;

const RESTS: u8 = 3;
const LONGEST: usize = 6000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pen {
    #[default]
    Own,
    Both,
    Hosted,
}

fn end_of(text: &str) -> &str {
    let from = text.len().saturating_sub(LONGEST);
    let from = (from..text.len()).find(|at| text.is_char_boundary(*at));
    &text[from.unwrap_or(0)..]
}

impl Play {
    pub fn home_of(&self, book: &Book, words: &str) -> Option<Home> {
        if self.rests > 0 && self.way.pen == Pen::Both {
            return Some(Home::Declined);
        }
        let heard = asides::split(words);
        let own = outside::why(&heard.text, book.is_adult);
        if own.is_some() || outside::is_left(&heard.text) {
            return own;
        }
        outside::stays(book, &heard.wishes)
    }

    pub fn talk_home(&self, book: &Book, words: &str) -> Option<Home> {
        outside::why(words, book.is_adult)
    }

    pub(super) fn is_outside(&self) -> bool {
        let round = self.round.as_ref();
        self.way.pen != Pen::Own && round.is_some_and(|round| round.home.is_none())
    }

    pub(super) fn first_home(&mut self) -> Option<Home> {
        if self.rests == 0 || self.way.pen != Pen::Both {
            return None;
        }
        self.rests -= 1;
        Some(Home::Declined)
    }

    pub(super) fn find_home(&mut self) {
        let Some(round) = self.round.as_ref().filter(|_| self.is_outside()) else {
            return;
        };
        let is_adult = self.book.is_adult;
        let home = if round.told.is_begun() {
            outside::why(round.told.end(), is_adult)
        } else if round.is_ready {
            None
        } else {
            let mut beside = self.older.clone();
            beside.push(self.ahead());
            let mut beside = beside.iter();
            let near = outside::stays(&self.book, &round.turn.wishes);
            near.or_else(|| beside.find_map(|text| outside::why(text, is_adult)))
        };
        if home.is_some() {
            self.keep_home(home);
        }
    }

    pub(super) fn keep_home(&mut self, home: Option<Home>) {
        if let Some(round) = &mut self.round {
            (round.home, round.is_ready) = (home, false);
        }
    }

    pub(super) fn has_nobody(&self) -> bool {
        self.way.pen == Pen::Hosted && !self.is_outside()
    }

    pub(super) fn end_alone(&mut self, work: &Work) {
        self.now = None;
        match self.desk_of(work) {
            Some(desk) => {
                self.stop_at(desk);
                self.trouble = Some(Trouble::Alone);
            }
            None => self.is_resting = true,
        }
    }

    fn can_come_home(&self) -> bool {
        self.is_out && self.way.pen == Pen::Both
    }

    pub(super) fn round_comes_home(&mut self) -> bool {
        if !self.can_come_home() || self.round.is_none() {
            return false;
        }
        self.keep_home(Some(Home::Declined));
        (self.rests, self.is_out) = (RESTS, false);
        true
    }

    pub(super) fn talk_comes_home(&mut self) -> bool {
        let is_possible = self.can_come_home();
        if is_possible {
            (self.is_talk_home, self.is_out) = (true, false);
        }
        is_possible
    }

    pub(super) fn comes_home(&mut self) -> bool {
        let is_home = match self.now {
            Some(Work::Tell) => self.round_comes_home(),
            Some(Work::Talk) => self.talk_comes_home(),
            Some(Work::Again(_)) => match self.again.as_mut().and_then(|own| own.play_mut()) {
                Some(play) => {
                    let is_home = play.comes_home();
                    if is_home {
                        self.rests = RESTS;
                    }
                    is_home
                }
                None => self.talk_comes_home(),
            },
            _ => false,
        };
        if is_home {
            self.now = None;
        }
        is_home
    }

    pub(super) fn unsoftened(&self) -> Option<Work> {
        if self.way.pen != Pen::Both {
            return None;
        }
        let book = &self.book;
        let runs = outside::runs(book, known::window(book)).into_iter().rev();
        let own = runs.map(|run| {
            let own = book.pieces[run].iter().filter(|piece| !piece.is_local);
            own.cloned().collect::<Vec<Arc<Piece>>>()
        });
        let is_open = |own: &Vec<Arc<Piece>>| {
            let last = own.last();
            last.is_some_and(|piece| piece.neutral.trim().is_empty())
        };
        own.filter(is_open).map(Work::Soften).next()
    }

    pub(super) fn unsoftened_and_over(&self) -> Option<Work> {
        let work = self.unsoftened()?;
        let last = self.book.pieces.last().map(|piece| piece.id);
        let Work::Soften(pieces) = &work else {
            return None;
        };
        let is_over = pieces.last().map(|piece| piece.id) != last;
        is_over.then_some(work)
    }

    pub(super) fn softening(&self, pieces: &[Arc<Piece>]) -> Question {
        let text = prose(pieces);
        let asked = prompts::soften(end_of(&text));
        self.form(Job::Soften, asked, 60, 0.2)
    }

    pub(super) fn soften(&mut self, pieces: &[Arc<Piece>], value: &Value) {
        let line = ask::field(value, "line");
        let line = known::ended(line.trim_matches(['"', '\u{201c}', '\u{201d}']));
        let line = if outside::is_fine_line(&line) {
            line
        } else {
            LEFT_OUT.to_owned()
        };
        for (place, own) in pieces.iter().enumerate() {
            let is_last = place + 1 == pieces.len();
            let known = self.book.place_of(own.id);
            let known = known.and_then(|place| self.book.piece_mut(place));
            if let Some(piece) = known {
                piece.neutral = if is_last { line.clone() } else { String::new() };
            }
        }
    }

    pub fn rests(&self) -> u8 {
        self.rests
    }

    pub fn desk_next(&self) -> Desk {
        let again = self.again_now().map(|(desk, ..)| desk);
        let talk = self.talks.first().map(|chat| Desk::Chat(*chat));
        let is_story = self.is_writing() || self.is_starting();
        let talk = talk.filter(|_| !is_story);
        talk.or(again).unwrap_or(Desk::Story)
    }

    pub(super) fn lines(&self) -> Vec<(u32, String)> {
        let own = self.book.pieces.iter();
        let own = own.filter(|own| !own.neutral.is_empty());
        own.map(|own| (own.id, own.neutral.clone())).collect()
    }

    pub(super) fn take_lines(&mut self, lines: Vec<(u32, String)>) {
        for (id, line) in lines {
            let place = self.book.place_of(id);
            let place = place.filter(|place| self.book.pieces[*place].neutral.is_empty());
            if let Some(piece) = place.and_then(|place| self.book.piece_mut(place)) {
                piece.neutral = line;
            }
        }
    }
}

#[cfg(test)]
#[path = "leave_tests.rs"]
mod tests;
