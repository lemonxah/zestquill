use super::field::Field;
use super::hosted::{Writers, last_question};
use super::line::Line;
use super::notes::Entry;
use super::pace::Pace;
use super::slate::Slate;
use crate::app::project::Project;
use crate::proof::{Checks, End};
use iced::widget::Id;
use iced::widget::text_editor::Content;
use quill_book::book::{By, PIECE};
use quill_book::chance::Chance;
use quill_book::{Book, Desk, Mode, Owner};
use quill_local::News;
use quill_mate::{Change, Home, Job, Lengths, Play, Trouble, Way};
use std::cell::Cell;
use std::collections::HashMap;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

const CHANGED: &str =
    "The text before the answer was changed meanwhile, so the answer was put aside.";
pub(super) const TOO_LONG: &str =
    "This is longer than one turn can be. Longer text goes straight on the page.";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Story,
    Talk,
}

impl Tab {
    pub const ALL: [Self; 2] = [Self::Story, Self::Talk];

    pub fn id(self, part: &'static str) -> Id {
        match self {
            Self::Story => Id::new(part),
            Self::Talk => Id::from(format!("{part} of the side chat")),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AsOf {
    #[default]
    Here,
    Chapter(u32),
    Whole,
}

type Base = (u32, Option<(u32, usize)>);

struct Asked {
    number: u32,
    job: Job,
    desk: Option<Desk>,
    who: Option<&'static str>,
}

type Known = (u64, u8, bool, Option<Home>);

pub struct Answer {
    pub(super) source: String,
    pub(super) content: Content,
}

pub struct Seat {
    pub(super) play: Play,
    pub tab: Tab,
    pub story: Slate,
    pub talk: Slate,
    pub chat: Option<u32>,
    pub as_of: AsOf,
    pub start: [Field; 4],
    pub shown: String,
    pub pace: Cell<Pace>,
    pub fresh: Option<u32>,
    pub entries: Vec<Entry>,
    pub checks: Checks,
    pub(super) answers: HashMap<u32, Answer>,
    pub(super) places: HashMap<u32, String>,
    pub(super) sent: Option<(u32, String)>,
    pub(super) base: Option<Base>,
    pub(super) ages: Vec<String>,
    text: String,
    asked: Option<Asked>,
    waits: Option<String>,
    homes: [Cell<Option<Known>>; 2],
    is_awake: bool,
}

fn told(trouble: &Trouble) -> String {
    match trouble {
        Trouble::Silent => "The answer did not come.".into(),
        Trouble::Declined => {
            "The model declined. Another one can be chosen under \u{201c}Who writes\u{201d}.".into()
        }
        Trouble::Words => "The answer moved your character or did not fit, twice.".into(),
        Trouble::Young => {
            "This stays out of the story: nobody under 18 is part of anything sexual.".into()
        }
        Trouble::Ages(names) => {
            let names = names.join(", ");
            format!("An age is missing before this goes on: {names}")
        }
        Trouble::Alone => {
            "This scene is not sent. A model on this computer is needed for it.".into()
        }
        Trouble::Full => "This book has as many turns as it can hold.".into(),
    }
}

pub(super) fn is_too_long(text: &str) -> bool {
    text.trim().chars().count() > PIECE
}

impl Seat {
    pub fn new(book: &Book) -> Self {
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        let seed = now.map_or(1, |now| now.subsec_nanos() ^ now.as_secs() as u32);
        let way = Way::default();
        let chat = Self::last_chat(book);
        let desk = Desk::Chat(chat.unwrap_or(0));
        Self {
            play: Play::new(book.clone(), way, Chance::from(seed)),
            tab: Tab::Story,
            story: Slate::new(&book.draft),
            talk: Slate::new(book.draft(desk)),
            chat,
            as_of: AsOf::Here,
            start: Default::default(),
            shown: String::new(),
            pace: Cell::default(),
            fresh: None,
            entries: Vec::new(),
            checks: Checks::default(),
            answers: HashMap::new(),
            places: HashMap::new(),
            sent: None,
            base: None,
            ages: Vec::new(),
            text: String::new(),
            asked: None,
            waits: None,
            homes: Default::default(),
            is_awake: false,
        }
    }

    pub fn tab(&self, book: &Book) -> Tab {
        if book.way.mode == Mode::Alone {
            Tab::Talk
        } else {
            self.tab
        }
    }

    pub fn slate(&self, tab: Tab) -> &Slate {
        match tab {
            Tab::Story => &self.story,
            Tab::Talk => &self.talk,
        }
    }

    pub fn slate_mut(&mut self, tab: Tab) -> &mut Slate {
        match tab {
            Tab::Story => &mut self.story,
            Tab::Talk => &mut self.talk,
        }
    }

    pub fn desk(&self, tab: Tab) -> Desk {
        match tab {
            Tab::Story => Desk::Story,
            Tab::Talk => self.talk_desk(),
        }
    }

    pub fn talk_desk(&self) -> Desk {
        Desk::Chat(self.chat.unwrap_or(0))
    }

    pub fn is_idle(&self) -> bool {
        self.asked.is_none() && !self.is_busy()
    }

    pub fn is_busy(&self) -> bool {
        self.play.is_busy() || self.play.is_starting()
    }

    pub fn is_busy_at(&self, desk: Desk) -> bool {
        self.play.is_busy_at(desk)
    }

    pub fn is_talking(&self) -> bool {
        self.play.is_talking()
    }

    pub fn is_start(&self, book: &Book) -> bool {
        let has = |owner: Owner| book.stage.of(owner).next().is_some();
        let is_begun = has(Owner::Writer) && has(Owner::Mate) || book.last_by(By::Mate).is_some();
        book.way.mode == Mode::Play && !is_begun && !self.is_busy_at(Desk::Story)
    }

    pub fn again(&self, desk: Desk) -> Option<(u32, usize, usize)> {
        let (own, id, count, all) = self.play.again_now()?;
        (own == desk).then_some((id, count, all))
    }

    pub fn is_answering(&self, desk: Desk) -> bool {
        self.is_busy_at(desk) && self.again(desk).is_none()
    }

    pub fn shown_at(&self, desk: Desk) -> &str {
        let is_ours = self
            .asked
            .as_ref()
            .is_some_and(|own| own.desk == Some(desk));
        if is_ours { &self.shown } else { "" }
    }

    pub fn home_of(&self, project: &Project, tab: Tab) -> Option<Home> {
        let is_empty = self.slate(tab).draft.is_empty();
        let key = (project.number(), self.play.rests(), is_empty);
        let cell = &self.homes[tab as usize];
        if let Some((number, rests, was_empty, home)) = cell.get()
            && (number, rests, was_empty) == key
        {
            return home;
        }
        let words = self.slate(tab).draft.text();
        let home = match tab {
            Tab::Talk if is_empty => {
                let words = last_question(project, self);
                self.play.talk_home(&project.book, &words)
            }
            Tab::Talk => self.play.talk_home(&project.book, &words),
            Tab::Story if project.book.is_inside() => {
                let mut book = project.book.clone();
                book.hold();
                self.play.home_of(&book, &words)
            }
            Tab::Story => self.play.home_of(&project.book, &words),
        };
        cell.set(Some((key.0, key.1, key.2, home)));
        home
    }

    pub fn stand(&self, desk: Desk) -> Option<String> {
        if !self.is_busy_at(desk) {
            return None;
        }
        let asked = self.asked.as_ref()?;
        if asked.desk.is_some_and(|own| own != desk) {
            let text = match (desk, asked.desk) {
                (_, Some(Desk::Story)) => "Waits until the answer for the story is written",
                (Desk::Story, _) => "Waits until the side chat is answered",
                _ => "Waits until the other chat is answered",
            };
            return Some(text.into());
        }
        if let Some(game) = &self.waits {
            return Some(format!("Waits until \u{201c}{game}\u{201d} has ended"));
        }
        let does = match asked.job {
            Job::Start | Job::Place => "Thinks about the beginning",
            Job::Card => "Thinks about a character",
            Job::Scene => "Looks who is there",
            Job::Read => "Reads what happened",
            Job::Judge => "Checks the text",
            Job::Mend => "Replaces worn-out phrases",
            Job::Gather => "Takes notes",
            Job::Talk => "Writes the answer",
            Job::Keep => "Reads the text",
            Job::Soften => "Sums up a scene that is not sent",
            _ => "Writes",
        };
        let does = match asked.who {
            Some(who) => format!("{does}: {who}"),
            None => does.into(),
        };
        Some(match self.again(desk) {
            Some((_, count, all)) if all > 1 => format!("{does} ({count} of {all})"),
            _ => does,
        })
    }

    pub(super) fn now_asked(&self) -> (Option<Job>, Option<&str>) {
        let job = self.asked.as_ref().map(|asked| asked.job);
        (job, self.waits.as_deref())
    }

    pub(super) fn lend<T>(
        &mut self,
        project: &mut Project,
        work: impl FnOnce(&mut Play) -> T,
    ) -> T {
        self.lend_book(project, false, work)
    }

    pub(super) fn lend_here<T>(
        &mut self,
        project: &mut Project,
        work: impl FnOnce(&mut Play) -> T,
    ) -> T {
        self.lend_book(project, true, work)
    }

    pub(super) fn lend_now<T>(
        &mut self,
        project: &mut Project,
        work: impl FnOnce(&mut Play) -> T,
    ) -> T {
        let is_here = self.play.is_here();
        self.lend_book(project, is_here, work)
    }

    pub(super) fn lend_book<T>(
        &mut self,
        project: &mut Project,
        is_here: bool,
        work: impl FnOnce(&mut Play) -> T,
    ) -> T {
        self.play.book = project.book.clone();
        if is_here {
            self.play.book.hold();
        }
        let told = work(&mut self.play);
        let change = self.play.take_change();
        let put = |own: &mut Book| {
            let mut book = self.play.book.clone();
            book.release();
            *own = book;
        };
        match change {
            Change::None => {}
            Change::Quiet => project.quietly(put),
            Change::Things => project.change_things(put),
            Change::Step => project.change(put),
        }
        told
    }

    pub(super) fn base_of(book: &Book) -> Base {
        (book.now, book.last_here())
    }

    pub(super) fn is_unchanged(&self, project: &Project) -> bool {
        self.base == Some(Self::base_of(&project.book))
    }

    pub(super) fn is_telling(&self, job: Job, desk: Desk) -> bool {
        let asked = self.asked.as_ref();
        let is_same = |own: Job| own == job || (own, job) == (Job::Mend, Job::Tell);
        asked.is_some_and(|own| is_same(own.job) && own.desk == Some(desk))
    }

    pub(super) fn wake(&mut self) {
        self.is_awake = true;
    }

    pub(super) fn clear(&mut self) {
        self.shown.clear();
        self.text.clear();
        self.waits = None;
    }

    fn is_silent(&self) -> bool {
        self.text.is_empty() && self.shown.is_empty()
    }

    pub(super) fn still(&mut self) {
        self.fresh = None;
        self.pace.take();
    }

    pub(super) fn flows_out(&mut self, fresh: Option<u32>) {
        if fresh.is_some() {
            self.fresh = fresh;
            self.pace.get_mut().end(Instant::now());
        }
    }

    pub fn is_flowing(&self) -> bool {
        self.pace.get().is_running()
    }

    pub fn arrived(&mut self) {
        if self.pace.get().is_over() {
            self.still();
        }
    }

    pub(super) fn worry(&mut self, desk: Desk, text: impl Into<String>) {
        match desk {
            Desk::Story => self.story.trouble = Some(text.into()),
            own if own == self.talk_desk() => self.talk.trouble = Some(text.into()),
            Desk::Chat(_) => {}
        }
    }

    pub(super) fn note(&mut self, desk: Desk) {
        if let Some(trouble) = self.play.trouble.take() {
            self.ages = match &trouble {
                Trouble::Ages(names) => names.clone(),
                _ => Vec::new(),
            };
            self.worry(desk, told(&trouble));
        }
    }

    pub fn set_lengths(&mut self, lengths: Lengths) {
        self.play.way.lengths = lengths;
    }

    pub fn next(&mut self, project: &mut Project, line: &mut Line, writers: &Writers) {
        if writers.is_empty() {
            self.play.stop();
            self.checks.stop_all(&End::Bare);
            self.quit(line);
            return;
        }
        if writers.mind.is_none() {
            self.checks.stop_all(&End::Bare);
        }
        if !self.play.has_errand()
            && let Some(errand) = self.checks.next()
        {
            self.play.send(errand);
        }
        let is_wanted = self.is_busy() || self.is_awake || self.play.has_errand();
        let desk = self.play.desk_next();
        let question = if is_wanted {
            self.lend_now(project, Play::ask)
        } else {
            None
        };
        if question.is_some() || self.play.number().is_none() {
            self.quit(line);
        }
        self.note(desk);
        let Some(question) = question else {
            return;
        };
        self.clear();
        let is_story = matches!(question.job, Job::Tell | Job::Mend);
        let Some(who) = writers.of(question.job, question.can_leave) else {
            self.play.fail(question.number, false);
            return;
        };
        self.asked = Some(Asked {
            number: question.number,
            job: question.job,
            desk: self.play.desk_now(),
            who: writers.program.is_some().then(|| who.name()),
        });
        if is_story {
            self.shown = self.play.shown("");
        }
        if let Err(error) = line.ask(&who, &question, &project.book) {
            self.fail(project, question.number, false, Some(error));
        }
    }

    pub fn quit(&mut self, line: &Line) {
        if let Some(asked) = self.asked.take() {
            line.stop(asked.number);
            self.clear();
        }
    }

    fn fail(&mut self, project: &mut Project, number: u32, is_declined: bool, why: Option<String>) {
        let asked = self.asked.take();
        let is_check = asked.as_ref().is_some_and(|own| own.job == Job::Check);
        let desk = asked.and_then(|asked| asked.desk);
        self.clear();
        self.lend_now(project, |play| play.fail(number, is_declined));
        self.take_entries();
        if is_check {
            return self.hear_check(why);
        }
        let Some(desk) = desk else {
            self.play.trouble = None;
            return;
        };
        self.note(desk);
        if let Some(why) = why {
            self.worry(desk, why);
        }
    }

    pub fn hear(&mut self, project: &mut Project, number: u32, news: News) -> bool {
        let Some(asked) = self.asked.as_ref().filter(|own| own.number == number) else {
            return false;
        };
        match news {
            News::Piece(words) => {
                self.waits = None;
                if matches!(asked.job, Job::Tell | Job::Talk) {
                    self.listen(project, &words);
                }
                return false;
            }
            News::Waits(game) => {
                self.clear();
                self.waits = Some(game);
                return false;
            }
            News::End(whole) => {
                let whole = self.evened(project, whole);
                self.ended(project, number, &whole);
            }
            News::Declined => self.fail(project, number, true, None),
            News::Failed(why) => self.fail(project, number, false, Some(why)),
        }
        true
    }

    fn evened(&self, project: &Project, text: String) -> String {
        let asked = self.asked.as_ref();
        let is_story = |own: &&Asked| own.job == Job::Tell && own.desk == Some(Desk::Story);
        if asked.filter(is_story).is_some() {
            project.even_quotes(&text)
        } else {
            text
        }
    }

    fn listen(&mut self, project: &Project, words: &str) {
        if self.is_silent() {
            self.still();
        }
        self.text.push_str(words);
        let text = self.evened(project, self.text.clone());
        let shown = self.play.shown(&text);
        let is_held = shown.len() <= self.shown.len();
        self.shown = shown;
        let pace = self.pace.get_mut();
        pace.hear(Instant::now(), words.chars().count(), is_held);
    }

    fn ended(&mut self, project: &mut Project, number: u32, whole: &str) {
        let asked = self.asked.take();
        let is_told = asked.as_ref();
        let is_told =
            is_told.is_some_and(|own| matches!(own.job, Job::Tell | Job::Mend | Job::Talk));
        if is_told && self.is_silent() {
            self.still();
        }
        let desk = asked.and_then(|asked| asked.desk);
        let is_story = desk == Some(Desk::Story);
        if is_story && self.is_answering(Desk::Story) && !self.is_unchanged(project) {
            self.play.stop_at(Desk::Story);
            self.clear();
            self.worry(Desk::Story, CHANGED);
            return;
        }
        if is_story {
            self.hear_story(project, number, whole);
        } else {
            self.lend_now(project, |play| play.answer(number, whole));
            let fresh = self.play.take_fresh();
            self.flows_out(fresh);
            self.take_entries();
            self.hear_check(None);
        }
        self.clear();
        if let Some(desk) = desk {
            self.note(desk);
        }
    }
}
