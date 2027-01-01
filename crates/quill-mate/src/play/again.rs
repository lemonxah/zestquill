use super::{Change, Play, Trouble, Work};
use crate::ask::Question;
use quill_book::book::By;
use quill_book::chance::Chance;
use quill_book::chats::Desk;
use std::collections::VecDeque;

pub(super) struct Again {
    pub(super) desk: Desk,
    left: VecDeque<u32>,
    all: usize,
    wish: String,
    play: Option<Box<Play>>,
    question: Option<Question>,
}

impl Again {
    pub(super) fn play(&self) -> Option<&Play> {
        self.play.as_deref()
    }

    pub(super) fn play_mut(&mut self) -> Option<&mut Play> {
        self.play.as_deref_mut()
    }

    fn asked(&self) -> Option<u32> {
        self.play.as_ref().and_then(|play| play.number())
    }
}

impl Play {
    pub fn run_again(&mut self, desk: Desk, ids: &[u32], wish: &str) -> bool {
        let leaf = self.book.leaf(desk).iter();
        let chosen = leaf.filter(|piece| piece.by == By::Mate && ids.contains(&piece.id));
        let left: VecDeque<u32> = chosen.map(|piece| piece.id).collect();
        if left.is_empty() || self.again.is_some() || self.is_busy_at(desk) {
            return false;
        }
        self.stop_idle();
        self.touch(if desk == Desk::Story {
            Change::Step
        } else {
            Change::Quiet
        });
        self.again = Some(Box::new(Again {
            desk,
            all: left.len(),
            left,
            wish: wish.trim().to_owned(),
            play: None,
            question: None,
        }));
        self.touch(Change::Quiet);
        true
    }

    pub fn again(&mut self) -> bool {
        let last = self.book.pieces.last().map(|piece| piece.id);
        last.is_some_and(|last| self.can_do_again() && self.run_again(Desk::Story, &[last], ""))
    }

    pub fn answers_after(&self, desk: Desk, id: u32) -> Vec<u32> {
        let leaf = self.book.leaf(desk).iter();
        let later = leaf.skip_while(|piece| piece.id != id).skip(1);
        let hers = later.filter(|piece| piece.by == By::Mate);
        hers.map(|piece| piece.id).collect()
    }

    pub fn again_now(&self) -> Option<(Desk, u32, usize, usize)> {
        let again = self.again.as_ref()?;
        let now = *again.left.front()?;
        Some((again.desk, now, again.all - again.left.len() + 1, again.all))
    }

    fn scratch(&mut self, id: u32, wish: &str) -> Option<Box<Play>> {
        let piece = self.book.pieces.get(self.book.place_of(id)?)?.clone();
        let chance = Chance::from(self.chance.number());
        let before = self.book.at(self.book.moment_before(id)?).into_owned();
        let mut play = Self::new(before, self.way, chance);
        play.shared.clone_from(&self.shared);
        play.stale = self.stale.clone();
        play.rests = self.rests;
        play.older = vec![piece.text.clone()];
        (play.ahead, play.is_leading) = (self.ahead_of(id), self.is_leading);
        let wishes = piece.wishes.iter().cloned();
        let wish = Some(wish.to_owned()).filter(|wish| !wish.is_empty());
        play.begin_round(wishes.chain(wish).collect());
        Some(Box::new(play))
    }

    pub(super) fn again_work(&mut self) -> Option<Work> {
        let again = self.again.as_ref()?;
        let Some(id) = again.left.front().copied() else {
            self.again = None;
            return None;
        };
        if matches!(again.desk, Desk::Chat(_)) {
            return Some(Work::Again(id));
        }
        if again.play.is_none() {
            let wish = again.wish.clone();
            let play = self.scratch(id, &wish);
            let trouble = play.as_ref().is_none_or(|play| !play.is_writing());
            if trouble {
                let known = play.and_then(|play| play.trouble.clone());
                self.end_again(known);
                return None;
            }
            self.again.as_mut()?.play = play;
        }
        let again = self.again.as_mut()?;
        again.question = again.play.as_mut()?.ask();
        if again.question.is_none() {
            let trouble = again.play.as_mut().and_then(|play| play.trouble.take());
            self.end_again(trouble);
            return None;
        }
        Some(Work::Again(id))
    }

    fn end_again(&mut self, trouble: Option<Trouble>) {
        (self.again, self.is_talk_home) = (None, false);
        self.trouble = Some(trouble.unwrap_or(Trouble::Words));
        self.touch(Change::Quiet);
    }

    pub(super) fn asked_again(&mut self) -> Option<Question> {
        let (desk, id) = self.again_now().map(|(desk, id, ..)| (desk, id))?;
        if let Desk::Chat(chat) = desk {
            let wish = self.again.as_ref()?.wish.clone();
            return self.talk_before(chat, Some(id), &wish);
        }
        let question = self.again.as_mut()?.question.take()?;
        Some(Question {
            number: self.number,
            ..question
        })
    }

    pub(super) fn hear_again(&mut self, text: &str) {
        let Some((desk, id, ..)) = self.again_now() else {
            return;
        };
        if let Desk::Chat(_) = desk {
            match self.fine_talk(text) {
                Ok(text) => self.take_over(desk, id, &text),
                Err(Trouble::Declined) if self.talk_comes_home() => {}
                Err(trouble) => self.end_again(Some(trouble)),
            }
            return;
        }
        let Some(again) = self.again.as_mut() else {
            return;
        };
        let number = again.asked();
        let Some((play, number)) = again.play.as_mut().zip(number) else {
            return;
        };
        play.answer(number, text);
        self.used.clone_from(&play.used);
        let rests = play.rests;
        let known = play.lines();
        let is_writing = play.is_writing();
        self.rests = self.rests.max(rests);
        self.take_lines(known);
        if is_writing {
            return;
        }
        let Some(play) = self.again.as_mut().and_then(|again| again.play.as_mut()) else {
            return;
        };
        let new = play.take_fresh().and_then(|_| play.book.pieces.last());
        let new = new.map(|piece| piece.text.clone());
        let trouble = play.trouble.clone();
        match new {
            Some(new) => self.take_over(desk, id, &new),
            None => self.end_again(trouble),
        }
    }

    fn take_over(&mut self, desk: Desk, id: u32, text: &str) {
        match desk {
            Desk::Story => {
                if let Some(place) = self.book.place_of(id) {
                    self.change_piece(place, |piece| {
                        piece.is_asking = !piece.add_take(text);
                    });
                }
            }
            Desk::Chat(_) => {
                let is_here = !self.is_out;
                if let Some(piece) = self.book.leaf_mut(desk, id) {
                    piece.is_asking = !piece.add_take(text);
                    piece.is_local |= is_here;
                }
                self.touch(Change::Quiet);
            }
        }
        (self.fresh, self.is_talk_home) = (Some(id), false);
        if let Some(again) = &mut self.again {
            again.left.pop_front();
            again.play = None;
            if again.left.is_empty() {
                self.again = None;
            }
        }
    }

    pub fn choose(&mut self, desk: Desk, id: u32, take: usize) {
        if desk == Desk::Story {
            self.touch(Change::Step);
        }
        let choose = |piece: &mut quill_book::book::Piece| {
            piece.is_asking = false;
            if take < piece.takes.len() {
                piece.pick(take);
            } else {
                piece.keep_hand();
            }
        };
        match desk {
            Desk::Story => {
                if let Some(place) = self.book.place_of(id) {
                    self.change_piece(place, choose);
                }
            }
            Desk::Chat(_) => {
                if let Some(piece) = self.book.leaf_mut(desk, id) {
                    choose(piece);
                }
            }
        }
        self.touch(Change::Quiet);
    }
}
