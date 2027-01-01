use super::look::LookUp;
use super::work::Work;
use crate::app::project::Project;
use crate::pads::Paper;
use quill_book::Book;
use quill_book::words::short;
use quill_mate::{Claims, Origin, Proof};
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

pub type Spot = (Paper, u32, Range<usize>);

pub struct Check {
    pub paper: Paper,
    pub chapter: u32,
    pub work: Work,
    pub look: Option<LookUp>,
    pub end: End,
    pub name: String,
    pub rows: Vec<(usize, Option<Range<usize>>)>,
    whole: String,
    range: Range<usize>,
    seen: Option<(u64, usize)>,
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

fn place_of(paper: Paper, chapter: u32, at: usize) -> Origin {
    match paper {
        Paper::Page => Origin::Chapter(chapter, at),
        Paper::Pad(id) => Origin::Pad(id),
    }
}

impl Check {
    fn of(
        project: &Project,
        (paper, chapter, range): Spot,
        make: impl FnOnce(&str) -> Work,
    ) -> Option<Self> {
        let whole = text_of(project, paper, chapter);
        let text = whole.get(range.clone())?;
        if text.trim().is_empty() {
            return None;
        }
        let work = make(text);
        let is_whole = range.start == 0 && whole[range.end..].trim().is_empty();
        Some(Self {
            paper,
            chapter,
            work,
            look: None,
            end: End::Whole,
            name: name(&project.book, paper, chapter, is_whole),
            rows: Vec::new(),
            whole,
            range,
            seen: None,
        })
    }

    pub fn book(
        project: &Project,
        spot: Spot,
        is_word: &dyn Fn(&str) -> bool,
        has_mind: bool,
    ) -> Option<Self> {
        let origin = place_of(spot.0, spot.1, spot.2.start);
        let make = |text: &str| {
            let own = Proof::new(&project.book, origin, text, is_word);
            Work::Book(Box::new(own))
        };
        let mut own = Self::of(project, spot, make)?;
        if !has_mind {
            own.work.stop();
            own.end = End::Bare;
        }
        Some(own)
    }

    pub fn facts(project: &Project, spot: Spot, old: Option<&Claims>) -> Option<Self> {
        let make = |text: &str| {
            let new = Claims::new(&project.book, text);
            let new = match old {
                Some(old) => new.after(old),
                None => new,
            };
            Work::Facts(Box::new(new))
        };
        Self::of(project, spot, make)
    }

    pub fn claims(&self) -> Option<&Claims> {
        match &self.work {
            Work::Facts(own) => Some(own),
            Work::Book(_) => None,
        }
    }

    pub fn proof(&self) -> Option<&Proof> {
        match &self.work {
            Work::Book(own) => Some(own),
            Work::Facts(_) => None,
        }
    }

    pub fn is_running(&self) -> bool {
        self.work.is_running()
    }

    pub fn has_ended(&self) -> bool {
        !self.is_running() && matches!(self.end, End::Whole | End::Bare)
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

    pub fn look_at(&mut self, project: &Project) {
        let seen = Some((project.number(), self.work.many()));
        if self.seen == seen {
            return;
        }
        self.seen = seen;
        let text = text_of(project, self.paper, self.chapter);
        let place = |own: Range<usize>| {
            let (from, until) = (own.start + self.range.start, own.end + self.range.start);
            nearest(&text, self.whole.get(from..until)?, from)
        };
        let cleared = &project.book.cleared;
        let rows = (0..self.work.many()).filter_map(|row| {
            let (at, right) = self.work.spot(row)?;
            (!cleared.has(&right)).then(|| (row, place(at)))
        });
        self.rows = rows.collect();
    }
}
