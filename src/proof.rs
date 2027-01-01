mod check;
mod checks;
mod claims;
mod facts;
mod look;
mod panel;
mod work;

use crate::app::command::Command;
use crate::app::fields::{Chosen, Key};
use crate::app::popup::{Item, item};
use crate::app::project::Project;
use crate::app::windows::raise;
use crate::app::{App, Message, focus};
use crate::pads::Paper;
use crate::settings::LEAST_HEIGHT;
use crate::spelling::Act as Spell;
use check::Spot;
pub use check::{Check, End};
pub use checks::Checks;
pub use facts::{Fact, WIKIPEDIA, entry as facts_entry};
use iced::Task;
pub use look::Found;
use panel::act as text_act;
use quill_book::cast::Field;
use quill_book::find::What;
use quill_book::pages::Place;
use quill_book::{Book, Right};
use quill_mate::Basis;
use quill_spell::{Kind, Speller};
use std::ops::Range;
use std::rc::Rc;
pub use work::Work;

pub const LEAST: f32 = 150.0;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Act {
    Here,
    Chapter(u32),
    Again,
    Stop,
    Close,
    Show(usize),
    Page(usize),
    Change(usize),
    Fine(usize),
    NotFine(Right),
    Facts(Fact),
}

pub const BOOK: &str = "Check against the book";
const NEXT: &str = "Next word that is not known";
const NOTHING: &str = "There is no text here to check.";
const GONE: &str = "This text is not there any more.";

fn page_name(book: &Book, page: &Basis) -> String {
    match page {
        Basis::Card(name, _) => name.clone(),
        Basis::Chapter(id) => book.heading(*id),
        Basis::Note(id) => {
            let note = book.notes.iter().find(|note| note.id == *id);
            let name = note.map(|note| (note.name.trim(), note.kind.name()));
            let name = name.map(|(name, kind)| if name.is_empty() { kind } else { name });
            name.unwrap_or_default().to_owned()
        }
    }
}

fn has_page(book: &Book, page: &Basis) -> bool {
    match page {
        Basis::Card(name, _) => book.stage.card(name).is_some(),
        Basis::Chapter(id) => book.chapter(*id).is_some(),
        Basis::Note(id) => book.notes.iter().any(|note| note.id == *id),
    }
}

impl Project {
    pub(crate) fn part_here(&self, paper: Paper) -> Option<Range<usize>> {
        match paper {
            Paper::Page => {
                let (chapter, range) = self.passage_here()?;
                self.book.whole_paragraphs(chapter, &range)
            }
            Paper::Pad(id) => {
                let own = self.open(id)?;
                let long = own.text().trim_end().len();
                if own.page.has_selection() {
                    own.part_here()
                } else {
                    (long > 0).then_some(0..long)
                }
            }
        }
    }

    fn place_on(&self, paper: Paper, chapter: u32, at: usize) -> Option<Place> {
        let pages = &self.page_of(paper).pages;
        let sheet = match paper {
            Paper::Page => chapter,
            Paper::Pad(_) => pages.sheets.first()?.id,
        };
        pages.place_in(sheet, at)
    }
}

impl App {
    pub(crate) fn check_items(&self) -> Vec<Item> {
        let next = item("spell-check", NEXT, Command::Spell(Spell::Next(false)));
        vec![
            next.only_if(self.has_spelling()),
            item("circle-check", BOOK, Command::Check(Act::Here)),
            facts::entry(),
        ]
    }

    fn own_speller(&self, book: &Book) -> Option<Rc<Speller>> {
        let known = self.words.speller();
        known.or_else(|| {
            let kind = Kind::of(&book.language)?;
            Some(Rc::new(self.words.new_speller(kind, book)))
        })
    }

    pub(crate) fn check_of(&self, paper: Paper) -> Option<&Check> {
        let seat = self.partner.seat.as_ref()?;
        seat.checks.of(paper)
    }

    pub(crate) fn keep_checks(&mut self) {
        let (Some(project), Some(seat)) = (&self.project, &mut self.partner.seat) else {
            return;
        };
        seat.checks.look(project);
    }

    fn begin_check(&mut self, paper: Paper, chapter: u32, range: Range<usize>) -> Task<Message> {
        let Some(project) = &self.project else {
            return Task::none();
        };
        let speller = self.own_speller(&project.book);
        let is_word = |word: &str| {
            let speller = speller.as_ref();
            speller.is_none_or(|own| own.wrong(word).is_empty())
        };
        let has_mind = self.writers().mind.is_some();
        let new = Check::book(project, (paper, chapter, range), &is_word, has_mind);
        let Some(seat) = &mut self.partner.seat else {
            return Task::none();
        };
        match new {
            Some(new) => seat.start_check(new),
            None => self.tell(NOTHING, None),
        }
        self.ask_mate();
        focus(paper.id())
    }

    fn spot_here(&self, paper: Paper) -> Option<Spot> {
        let project = self.project.as_ref();
        let part = project.and_then(|own| own.part_here(paper));
        let chapter = project.and_then(Project::chapter_here).unwrap_or(0);
        Some((paper, chapter, part?))
    }

    fn check_here(&mut self, paper: Paper) -> Task<Message> {
        match self.spot_here(paper) {
            Some((paper, chapter, part)) => self.begin_check(paper, chapter, part),
            None => {
                self.tell(NOTHING, None);
                focus(paper.id())
            }
        }
    }

    fn check_again(&mut self, paper: Paper) -> Task<Message> {
        let own = self.check_of(paper).zip(self.project.as_ref());
        let own = own.map(|(own, project)| {
            let is_book = own.claims().is_none();
            (own.chapter, own.range_now(project), is_book)
        });
        match own {
            Some((chapter, range, true)) => self.begin_check(paper, chapter, range),
            Some((chapter, range, false)) => self.begin_facts((paper, chapter, range), true),
            None => Task::none(),
        }
    }

    pub(crate) fn follow_check(&mut self, act: Act) -> Task<Message> {
        let paper = self.paper_in_use();
        let doubt = |place: usize| {
            let own = self.check_of(paper)?;
            own.proof()?.found().get(place).cloned()
        };
        match act {
            Act::Facts(fact) => return self.follow_facts(paper, fact),
            Act::Here => return self.check_here(paper),
            Act::Chapter(id) => {
                let Some(project) = &mut self.project else {
                    return Task::none();
                };
                if project.chapter_here() != Some(id) {
                    project.go_to_chapter(id);
                }
                project.show_book();
                self.turn_to(Paper::Page);
                let range = 0..self
                    .project
                    .as_ref()
                    .map_or(0, |own| own.book.text(id).len());
                return self.begin_check(Paper::Page, id, range);
            }
            Act::Again => return self.check_again(paper),
            Act::Stop | Act::Close => {
                if let Some(seat) = &mut self.partner.seat {
                    seat.end_check(paper, act == Act::Close);
                }
                self.ask_mate();
            }
            Act::Show(place) => {
                let own = self.check_of(paper);
                let range = own.and_then(|own| Some((own.chapter, own.place_of(place)?)));
                let project = self.project.as_mut();
                let found = range.zip(project).and_then(|((chapter, range), project)| {
                    let from = project.place_on(paper, chapter, range.start)?;
                    let until = project.place_on(paper, chapter, range.end)?;
                    project.sought(paper).1.select(from, until);
                    Some(())
                });
                if found.is_none() {
                    self.tell(GONE, None);
                }
            }
            Act::Page(place) => {
                if let Some(doubt) = doubt(place) {
                    return self.show_page(&doubt.page, false);
                }
            }
            Act::Change(place) => {
                if let Some(doubt) = doubt(place) {
                    return self.show_page(&doubt.page, true);
                }
            }
            Act::Fine(place) => {
                let own = self.check_of(paper);
                let own = own.and_then(|own| own.work.spot(place));
                let Some((_, own)) = own else {
                    return Task::none();
                };
                if let Some(project) = &mut self.project {
                    project.set(|book| book.cleared.add(own.clone()));
                }
                let text = "This does not come back in later checks.";
                self.tell(text, Some(Command::Check(Act::NotFine(own))));
            }
            Act::NotFine(own) => {
                if let Some(project) = &mut self.project {
                    project.set(|book| book.cleared.take_out(&own));
                }
            }
        }
        focus(paper.id())
    }

    fn show_page(&mut self, page: &Basis, is_change: bool) -> Task<Message> {
        let has = self.project.as_ref().map(|own| has_page(&own.book, page));
        if has != Some(true) {
            self.tell("This page is not there any more.", None);
            return Task::none();
        }
        let key = match page {
            Basis::Chapter(id) => return self.go_to(What::Chapter(*id)),
            Basis::Card(name, field) => {
                self.choose(Chosen::Card(name.clone()));
                Key::Card(field.unwrap_or(Field::Who))
            }
            Basis::Note(id) => {
                self.choose(Chosen::Note(*id));
                Key::Text
            }
        };
        let home = (self.here != self.home).then(|| raise(self.home));
        let field = is_change.then(|| focus(key.id()));
        Task::batch([home, field].into_iter().flatten())
    }

    pub(crate) fn checks_at(&mut self, height: f32) {
        self.settings.checks = height.clamp(LEAST, LEAST_HEIGHT * 2.0);
    }
}
