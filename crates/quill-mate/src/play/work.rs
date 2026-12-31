use super::{Change, Play, Work, longer};
use crate::asides::{self, Order};
use crate::ask::{self, Form, Job, Question};
use crate::pick::Turn;
use crate::seeds::{DAYS, SPEECHES};
use crate::style::{LONGER, Style};
use crate::{known, pick, prompts, recall, stay};
use quill_book::book::{By, Card, Chapter, Owner, Piece, prose};
use quill_book::way::Mode;
use quill_book::words::{count, plain};
use std::sync::Arc;

const TOGETHER: usize = 4;
const GROUP: usize = 6000;
const OPEN: usize = 8;
const LINES: usize = 24;
const FEWER: usize = 16;
const WORDS: usize = 60;
const HEAT: f32 = 0.8;
const HOTTER: f32 = 0.95;
const COOL: f32 = 0.2;
const TOKENS: usize = 2;

type Asked = (String, String, Form);

impl Play {
    pub(super) fn together(&self, place: usize) -> (usize, usize) {
        let pieces = &self.book.pieces;
        let mut from = place;
        let mut long = pieces[place].text.len();
        while from > 0 && place - from + 1 < TOGETHER {
            let before = &pieces[from - 1];
            long += before.text.len();
            let is_same = before.chapter == pieces[place].chapter;
            if !before.is_waiting() || !is_same || long > GROUP {
                break;
            }
            from -= 1;
        }
        (from, place)
    }

    fn unread(&self) -> Option<usize> {
        let from = self.book.recent();
        let recent = self.book.pieces[from..].iter();
        let place = recent.rev().position(|piece| piece.is_waiting())?;
        Some(self.book.pieces.len() - 1 - place)
    }

    fn older(&self) -> Option<usize> {
        let pieces = &self.book.pieces;
        let first = pieces.iter().position(|piece| piece.is_waiting())?;
        let mut last = first;
        while last + 1 < pieces.len()
            && pieces[last + 1].is_waiting()
            && self.together(last + 1).0 <= first
        {
            last += 1;
        }
        Some(last)
    }

    fn unheard(&self) -> Option<Arc<Piece>> {
        let piece = self.book.pieces.last()?;
        let is_unclear = piece.speakers.iter().any(String::is_empty);
        let is_open = piece.by == By::Mate && !piece.is_heard && is_unclear;
        is_open.then(|| piece.clone())
    }

    fn reading(&self, place: usize) -> Work {
        let (from, _) = self.together(place);
        let open = self.book.open_points();
        let open = open.iter().rev().take(OPEN).rev();
        let open = open.map(|note| note.id).collect();
        Work::Read(self.book.pieces[from..=place].to_vec(), open)
    }

    fn unsummed(&self) -> Option<Work> {
        for chapter in &self.book.chapters {
            let range = self.book.range(chapter.id);
            let is_now = chapter.id == self.book.now;
            let until = chapter.sums.last().map_or(0, |sum| sum.until);
            let end = if is_now {
                self.book.recent().clamp(range.start, range.end) - range.start
            } else {
                range.len()
            };
            let left = range.start + until.min(end)..range.start + end;
            if left.is_empty() || !self.book.is_whole(left.clone()) {
                continue;
            }
            if left.len() >= LINES {
                return Some(Work::Shorten(chapter.id, until + FEWER));
            }
            let told = self.book.pieces[left].iter();
            let told: usize = told.map(|piece| count(&piece.happened)).sum();
            if !is_now && told > WORDS {
                return Some(Work::Shorten(chapter.id, end));
            }
        }
        None
    }

    fn untitled(&self) -> Option<Work> {
        let is_open = |chapter: &&Chapter| {
            let range = self.book.range(chapter.id);
            let is_free = chapter.title.is_empty() && !chapter.is_proposed;
            is_free && chapter.id != self.book.now && range.len() > 2 && self.book.is_whole(range)
        };
        let chapter = self.book.chapters.iter().find(is_open)?;
        Some(Work::Title(chapter.id))
    }

    fn round_work(&mut self) -> Option<Work> {
        let round = self.round.as_ref()?;
        let last = self.book.pieces.last();
        let last = last.filter(|piece| piece.by == By::Writer);
        let needs_judge = last.is_some_and(|piece| self.needs_judge(&piece.text));
        if needs_judge && !round.is_judged {
            return Some(Work::Judge(None));
        }
        if !round.is_ready {
            self.prepare();
        }
        Some(Work::Tell)
    }

    pub(super) fn work(&mut self) -> Option<Work> {
        if self.start.is_some() {
            return Some(Work::Start);
        }
        if self.round.is_some() {
            return self.round_work();
        }
        if !self.talks.is_empty() {
            return Some(Work::Talk);
        }
        if self.keep.is_some() {
            return Some(Work::Keep);
        }
        if self.again.is_some() {
            return self.again_work();
        }
        if self.is_resting || self.is_typing {
            return None;
        }
        self.idle_work()
    }

    fn idle_work(&self) -> Option<Work> {
        if let Some(place) = self.unread() {
            return Some(self.reading(place));
        }
        if let Some(piece) = self.unheard() {
            return Some(Work::Lines(piece));
        }
        let is_told = !self.book.pieces.is_empty();
        let is_empty = |card: &&Card| {
            let is_wanted = card.owner == Owner::Mate || is_told && card.owner == Owner::Shared;
            card.is_here && !card.is_filled && is_wanted
        };
        if let Some(card) = self.book.stage.cast.iter().find(is_empty) {
            return Some(Work::Card(card.name.clone()));
        }
        if let Some(place) = self.older() {
            return Some(self.reading(place));
        }
        let sums = self.unsummed().or_else(|| self.untitled());
        sums.or_else(|| self.unnamed_chat())
    }

    fn prepare(&mut self) {
        let wishes = self.round.as_ref().map(|round| round.turn.wishes.clone());
        let wishes = wishes.unwrap_or_default().into_iter();
        let orders: Vec<Order> = wishes
            .filter_map(|wish| asides::order(&wish, &self.book.stage))
            .collect();
        let answers = orders.iter().find_map(|order| match order {
            Order::Answer(names) => Some(names.clone()),
            _ => None,
        });
        let is_hers = |name: &String| {
            let card = self.book.stage.card(name);
            card.is_some_and(|card| card.owner != Owner::Writer)
        };
        let answers: Option<Vec<String>> =
            answers.map(|names| names.into_iter().filter(is_hers).collect());
        let speakers = if self.way.is_large && answers.is_none() {
            let here = self.book.stage.here();
            let here = here.filter(|card| card.owner != Owner::Writer);
            here.map(|card| card.name.clone()).collect()
        } else {
            answers.unwrap_or_else(|| pick::speakers(&self.book, &mut self.chance))
        };
        let lent = orders.into_iter().filter_map(|order| match order {
            Order::Lend(name) => Some(name),
            _ => None,
        });
        let mut lent: Vec<String> = lent.collect();
        if self.is_help() {
            let own = self.book.stage.of(Owner::Writer);
            lent.extend(own.map(|card| card.name.clone()));
        }
        let is_staying = self.way.is_staying && {
            let wishes = self.round.as_ref().map(|round| &round.turn.wishes[..]);
            stay::is_on(&self.book, wishes.unwrap_or_default())
        };
        let nudge = if self.is_help() || is_staying {
            String::new()
        } else {
            let nudge = pick::nudge(&mut self.book, &speakers, &mut self.chance);
            if !nudge.is_empty() {
                self.touch(Change::Quiet);
            }
            nudge
        };
        if let Some(round) = &mut self.round {
            round.turn.speakers = speakers;
            round.turn.lent = lent;
            round.turn.nudge = nudge;
            round.turn.is_staying = is_staying;
            round.is_ready = true;
        }
    }

    fn form(&self, job: Job, asked: Asked, length: u32, heat: f32) -> Question {
        let (system, words, form) = asked;
        Question {
            number: self.number,
            job,
            system,
            turns: Vec::new(),
            words,
            form: Some(form),
            length,
            heat,
        }
    }

    pub(super) fn question(&mut self, work: &Work) -> Option<Question> {
        let book = &self.book;
        Some(match work {
            Work::Start => {
                let start = self.start.as_ref()?;
                self.form(Job::Start, start.asked(), 400, HEAT)
            }
            Work::Card(name) => {
                let seed = self.chance.number();
                let card = self.book.stage.card(name)?;
                let speech = &SPEECHES[seed as usize % SPEECHES.len()];
                let day = DAYS[(seed >> 8) as usize % DAYS.len()];
                let memory = recall::told(&self.memory());
                let asked = prompts::card(&self.book, card, speech.how, speech.like, day, &memory);
                self.form(Job::Card, asked, 420, HEAT)
            }
            Work::Read(pieces, open) => {
                let known = |id: &u32| book.notes.iter().find(|note| note.id == *id);
                let open: Vec<_> = open.iter().filter_map(known).collect();
                let by = pieces.last()?.by;
                let asked = prompts::read(book, &prose(pieces), by, &open);
                self.form(Job::Read, asked, 420, COOL)
            }
            Work::Judge(text) => {
                let last = book.pieces.last().map(|piece| piece.text.clone());
                let text = text.clone().or(last)?;
                self.form(Job::Judge, prompts::judge(&text), 40, 0.0)
            }
            Work::Lines(piece) => self.form(Job::Lines, prompts::lines(book, piece), 120, 0.0),
            Work::Shorten(chapter, until) => {
                let start = book.range(*chapter).start;
                let known = book.chapter(*chapter)?.sums.last();
                let from = known.map_or(0, |sum| sum.until);
                let lines = book.pieces.get(start + from..start + until)?.iter();
                let lines: Vec<&str> = lines.map(|piece| piece.happened.as_str()).collect();
                let known = known.map_or("", |sum| &sum.text);
                self.form(Job::Shorten, prompts::shorten(known, &lines), 400, COOL)
            }
            Work::Title(chapter) => {
                let asked = prompts::title(&book.summary(*chapter));
                self.form(Job::Title, asked, 60, HEAT)
            }
            Work::Tell => self.telling()?,
            Work::Talk => self.talking()?,
            Work::Keep => self.form(Job::Keep, self.keeping()?, 700, COOL),
            Work::NameChat(chat) => self.form(Job::Title, self.naming(*chat)?, 60, COOL),
            Work::Again(_) => self.asked_again()?,
        })
    }

    pub(super) fn style(&self) -> Style {
        let mut style = Style::of(&self.book);
        style.length = self.way.lengths.of(self.book.way.turns);
        let turn = self.round.as_ref().map(|round| &round.turn);
        style.is_staying = turn.is_some_and(|turn| turn.is_staying);
        let wishes = turn.map(|turn| turn.wishes.join(" "));
        let wishes = plain(&wishes.unwrap_or_default());
        let has = |word: &str| wishes.iter().any(|known| known == word);
        if has("longer") || has("long") {
            style.length = (style.length * 2).max(LONGER);
        } else if has("shorter") || has("short") {
            style.length = (style.length / 2).max(12);
        }
        style
    }

    fn is_help(&self) -> bool {
        self.book.way.mode == Mode::Help
    }

    fn telling(&mut self) -> Option<Question> {
        let round = self.round.as_ref()?;
        let then = self.book.at(self.book.moment());
        let style = self.style();
        let bare = style.is_staying.then(|| stay::without_plot(&then));
        let book = bare.as_ref().unwrap_or(&then);
        let mut used = self.memory();
        used.retain(|chosen| !style.is_staying || !chosen.part.is_plot());
        let (first, part) = (
            longer::part(style, 0),
            longer::part(style, round.told.count()),
        );
        let more = round.told.is_begun().then(|| {
            let is_last = longer::is_last(style, round.told.count());
            prompts::more(book, &round.turn, &part.wish(), is_last, &round.faults)
        });
        let faults: &[_] = if more.is_some() { &[] } else { &round.faults };
        let memory = recall::told(&used);
        let wish = first.wish();
        let turn = Turn {
            ahead: self.ahead(),
            ..round.turn.clone()
        };
        let stage = prompts::stage(book, &turn, &memory, &wish, faults, &self.older);
        let mut turns = prompts::turns(&book.pieces[known::window(book)..]);
        let last = turns.pop_if(|(side, _)| *side == ask::Side::Asks);
        let mut words = last.map_or(stage.clone(), |(_, text)| format!("{text}\n\n{stage}"));
        if let Some(more) = more {
            turns.push((ask::Side::Asks, words));
            turns.push((ask::Side::Answers, round.told.end().to_owned()));
            words = more;
        }
        let is_again = round.tries > 0 || round.told.is_tried() || !self.older.is_empty();
        let question = Question {
            number: self.number,
            job: Job::Tell,
            system: if self.is_help() {
                prompts::passage(book, style)
            } else {
                prompts::tell(book, style, book.is_adult)
            },
            turns,
            words,
            form: None,
            length: u32::try_from(part.most() * TOKENS + 40).unwrap_or(600),
            heat: if is_again { HOTTER } else { HEAT },
        };
        self.used = used;
        Some(question)
    }
}
