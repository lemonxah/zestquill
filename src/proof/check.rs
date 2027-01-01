use super::right;
use crate::app::project::Project;
use crate::pads::Paper;
use quill_book::Book;
use quill_book::words::short;
use quill_mate::{Doubt, Errand, Origin, Proof};
use serde_json::Value;
use std::ops::Range;

const NAME: usize = 40;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum End {
    #[default]
    Whole,
    Bare,
    Stopped,
    Failed(String),
}

pub struct Check {
    pub paper: Paper,
    pub chapter: u32,
    pub proof: Proof,
    pub end: End,
    pub name: String,
    pub rows: Vec<(usize, Option<Range<usize>>)>,
    whole: String,
    range: Range<usize>,
    seen: Option<(u64, usize)>,
}

#[derive(Default)]
pub struct Checks {
    all: Vec<Check>,
    now: Option<Paper>,
}

fn text_of(project: &Project, paper: Paper, chapter: u32) -> String {
    match paper {
        Paper::Page => project.book.text(chapter),
        Paper::Pad(id) => {
            let pad = project.book.pad(id);
            pad.map(|pad| pad.text.clone()).unwrap_or_default()
        }
    }
}

fn nearest(text: &str, quote: &str, wanted: usize) -> Option<Range<usize>> {
    if quote.is_empty() {
        return None;
    }
    let places = text.match_indices(quote).map(|(at, _)| at);
    let at = places.min_by_key(|at| at.abs_diff(wanted))?;
    Some(at..at + quote.len())
}

fn name(book: &Book, paper: Paper, chapter: u32, is_whole: bool) -> String {
    match (paper, is_whole) {
        (Paper::Page, true) => format!("\u{201c}{}\u{201d}", short(&book.heading(chapter), NAME)),
        (Paper::Page, false) => "The passage".into(),
        (Paper::Pad(_), true) => "The pad".into(),
        (Paper::Pad(_), false) => "A part of the pad".into(),
    }
}

impl Check {
    pub fn new(
        project: &Project,
        paper: Paper,
        chapter: u32,
        range: Range<usize>,
        is_word: &dyn Fn(&str) -> bool,
        has_mind: bool,
    ) -> Option<Self> {
        let whole = text_of(project, paper, chapter);
        let text = whole.get(range.clone())?;
        if text.trim().is_empty() {
            return None;
        }
        let origin = match paper {
            Paper::Page => Origin::Chapter(chapter, range.start),
            Paper::Pad(id) => Origin::Pad(id),
        };
        let mut proof = Proof::new(&project.book, origin, text, is_word);
        let end = if has_mind {
            End::Whole
        } else {
            proof.stop();
            End::Bare
        };
        let is_whole = range.start == 0 && whole[range.end..].trim().is_empty();
        Some(Self {
            paper,
            chapter,
            proof,
            end,
            name: name(&project.book, paper, chapter, is_whole),
            rows: Vec::new(),
            whole,
            range,
            seen: None,
        })
    }

    pub fn is_running(&self) -> bool {
        !self.proof.is_over()
    }

    pub fn range_now(&self, project: &Project) -> Range<usize> {
        let new = text_of(project, self.paper, self.chapter);
        let (before, after) = (
            &self.whole[..self.range.start],
            &self.whole[self.range.end..],
        );
        let long = new.len().saturating_sub(after.len());
        let is_around = new.starts_with(before) && new.ends_with(after);
        if is_around && long >= before.len() {
            return before.len()..long;
        }
        let own = &self.whole[self.range.clone()];
        nearest(&new, own, self.range.start).unwrap_or(0..new.len())
    }

    pub fn place_of(&self, place: usize) -> Option<Range<usize>> {
        let own = self.rows.iter().find(|(own, _)| *own == place)?;
        own.1.clone()
    }

    fn look(&mut self, project: &Project) {
        let found = self.proof.found();
        let seen = Some((project.number(), found.len()));
        if self.seen == seen {
            return;
        }
        self.seen = seen;
        let text = text_of(project, self.paper, self.chapter);
        let place = |own: &Doubt| {
            let (from, until) = (own.at.start, own.at.end);
            let (from, until) = (from + self.range.start, until + self.range.start);
            nearest(&text, self.whole.get(from..until)?, from)
        };
        let cleared = &project.book.cleared;
        let rows = found.iter().enumerate();
        let rows = rows.filter(|(_, own)| !cleared.has(&right(own)));
        self.rows = rows.map(|(at, own)| (at, place(own))).collect();
    }
}

impl Checks {
    pub fn of(&self, paper: Paper) -> Option<&Check> {
        self.all.iter().find(|own| own.paper == paper)
    }

    pub fn is_asked(&self, paper: Paper) -> bool {
        self.now == Some(paper)
    }

    pub fn start(&mut self, new: Check) {
        self.close(new.paper);
        self.all.push(new);
    }

    pub fn close(&mut self, paper: Paper) {
        self.all.retain(|own| own.paper != paper);
        self.now.take_if(|own| *own == paper);
    }

    pub fn stop(&mut self, paper: Paper, end: End) {
        let own = self.all.iter_mut().find(|own| own.paper == paper);
        if let Some(own) = own.filter(|own| own.is_running()) {
            own.proof.stop();
            own.end = end;
        }
        self.now.take_if(|own| *own == paper);
    }

    pub fn stop_all(&mut self, end: &End) {
        let papers: Vec<Paper> = self.all.iter().map(|own| own.paper).collect();
        papers
            .into_iter()
            .for_each(|paper| self.stop(paper, end.clone()));
    }

    pub fn fail(&mut self, why: String) {
        if let Some(paper) = self.now {
            self.stop(paper, End::Failed(why));
        }
    }

    pub fn next(&mut self) -> Option<Errand> {
        let own = self.all.iter().find(|own| own.is_running())?;
        self.now = Some(own.paper);
        own.proof.ask()
    }

    pub fn hear(&mut self, value: Option<Value>) {
        let now = self.now.take();
        let own = self.all.iter_mut().find(|own| Some(own.paper) == now);
        if let Some(own) = own {
            own.proof.hear(value.as_ref());
        }
    }

    pub fn look(&mut self, project: &Project) {
        self.all.retain(|own| match own.paper {
            Paper::Page => project.book.chapter(own.chapter).is_some(),
            Paper::Pad(id) => project.book.pad(id).is_some(),
        });
        self.all.iter_mut().for_each(|own| own.look(project));
    }
}
