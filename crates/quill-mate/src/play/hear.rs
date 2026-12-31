use super::{Change, Play, Trouble, Work};
use crate::ask;
use crate::checks::{self, Fault, Wanted};
use crate::pick::Plan;
use crate::{prompts, reading};
use quill_book::book::{By, Chapter, Piece};
use quill_book::words::{count, short};
use serde_json::Value;
use std::sync::Arc;

const TRIES: u32 = 2;
const MARKS: [char; 4] = ['"', '.', '\u{201c}', '\u{201d}'];

impl Play {
    fn places(&self, read: &[Arc<Piece>]) -> Option<(usize, usize)> {
        let from = self.book.place_of(read.first()?.id)?;
        let now = self.book.pieces.get(from..from + read.len())?;
        let mut pairs = now.iter().zip(read);
        let is_same = pairs.all(|(one, two)| one.id == two.id && one.text == two.text);
        is_same.then_some((from, from + read.len() - 1))
    }

    pub fn answer(&mut self, number: u32, text: &str) {
        if self.number != number {
            return;
        }
        let Some(work) = self.now.take() else {
            return;
        };
        let value = ask::read(text).unwrap_or_default();
        let is_kept = matches!(
            work,
            Work::Start
                | Work::Card(_)
                | Work::Read(..)
                | Work::Lines(_)
                | Work::Shorten(..)
                | Work::Title(_)
                | Work::NameChat(_)
        );
        if is_kept {
            self.touch(Change::Quiet);
        }
        match work {
            Work::Start => {
                if let Some(start) = self.start.take() {
                    start.finish(&value, &mut self.book);
                }
            }
            Work::Card(name) => self.fill_card(&name, &value),
            Work::Read(pieces, open) => {
                if let Some((from, place)) = self.places(&pieces) {
                    reading::apply(&mut self.book, from, place, &value, &open);
                    (from..=place).for_each(|place| self.find_speakers(place));
                }
                self.round.iter_mut().for_each(|round| round.is_read = true);
            }
            Work::Plan => {
                let plan = self.plan(&value);
                if let Some(round) = &mut self.round {
                    (round.turn.plan, round.is_planned) = (plan, true);
                }
            }
            Work::Judge(None) => self.judge_writer(&value),
            Work::Judge(Some(text)) => {
                if reading::is_barred(&value, &text) {
                    self.try_again(vec![Fault::Barred], String::new());
                } else {
                    self.finish(&text);
                }
            }
            Work::Lines(piece) => {
                if let Some((place, _)) = self.places(&[piece]) {
                    self.name_speakers(place, &value);
                }
            }
            Work::Shorten(chapter, until) => {
                self.shorten(chapter, until, &ask::field(&value, "short"));
            }
            Work::Title(chapter) => self.name_chapter(chapter, &value),
            Work::Tell => self.hear(text),
            Work::Talk => self.hear_talk(text),
            Work::Keep => self.propose(&value),
            Work::NameChat(chat) => self.name_chat(chat, &value),
            Work::Again(_) => self.hear_again(text),
        }
    }

    fn fill_card(&mut self, name: &str, value: &Value) {
        if let Some(mut card) = self.book.stage.card(name).cloned() {
            reading::fill(&mut card, value, &self.book);
            self.tune(name, |known| *known = card.clone());
        }
        let round = self.round.iter_mut();
        round.for_each(|round| round.has_cards = true);
    }

    fn name_chapter(&mut self, chapter: u32, value: &Value) {
        let is_free = |own: &Chapter| own.title.is_empty();
        if self.book.chapter(chapter).is_some_and(is_free) {
            let title = short(&ask::field(value, "title"), 60);
            self.book
                .name_chapter(chapter, title.trim_matches(MARKS), true);
        }
    }

    fn name_speakers(&mut self, place: usize, value: &Value) {
        let Some(piece) = self.book.piece_mut(place) else {
            return;
        };
        piece.is_heard = true;
        for (place, speaker) in piece.speakers.iter_mut().enumerate() {
            let name = value[(place + 1).to_string()].as_str().unwrap_or_default();
            if speaker.is_empty() && name != prompts::UNCLEAR {
                name.clone_into(speaker);
            }
        }
    }

    fn plan(&self, value: &Value) -> Plan {
        let Some(round) = &self.round else {
            return Plan::default();
        };
        let wanted = self.wanted(&round.turn.lent, false);
        let is_fine = |text: &String| {
            let faults = checks::faults(text, &wanted);
            !text.is_empty() && !faults.iter().any(|fault| fault.is_hard())
        };
        let part = |name: &str| Some(short(&ask::field(value, name), 240)).filter(is_fine);
        let wishes = round.turn.speakers.iter();
        Plan {
            event: part("event").unwrap_or_default(),
            wishes: wishes
                .filter_map(|name| Some((name.clone(), part(name)?)))
                .collect(),
        }
    }

    pub(super) fn wanted<'a>(&'a self, lent: &'a [String], is_cut: bool) -> Wanted<'a> {
        Wanted {
            book: &self.book,
            style: self.style(),
            is_adult_on: self.book.is_adult,
            lent,
            older: &self.older,
            is_cut,
        }
    }

    fn judge_writer(&mut self, value: &Value) {
        let text = self.book.pieces.last().map(|piece| piece.text.clone());
        if !reading::is_barred(value, &text.unwrap_or_default()) {
            let round = self.round.iter_mut();
            round.for_each(|round| round.is_judged = true);
            return;
        }
        let piece = self.book.take_back();
        self.returned = piece.map(|piece| piece.text.clone());
        self.stop();
        self.trouble = Some(Trouble::Young);
    }

    fn shorten(&mut self, chapter: u32, until: usize, text: &str) {
        let range = self.book.range(chapter);
        let is_there = until <= range.len();
        let is_whole = is_there && self.book.is_whole(range.start..range.start + until);
        if is_whole && count(text) >= 5 {
            self.book.sum_up(chapter, until, text);
        } else {
            self.is_resting = true;
        }
    }

    fn hear(&mut self, text: &str) {
        let Some(round) = &self.round else {
            return;
        };
        if checks::is_refusal(text) {
            self.stop();
            self.trouble = Some(Trouble::Declined);
            return;
        }
        let lent = round.turn.lent.clone();
        let wanted = self.wanted(&lent, true);
        let text = checks::cleaned(text, &wanted);
        let faults = checks::faults(&text, &wanted);
        if faults.is_empty() {
            self.accept(text);
            return;
        }
        if round.tries + 1 < TRIES {
            match checks::rescued(&text, &wanted) {
                Some(text) => self.accept(text),
                None => self.try_again(faults, text),
            }
            return;
        }
        let mut found = [text, round.first.clone()].into_iter();
        let found = found.find_map(|text| checks::repaired(&text, &wanted));
        match found {
            Some(text) => self.accept(text),
            None => self.give_up(),
        }
    }

    pub fn end_here(&mut self, text: &str) {
        let is_telling = matches!(self.now, Some(Work::Tell));
        let Some(round) = self.round.as_ref().filter(|_| is_telling) else {
            self.stop();
            return;
        };
        let wanted = self.wanted(&round.turn.lent, true);
        let text = checks::whole(&checks::cleaned(text, &wanted));
        let is_fine = checks::faults(&text, &wanted).is_empty();
        let text = if is_fine {
            Some(text)
        } else {
            checks::rescued(&text, &wanted)
        };
        self.now = None;
        match text {
            Some(text) => self.accept(text),
            None => self.stop(),
        }
    }

    fn give_up(&mut self) {
        self.stop();
        self.trouble = Some(Trouble::Words);
    }

    fn try_again(&mut self, faults: Vec<Fault>, first: String) {
        let Some(round) = &mut self.round else {
            return;
        };
        round.tries += 1;
        if round.tries > TRIES {
            self.give_up();
            return;
        }
        if faults.contains(&Fault::Barred) {
            round.turn.plan = Plan::default();
        }
        (round.faults, round.first) = (faults, first);
    }

    fn accept(&mut self, text: String) {
        if self.needs_judge(&text) {
            self.soon = Some(Work::Judge(Some(text)));
        } else {
            self.finish(&text);
        }
    }

    fn finish(&mut self, text: &str) {
        let Some(round) = self.round.take() else {
            return;
        };
        self.touch(Change::Step);
        let place = self.add_piece(By::Mate, text, round.turn.wishes);
        self.fresh = Some(self.book.pieces[place].id);
        (self.is_resting, self.trouble) = (false, None);
    }
}
