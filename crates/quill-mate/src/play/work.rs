use super::{Change, LARGE, Pen, Play, Trouble, Work, longer};
use crate::asides::{self, Order};
use crate::ask::{self, Form, Job, Question};
use crate::gather::{self, Part};
use crate::guard::Bar;
use crate::pick::Turn;
use crate::present::{self, Gate};
use crate::seeds::{DAYS, SPEECHES};
use crate::settled::Settled;
use crate::style::{LONGER, Style};
use crate::{checks, dead, known, opening, outside, pick, prompts, recall, scene, sparks, stay};
use quill_book::book::{Book, By, Card, Chapter, Owner, Piece, prose};
use quill_book::chats::Desk;
use quill_book::genre::EROTICA;
use quill_book::way::Mode;
use quill_book::words::{count, plain};
use std::borrow::Cow;
use std::sync::Arc;

const TOGETHER: usize = 4;
const GROUP: usize = 6000;
const OPEN: usize = 8;
const LINES: usize = 24;
const FEWER: usize = 16;
const WORDS: usize = 60;
const HEAT: f32 = 0.8;
const HOTTER: f32 = 0.95;
pub(super) const COOL: f32 = 0.2;
const TOKENS: usize = 2;
const NEAR: usize = 5;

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

    fn unread_answer(&self) -> Option<usize> {
        let last = self.book.pieces.len().checked_sub(1)?;
        let mut near = self.book.pieces[last.saturating_sub(1)..].iter();
        let is_open = near.any(|piece| piece.by == By::Mate && piece.is_waiting());
        (is_open && self.older.is_empty()).then_some(last)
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

    fn ungathered(&self) -> Option<Work> {
        if self.way.is_silent {
            return None;
        }
        let pieces = &self.book.pieces;
        let part = |piece: &Piece| Part::of(piece).filter(|_| !piece.is_waiting());
        let last = pieces.last().and_then(|piece| part(piece));
        let place = match last {
            Some(_) => pieces.len() - 1,
            None => pieces.iter().position(|piece| part(piece).is_some())?,
        };
        let own = part(&pieces[place])?;
        let is_same =
            |piece: &Piece| part(piece) == Some(own) && piece.chapter == pieces[place].chapter;
        let mut long = pieces[place].text.len();
        let mut fits = |piece: &Piece, many: usize| {
            long += piece.text.len();
            many < TOGETHER && long <= GROUP && is_same(piece)
        };
        let (mut from, mut until) = (place, place);
        while from > 0 && fits(&pieces[from - 1], until - from + 1) {
            from -= 1;
        }
        while until + 1 < pieces.len() && fits(&pieces[until + 1], until - from + 1) {
            until += 1;
        }
        Some(Work::Gather(pieces[from..=until].to_vec(), own))
    }

    pub fn has_records_to_make(&self, book: &Book) -> bool {
        let mut pieces = book.pieces.iter();
        !self.way.is_silent && pieces.any(|piece| piece.is_waiting() || piece.noted < 2)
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
        self.find_home();
        if self.has_nobody() {
            self.end_alone(&Work::Tell);
            return None;
        }
        let has_own = self.way.pen != Pen::Hosted;
        let round = self.round.as_ref()?;
        let last = self.book.pieces.last();
        let last = last.filter(|piece| piece.by == By::Writer);
        let needs_judge = last.is_some_and(|piece| self.needs_judge(&piece.text));
        if needs_judge && !round.is_judged {
            return Some(Work::Judge(None));
        }
        if !round.is_ready {
            let is_new = has_own && !round.has_looked;
            let place = self.unread_answer().filter(|_| is_new);
            if let Some(place) = place {
                let round = self.round.iter_mut();
                round.for_each(|round| round.has_looked = true);
                return Some(self.reading(place));
            }
            let open = if self.is_outside() {
                self.unsoftened()
            } else {
                self.unclear()
            };
            if open.is_some() {
                return open;
            }
            if let Some(trouble) = self.trouble.take() {
                self.stop_at(Desk::Story);
                self.trouble = Some(trouble);
                return None;
            }
            if has_own && self.is_to_place() {
                return Some(Work::Place);
            }
            if has_own && self.is_to_see() {
                return Some(Work::Scene);
            }
            self.prepare();
        }
        Some(Work::Tell)
    }

    fn is_to_place(&self) -> bool {
        let round = self.round.as_ref().filter(|round| round.place.is_none());
        round.is_some_and(|round| {
            let wishes = &round.turn.wishes;
            let is_staying = self.way.is_staying && stay::is_on(&self.book, wishes);
            let is_open = !is_staying || self.book.pieces.is_empty();
            self.is_help() && is_open && opening::is_to_find(&self.book, wishes)
        })
    }

    fn faced(&self) -> &str {
        let known = self.faced.as_ref().filter(|(id, _)| {
            let place = self.book.place_of(*id);
            place.is_some_and(|place| place + NEAR >= self.book.pieces.len())
        });
        known.map_or("", |(_, name)| name)
    }

    fn is_to_see(&mut self) -> bool {
        let Some(round) = self.round.as_ref().filter(|round| !round.has_cue) else {
            return false;
        };
        let is_staying = self.way.is_staying && stay::is_on(&self.book, &round.turn.wishes);
        let is_fit = !self.is_help() && !self.is_outside() && !is_staying;
        let is_to_see = is_fit && scene::is_to_ask(&self.book, self.faced());
        if let Some(round) = self.round.as_mut().filter(|_| is_to_see) {
            round.has_cue = true;
        }
        is_to_see
    }

    pub(super) fn see(&mut self, value: &serde_json::Value) {
        let cue = scene::heard(&self.book, value, self.faced());
        let last = self.book.pieces.last().map(|piece| piece.id);
        let new = if cue.is_new {
            Some(cue.to.clone())
        } else {
            scene::noticed(&self.book)
        };
        if let Some((last, new)) = last.zip(new) {
            self.faced = Some((last, new));
        } else if !cue.to.is_empty() {
            self.faced = None;
        }
        if let Some(round) = &mut self.round {
            round.turn.cue = cue;
        }
    }

    fn unclear(&mut self) -> Option<Work> {
        let round = self.round.as_ref().filter(|_| self.book.is_adult)?;
        let wishes = &round.turn.wishes;
        let Some(Bar::Unclear(names)) = checks::bar(&self.book, &wishes.join(". ")) else {
            return None;
        };
        if let Some(name) = names.iter().find(|name| self.can_find_age(name)) {
            return Some(Work::Card(name.clone()));
        }
        if stay::goes_on(&self.book, wishes) {
            self.trouble = Some(Trouble::Ages(names));
        }
        None
    }

    pub(super) fn work(&mut self) -> Option<Work> {
        if self.way.pen == Pen::Hosted {
            self.end_start();
            if self.keep.is_some() {
                self.propose(&serde_json::Value::Null);
            }
            self.bring(None);
        }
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
        if self.errand.is_some() {
            return Some(Work::Errand);
        }
        if self.is_resting || self.is_typing || self.way.pen == Pen::Hosted {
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
            card.is_here && self.is_to_fill(card) && is_wanted
        };
        if let Some(card) = self.book.stage.cast.iter().find(is_empty) {
            return Some(Work::Card(card.name.clone()));
        }
        if let Some(place) = self.older() {
            return Some(self.reading(place));
        }
        if let Some(work) = self.unsoftened_and_over() {
            return Some(work);
        }
        let sums = self.unsummed().or_else(|| self.untitled());
        if let Some(work) = sums.or_else(|| self.ungathered()) {
            return Some(work);
        }
        let is_bare =
            |card: &&Card| self.is_to_fill(card) && card.owner == Owner::Shared && is_told;
        let mut bare = self.book.stage.cast.iter().filter(is_bare);
        if let Some(card) = bare.next().filter(|_| !self.way.is_silent) {
            return Some(Work::Card(card.name.clone()));
        }
        self.unnamed_chat()
    }

    fn is_to_fill(&self, card: &Card) -> bool {
        let is_told = || {
            let mut pieces = self.book.pieces.iter();
            pieces.any(|piece| card.is_named(&plain(&piece.text)))
        };
        !card.is_filled && !card.is_unnamed() && (!card.is_kept || is_told())
    }

    fn is_staying_now(&self) -> bool {
        let wishes = self.round.as_ref().map(|round| &round.turn.wishes[..]);
        self.way.is_staying && stay::is_on(&self.book, wishes.unwrap_or_default())
    }

    fn who_speaks(&mut self) -> Vec<String> {
        let found = if self.is_outside() {
            let here = self.book.stage.here();
            let here = here.filter(|card| card.owner != Owner::Writer);
            here.map(|card| card.name.clone()).collect()
        } else {
            let is_closed = self.is_staying_now() || Settled::of(&self.book).is_alone();
            pick::speakers(&self.book, is_closed, &mut self.chance)
        };
        let dead = dead::dead(&self.book);
        let (gone, left): (Vec<String>, Vec<String>) =
            found.into_iter().partition(|name| dead.contains(name));
        if !left.is_empty() || gone.is_empty() {
            return left;
        }
        let here = self.book.stage.here();
        let here = here.filter(|card| card.owner != Owner::Writer && !dead.contains(&card.name));
        let first = here.min_by_key(|card| (card.owner != Owner::Mate, card.last));
        first.map_or(gone, |card| vec![card.name.clone()])
    }

    fn prepare(&mut self) {
        self.look_around();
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
        let is_outside = self.is_outside();
        let is_ordered = answers.is_some();
        let mut speakers = answers.unwrap_or_else(|| self.who_speaks());
        let cue = self.round.as_ref().map(|round| round.turn.cue.clone());
        let cue = cue.unwrap_or_default();
        let (cue_is_new, cue_place) = (cue.is_new, cue.place.clone());
        if !is_ordered && cue.is_new {
            speakers.truncate(1);
        } else if !is_ordered && !cue.to.is_empty() {
            speakers.retain(|name| *name != cue.to);
            speakers.insert(0, cue.to);
            speakers.truncate(2);
        }
        let lent = orders.into_iter().filter_map(|order| match order {
            Order::Lend(name) => Some(name),
            _ => None,
        });
        let mut lent: Vec<String> = lent.collect();
        if self.is_help() {
            let own = self.book.stage.of(Owner::Writer);
            lent.extend(own.map(|card| card.name.clone()));
        }
        let is_staying = self.is_staying_now();
        let is_erotic = self.book.is_adult && self.book.genre.names().contains(&EROTICA);
        let wishes = self.round.as_ref().map(|round| round.turn.wishes.clone());
        let opening = if self.is_help() && (!is_staying || self.book.pieces.is_empty()) {
            let wishes = wishes.unwrap_or_default();
            let is_close = opening::is_close(&wishes) || stay::goes_on(&self.book, &wishes);
            let is_quiet = self.book.is_adult && is_close;
            opening::leave_old_place(&mut self.book);
            let found = self.round.as_ref().and_then(|round| round.place.clone());
            let found = found.unwrap_or_default();
            opening::asked(&mut self.book, &wishes, &found, is_quiet, &mut self.chance)
        } else {
            String::new()
        };
        let nudge = if is_staying || is_erotic && !is_outside {
            sparks::close(&mut self.book, &mut self.chance, is_staying)
        } else if self.is_help() {
            String::new()
        } else {
            let nudge = pick::nudge(&mut self.book, &speakers, &mut self.chance);
            if !nudge.is_empty() {
                self.touch(Change::Quiet);
            }
            nudge
        };
        let tired = self.tired();
        let is_alone = Settled::of(&self.book).is_alone();
        let is_led_on = cue_is_new || !cue_place.is_empty();
        let names = if is_staying {
            Vec::new()
        } else {
            pick::names(&self.book, &mut self.chance)
        };
        let guest = if is_staying || cue_is_new || self.is_help() {
            None
        } else if is_led_on {
            present::put_off(&self.book, &mut self.late);
            None
        } else {
            present::guest(&self.book, &names, &mut self.late, &mut self.chance)
        };
        let gate = match (&guest, self.is_help()) {
            _ if is_staying => Gate::Shut,
            (Some(_), _) => Gate::Open,
            _ if is_led_on => Gate::Open,
            _ if is_alone => Gate::Shut,
            (None, true) => Gate::Open,
            (None, false) => Gate::Known,
        };
        let names = if gate == Gate::Open {
            names
        } else {
            Vec::new()
        };
        let guest = guest.unwrap_or_default();
        if !guest.name.is_empty() && !speakers.contains(&guest.name) {
            speakers.push(guest.name.clone());
        }
        if let Some(round) = &mut self.round {
            round.turn.speakers = speakers;
            round.turn.lent = lent;
            round.turn.nudge = nudge;
            round.turn.opening = opening;
            round.turn.tired = tired;
            round.turn.names = names;
            round.turn.is_staying = is_staying;
            (round.turn.gate, round.turn.guest) = (gate, guest.line);
            round.turn.openness = self.way.openness;
            round.is_ready = true;
        }
    }

    pub(super) fn form(&self, job: Job, asked: Asked, length: u32, heat: f32) -> Question {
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
            can_leave: false,
        }
    }

    pub(super) fn question(&mut self, work: &Work) -> Option<Question> {
        let book = &self.book;
        Some(match work {
            Work::Start => {
                let start = self.start.as_ref()?;
                self.form(Job::Start, start.asked(), 400, HEAT)
            }
            Work::Place => {
                let wishes = &self.round.as_ref()?.turn.wishes;
                self.form(Job::Place, opening::searched(book, wishes), 80, 0.0)
            }
            Work::Scene => self.form(Job::Scene, scene::asked(book, self.faced()), 100, 0.0),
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
                let first = pieces.first()?.id;
                let before = book.moment_before(first).map(|moment| book.at(moment));
                let before = before.as_deref().unwrap_or(book);
                let asked = prompts::read(book, before, &prose(pieces), by, &open);
                self.form(Job::Read, asked, 700, COOL)
            }
            Work::Gather(pieces, part) => {
                let asked = gather::asked(book, &prose(pieces), *part);
                self.form(Job::Gather, asked, 1400, COOL)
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
            Work::Soften(pieces) => self.softening(pieces),
            Work::Tell => self.telling()?,
            Work::Mend(text) => self.mending(text)?,
            Work::Talk => self.talking()?,
            Work::Keep => self.form(Job::Keep, self.keeping()?, 700, COOL),
            Work::NameChat(chat) => self.form(Job::Title, self.naming(*chat)?, 60, COOL),
            Work::Again(_) => self.asked_again()?,
            Work::Errand => {
                let own = self.errand.clone()?;
                let asked = (own.system, own.words, own.form);
                self.form(Job::Check, asked, own.length, own.heat)
            }
        })
    }

    pub(super) fn style(&self) -> Style {
        let mut style = Style::of(&self.book);
        style.length = self.way.lengths.of(self.book.way.turns);
        let turn = self.round.as_ref().map(|round| &round.turn);
        style.is_staying = turn.is_some_and(|turn| turn.is_staying);
        style.openness = self.way.openness;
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

    pub(super) fn is_help(&self) -> bool {
        self.book.way.mode == Mode::Help
    }

    pub(super) fn telling(&mut self) -> Option<Question> {
        if self.is_outside() {
            let question = self.telling_for(true)?;
            if outside::is_fit(&question, &self.book) {
                return Some(Question {
                    can_leave: true,
                    ..question
                });
            }
            self.keep_home(Some(outside::Home::Scene));
            self.prepare();
        }
        self.telling_for(false)
    }

    pub(super) fn telling_for(&mut self, is_outside: bool) -> Option<Question> {
        let round = self.round.as_ref()?;
        let mut then = self.book.at(self.book.moment());
        let mut style = self.style();
        if is_outside {
            then = Cow::Owned(outside::copy(&then, known::window(&then)));
            (style.is_held, style.page) = (self.book.is_adult, self.book.page_now());
        }
        let bare = style
            .is_staying
            .then(|| stay::without_plot(&then, &round.turn.wishes));
        let book = bare.as_ref().unwrap_or(&then);
        let mut used = if is_outside {
            recall::choose(book, &[], LARGE)
        } else {
            self.memory()
        };
        used.retain(|chosen| {
            let is_away = chosen.part == recall::Part::People;
            !style.is_staying || !chosen.part.is_plot() && !is_away
        });
        if round.turn.gate == Gate::Shut {
            used.retain(|chosen| !present::names_away(&then, &chosen.text));
        }
        let (first, part) = (
            longer::first(style, book.way.mode),
            longer::part(style, round.told.count()),
        );
        let more = round.told.is_begun().then(|| {
            let is_last = longer::is_last(style, round.told.count());
            prompts::more(book, &round.turn, &part.wish(), is_last, &round.faults)
        });
        let faults: &[_] = if more.is_some() { &[] } else { &round.faults };
        let memory = recall::told(&used);
        let wish = first.wish();
        let most = if more.is_some() { 0 } else { first.most() };
        let mut turn = Turn {
            ahead: self.ahead(),
            ..round.turn.clone()
        };
        if is_outside {
            turn.tired.retain(|words| !outside::is_hot(words, true));
        }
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
                prompts::tell(book, style, &turn)
            },
            turns,
            words,
            form: None,
            length: u32::try_from(part.most().max(most) * TOKENS + 40).unwrap_or(600),
            heat: if is_again { HOTTER } else { HEAT },
            can_leave: false,
        };
        self.used = used;
        Some(question)
    }
}
