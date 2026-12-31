use super::field::Field;
use super::line::Line;
use crate::app::project::Project;
use quill_book::book::{By, PIECE};
use quill_book::chance::Chance;
use quill_book::pages::Place;
use quill_book::{Book, Desk, Mode, Owner};
use quill_local::{Mind, News};
use quill_mate::{Change, Job, Play, Trouble, Way};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const TURNS: usize = 40;
const DOUBLE_CLICK: Duration = Duration::from_millis(500);
const CHANGED: &str = "The end of the chapter was changed meanwhile, so the answer was put aside.";
const TOO_LONG: &str =
    "This is longer than one turn can be. Longer text goes straight on the page.";

struct Asked {
    number: u32,
    job: Job,
}

pub struct Seat {
    play: Play,
    pub draft: Field,
    pub start: [Field; 4],
    pub edited: Option<(u32, Field)>,
    pub shown: String,
    pub trouble: Option<String>,
    pub many: usize,
    pub is_at_end: bool,
    offset: f32,
    text: String,
    asked: Option<Asked>,
    waits: Option<String>,
    sent: Option<(u32, String)>,
    base: Option<(u32, Option<u32>)>,
    is_awake: bool,
    since: Option<Instant>,
}

fn told(trouble: &Trouble) -> String {
    match trouble {
        Trouble::Silent => "The answer did not come.".into(),
        Trouble::Declined => {
            "The model declined to write this. Another one can be chosen under \u{201c}Who \
             writes\u{201d}."
                .into()
        }
        Trouble::Words => "The answer moved your character or did not fit, twice.".into(),
        Trouble::Young => {
            "This stays out of the story: nobody under 18 is part of anything sexual.".into()
        }
        Trouble::Ages(names) => {
            let names = names.join(", ");
            format!("The age has to be clear before this goes on. It is missing on: {names}")
        }
        Trouble::Full => "This book has as many turns as it can hold.".into(),
    }
}

fn is_too_long(text: &str) -> bool {
    text.trim().chars().count() > PIECE
}

fn place_of(project: &Project, id: Option<u32>) -> Option<Place> {
    let book = &project.book;
    let sheet = project.page.pages.order(book.now)?;
    let own = &project.page.pages.sheets[sheet];
    let at = match id {
        None => own.end(),
        Some(id) => {
            let seams = book.seams(book.now);
            let seam = seams.into_iter().find(|(_, known, _)| *known == id)?;
            own.body() + seam.0.start
        }
    };
    Some(Place { sheet, at })
}

impl Seat {
    pub fn new(book: &Book) -> Self {
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        let seed = now.map_or(1, |now| now.subsec_nanos() ^ now.as_secs() as u32);
        let way = Way::default();
        Self {
            play: Play::new(book.clone(), way, Chance::from(seed)),
            draft: Field::new(&book.draft),
            start: Default::default(),
            edited: None,
            shown: String::new(),
            trouble: None,
            many: TURNS,
            is_at_end: true,
            offset: 0.0,
            text: String::new(),
            asked: None,
            waits: None,
            sent: None,
            base: None,
            is_awake: false,
            since: None,
        }
    }

    pub fn is_busy(&self) -> bool {
        self.play.is_busy() || self.play.is_starting()
    }

    pub fn is_start(&self, book: &Book) -> bool {
        let has = |owner: Owner| book.stage.of(owner).next().is_some();
        let is_begun = has(Owner::Writer) && has(Owner::Mate) || book.last_by(By::Mate).is_some();
        book.way.mode == Mode::Play && !is_begun && !self.is_busy()
    }

    pub fn again(&self) -> Option<(u32, usize, usize)> {
        let (desk, id, count, all) = self.play.again_now()?;
        (desk == Desk::Story).then_some((id, count, all))
    }

    pub fn is_answering(&self) -> bool {
        self.is_busy() && self.play.again_now().is_none()
    }

    pub fn stand(&self) -> Option<String> {
        if !self.is_busy() {
            return None;
        }
        if let Some(game) = &self.waits {
            return Some(format!("Waits until \u{201c}{game}\u{201d} has ended"));
        }
        let job = self.asked.as_ref().map(|asked| asked.job)?;
        let does = match job {
            Job::Start => "Thinks about the beginning",
            Job::Card => "Thinks about a character",
            Job::Read => "Reads what happened",
            Job::Plan => "Thinks about what happens",
            Job::Judge => "Checks the text",
            _ => "Writes",
        };
        Some(match self.again() {
            Some((_, count, all)) if all > 1 => format!("{does} ({count} of {all})"),
            _ => does.into(),
        })
    }

    fn lend<T>(&mut self, project: &mut Project, work: impl FnOnce(&mut Play) -> T) -> T {
        self.play.book = project.book.clone();
        let told = work(&mut self.play);
        match self.play.take_change() {
            Change::None => {}
            Change::Quiet => {
                let book = self.play.book.clone();
                project.quietly(|own| *own = book);
            }
            Change::Step => {
                let book = self.play.book.clone();
                project.change(|own| *own = book);
            }
        }
        told
    }

    fn base(book: &Book) -> (u32, Option<u32>) {
        let last = book.pieces[book.range(book.now)].last();
        (book.now, last.map(|piece| piece.id))
    }

    fn begun(&mut self, project: &Project) {
        self.base = Some(Self::base(&project.book));
        (self.is_awake, self.since) = (true, Some(Instant::now()));
        (self.trouble, self.is_at_end) = (None, true);
        self.clear();
    }

    fn clear(&mut self) {
        self.shown.clear();
        self.text.clear();
        self.waits = None;
    }

    fn note(&mut self) {
        if let Some(trouble) = self.play.trouble.take() {
            self.trouble = Some(told(&trouble));
        }
    }

    pub fn set_draft(&mut self, project: &mut Project, text: &str) {
        self.draft = Field::new(text);
        project.set(|book| text.clone_into(&mut book.draft));
    }

    fn write(&mut self, project: &mut Project, words: &str) -> bool {
        let last = Self::base(&project.book).1;
        let is_taken = self.lend(project, |play| play.write(words));
        if !is_taken {
            self.note();
            return false;
        }
        let new = Self::base(&project.book).1;
        self.sent = new.filter(|_| new != last).map(|id| (id, words.to_owned()));
        true
    }

    pub fn begin(&mut self, project: &mut Project) -> bool {
        if self.start[0].is_empty() {
            self.trouble = Some("Write in \u{201c}You play\u{201d} who you are.".into());
            return false;
        }
        let words = self.draft.text();
        if is_too_long(&words) {
            self.trouble = Some(TOO_LONG.into());
            return false;
        }
        let answers = self.start.each_ref().map(Field::text);
        self.play.book = project.book.clone();
        self.play.begin(answers.each_ref().map(String::as_str));
        self.play.take_change();
        let book = self.play.book.clone();
        project.change_things(|own| *own = book);
        let is_written = !words.trim().is_empty();
        if is_written && !self.write(project, &words) {
            self.play.stop();
            project.undo();
            return false;
        }
        if is_written {
            self.set_draft(project, "");
        } else {
            self.lend(project, |play| play.go_on(""));
        }
        self.begun(project);
        self.note();
        true
    }

    pub fn send(&mut self, project: &mut Project) -> bool {
        if self.is_busy() {
            return false;
        }
        if self.is_start(&project.book) {
            return self.begin(project);
        }
        let words = self.draft.text();
        if is_too_long(&words) {
            self.trouble = Some(TOO_LONG.into());
            return false;
        }
        if project.book.way.mode == Mode::Help || words.trim().is_empty() {
            self.lend(project, |play| play.go_on(&words));
        } else if !self.write(project, &words) {
            return false;
        }
        if !words.is_empty() {
            self.set_draft(project, "");
        }
        self.begun(project);
        self.note();
        true
    }

    pub fn scrolled(&mut self, offset: f32, is_near: bool) {
        self.is_at_end = is_near || self.is_at_end && offset >= self.offset;
        self.offset = offset;
    }

    pub fn is_double(&self) -> bool {
        let since = self.since.map(|since| since.elapsed());
        since.is_some_and(|since| since < DOUBLE_CLICK)
    }

    pub fn stop(&mut self, project: &mut Project) {
        let shown = std::mem::take(&mut self.shown);
        let is_telling = self.asked.as_ref().is_some_and(|own| own.job == Job::Tell);
        if is_telling && self.is_answering() && self.is_unchanged(project) {
            self.lend(project, |play| play.end_here(&shown));
            self.play.take_fresh();
        } else {
            self.play.stop();
        }
        self.clear();
    }

    fn is_unchanged(&self, project: &Project) -> bool {
        self.base == Some(Self::base(&project.book))
    }

    pub fn next(&mut self, project: &mut Project, line: &mut Line, mind: Option<Mind>) {
        let Some(mind) = mind else {
            self.play.stop();
            self.quit(line);
            return;
        };
        let is_wanted = self.is_busy() || self.is_awake;
        let question = if is_wanted {
            self.lend(project, Play::ask)
        } else {
            None
        };
        if question.is_some() || self.play.number().is_none() {
            self.quit(line);
        }
        self.note();
        let Some(question) = question else {
            return;
        };
        self.asked = Some(Asked {
            number: question.number,
            job: question.job,
        });
        if let Err(error) = line.ask(mind, &question, &project.book) {
            self.fail(project, question.number, false, Some(error));
        }
    }

    pub fn quit(&mut self, line: &Line) {
        if let Some(asked) = self.asked.take() {
            line.stop(asked.number);
        }
    }

    fn fail(&mut self, project: &mut Project, number: u32, is_declined: bool, why: Option<String>) {
        let is_ours = self.is_busy();
        self.asked = None;
        self.clear();
        self.lend(project, |play| play.fail(number, is_declined));
        self.note();
        if let Some(why) = why.filter(|_| is_ours) {
            self.trouble = Some(why);
        }
    }

    pub fn hear(&mut self, project: &mut Project, number: u32, news: News) -> bool {
        let Some(asked) = self.asked.as_ref().filter(|own| own.number == number) else {
            return false;
        };
        match news {
            News::Piece(words) => {
                self.waits = None;
                if asked.job == Job::Tell {
                    self.text.push_str(&words);
                    self.shown = self.play.shown(&self.text);
                }
                return false;
            }
            News::Waits(game) => {
                self.clear();
                self.waits = Some(game);
                return false;
            }
            News::End(whole) => self.ended(project, number, &whole),
            News::Declined => self.fail(project, number, true, None),
            News::Failed(why) => self.fail(project, number, false, Some(why)),
        }
        true
    }

    fn ended(&mut self, project: &mut Project, number: u32, whole: &str) {
        self.asked = None;
        if self.is_answering() && !self.is_unchanged(project) {
            self.play.stop();
            self.clear();
            self.trouble = Some(CHANGED.into());
            return;
        }
        let end = place_of(project, None);
        let is_seen = end.is_some_and(|end| project.page.is_in_sight(end));
        self.lend(project, |play| play.answer(number, whole));
        self.clear();
        if let Some(text) = self.play.take_returned() {
            self.set_draft(project, &text);
            self.sent = None;
        }
        let fresh = self.play.take_fresh();
        if is_seen && fresh.is_some() {
            for place in [place_of(project, None), place_of(project, fresh)] {
                place.into_iter().for_each(|place| project.page.show(place));
            }
        }
        self.note();
    }

    pub fn undone(&mut self, project: &mut Project) {
        if self.is_busy() {
            self.play.stop();
            self.clear();
        }
        let Some((id, _)) = &self.sent else {
            return;
        };
        if project.book.place_of(*id).is_none()
            && let Some((_, text)) = self.sent.take()
            && self.draft.is_empty()
        {
            self.set_draft(project, &text);
        }
    }

    pub fn go_to(&mut self, project: &mut Project, chapter: u32) {
        self.play.stop();
        self.clear();
        project.quietly(|book| {
            book.go_to(chapter);
        });
        if let Some(end) = place_of(project, None) {
            project.page.show(end);
        }
        (self.many, self.is_at_end) = (TURNS, true);
    }

    pub fn edit(&mut self, project: &Project, id: u32) {
        let place = project.book.place_of(id);
        self.edited = place.map(|place| (id, Field::new(&project.book.pieces[place].text)));
    }

    pub fn keep_edit(&mut self, project: &mut Project) -> bool {
        let Some((id, text)) = self.edited.as_ref().map(|(id, own)| (*id, own.text())) else {
            return false;
        };
        let Some(place) = project.book.place_of(id) else {
            self.edited = None;
            return false;
        };
        if is_too_long(&text) {
            self.trouble = Some(TOO_LONG.into());
            return false;
        }
        if text.trim().is_empty() {
            self.edited = None;
            return self.take_out(project, id);
        }
        if self.lend(project, |play| play.edit(place, &text)) {
            (self.edited, self.trouble) = (None, None);
        } else {
            self.note();
        }
        false
    }

    pub fn take_out(&mut self, project: &mut Project, id: u32) -> bool {
        self.clear();
        self.lend(project, |play| play.take_out(id))
    }

    pub fn run_again(&mut self, project: &mut Project, ids: &[u32], wish: &str) {
        if !self.is_busy() && self.lend(project, |play| play.run_again(Desk::Story, ids, wish)) {
            let is_at_end = self.is_at_end;
            self.begun(project);
            self.is_at_end = is_at_end;
        }
    }

    pub fn answers_from(&mut self, project: &Project, id: u32) -> Vec<u32> {
        self.play.book = project.book.clone();
        let mut answers = vec![id];
        answers.extend(self.play.answers_after(Desk::Story, id));
        answers
    }

    pub fn choose(&mut self, project: &mut Project, id: u32, take: usize) {
        if !self.is_busy() {
            self.lend(project, |play| play.choose(Desk::Story, id, take));
        }
    }
}
