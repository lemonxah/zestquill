use super::{Pen, Play, Question, Work};
use crate::ask::{self, Job, Side};
use crate::stale::Hit;
use crate::style::Form;
use crate::{checks, clauses, guard, habits, marks, prompts, worn};
use quill_book::book::By;
use quill_book::words::{count, has_phrase, is_alike, is_ended, sentences};
use serde_json::Value;

const MENDS: u32 = 2;
const MOST: usize = 10;
const LOOKS_AT: usize = 4;
const TIRED: usize = 6;
const LEAST: usize = 2;
const ROOM: usize = 24;
const TOKENS: usize = 3;
const HOTTER: f32 = 0.95;
const COMPARES: [&str; 5] = ["like a", "like an", "like the", "as if", "as though"];

fn is_plain(new: &str, old: &str) -> bool {
    COMPARES
        .iter()
        .all(|words| !has_phrase(new, words) || has_phrase(old, words))
}

fn is_there(text: &[String], hit: &Hit, new: &str) -> bool {
    let parts = sentences(new);
    let mut others = text.iter().filter(|one| **one != hit.sentence);
    others.any(|one| {
        let is_known = |new: &str| is_alike(one, new) || count(new) > LEAST && one == new;
        is_known(new) || parts.iter().any(|part| is_known(part))
    })
}

impl Play {
    fn hits(&self, text: &str) -> Vec<Hit> {
        let mut hits = self.stale.hits(text);
        if self.stale.is_empty() {
            return hits;
        }
        let mut again = worn::again(&self.book, text);
        if !guard::is_intimate(text) {
            again.extend(habits::hits(&self.book, text));
        }
        for hit in again {
            let is_new = |own: &Hit| (own.line, own.place) != (hit.line, hit.place);
            if hits.iter().all(is_new) {
                hits.push(hit);
            }
        }
        hits.sort_by_key(|hit| (hit.line, hit.place));
        hits.truncate(MOST);
        hits
    }

    pub(super) fn is_to_mend(&self, text: &str) -> bool {
        let Some(round) = self.round.as_ref().filter(|_| self.way.pen != Pen::Hosted) else {
            return false;
        };
        let is_first = round.mends == 0 && !self.hits(text).is_empty();
        is_first || round.mends < MENDS && !self.stale.hits(text).is_empty()
    }

    pub(super) fn tired(&self) -> Vec<String> {
        let hers = self.book.pieces.iter().rev();
        let hers = hers.filter(|piece| piece.by == By::Mate).take(LOOKS_AT);
        let hits = hers.flat_map(|piece| self.stale.hits(&piece.text));
        let mut tired: Vec<String> = Vec::new();
        for hit in hits {
            if !tired.contains(&hit.words) && tired.len() < TIRED {
                tired.push(hit.words);
            }
        }
        tired
    }

    pub(super) fn mending(&mut self, text: &str) -> Option<Question> {
        let hits = self.hits(text);
        let is_begun = self.round.as_ref()?.told.is_begun();
        let mut question = self.telling_for(false)?;
        let (words, form) = prompts::mend(&hits);
        let asked = std::mem::replace(&mut question.words, words);
        if is_begun {
            question.turns.pop();
        } else {
            question.turns.push((Side::Asks, asked));
        }
        question.turns.push((Side::Answers, text.to_owned()));
        let long: usize = hits.iter().map(|hit| count(&hit.sentence) + ROOM).sum();
        question.length = u32::try_from(long * TOKENS).unwrap_or(600);
        (question.job, question.form) = (Job::Mend, Some(form));
        question.heat = HOTTER;
        Some(question)
    }

    pub(super) fn mend(&mut self, text: &str, value: &Value) {
        let Some(round) = &mut self.round else {
            return;
        };
        round.mends += 1;
        let lent = round.turn.lent.clone();
        let wanted = self.wanted(&lent, false);
        let known = checks::faults(text, &wanted);
        let mut mended = text.to_owned();
        for (place, hit) in self.hits(text).iter().enumerate().rev() {
            let new = ask::field(value, &(place + 1).to_string());
            let new = match wanted.style.form {
                Form::Prose => marks::fitting(&hit.sentence, &new, &self.book),
                Form::Script => Some(new),
            };
            let Some(new) = new else {
                continue;
            };
            let most = count(&hit.sentence) * 2 + ROOM;
            let own = sentences(&mended);
            let is_fine = (LEAST..=most).contains(&count(&new))
                && is_ended(&new)
                && is_plain(&new, &hit.sentence)
                && clauses::is_in(&new, wanted.style.tense, &self.book)
                && self.stale.words(&new).is_none()
                && !has_phrase(&new, &hit.words)
                && !checks::is_refusal(&new)
                && !is_there(&own, hit, &new);
            if !is_fine {
                continue;
            }
            let next = hit.put(&mended, &new);
            let faults = checks::faults(&next, &wanted);
            if faults.iter().all(|fault| known.contains(fault)) {
                mended = next;
            }
        }
        self.accept(mended);
    }

    pub(super) fn keep_unmended(&mut self) -> bool {
        match self.now.take() {
            Some(Work::Mend(text)) => {
                let round = self.round.iter_mut();
                round.for_each(|round| round.mends = MENDS);
                self.accept(text);
                true
            }
            now => {
                self.now = now;
                false
            }
        }
    }
}
