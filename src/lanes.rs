mod acts;
mod board;
mod card;
mod deeds;
mod hand;
mod lines;
pub mod menu;
mod page;
mod paint;
mod pane;
mod sight;
mod tones;
mod words;

use crate::app::command::Command;
use crate::app::fields::{Chosen, note};
use crate::app::project::Project;
use iced::{Point, Size, Vector};
use menu::{Aim, Deed};
use quill_book::Book;
use quill_book::branches::is_event;
use quill_book::lanes::{Drawing, Order, Spot, What};
use quill_book::pages::Place;
use serde::{Deserialize, Serialize};
use sight::Sight;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

const KEPT: &str = "timeline";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    Mark(What),
    Line(u32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    Draw(bool),
    Size(Size),
    Over(Option<Hit>),
    Click(Hit),
    Choose(Hit),
    Scroll(Vector),
    Zoom(f32, Option<Point>),
    Fit,
    Put(What, Spot),
    Ask(Aim),
    Do(Deed),
    Go(Hit),
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    #[serde(skip_serializing_if = "Option::is_none")]
    is_drawn: Option<bool>,
    is_as_told: bool,
}

type Known = (u64, [usize; 3], Order, Rc<Drawing>);

pub struct Lanes {
    zoom: f32,
    at: Vector,
    size: Size,
    is_placed: bool,
    over: Option<Hit>,
    last: Option<(Instant, Hit)>,
    waiting: Option<Hit>,
    known: RefCell<Option<Known>>,
}

impl Default for Lanes {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            at: Vector::ZERO,
            size: Size::ZERO,
            is_placed: false,
            over: None,
            last: None,
            waiting: None,
            known: RefCell::default(),
        }
    }
}

fn kept(book: &Book) -> Kept {
    let own = book.state.get(KEPT).cloned();
    own.and_then(|own| serde_json::from_value(own).ok())
        .unwrap_or_default()
}

pub fn is_as_told(book: &Book) -> bool {
    kept(book).is_as_told
}

impl Hit {
    fn chosen(self) -> Chosen {
        match self {
            Self::Mark(What::Event(id)) | Self::Line(id) => Chosen::Note(id),
            Self::Mark(What::Point(id)) => Chosen::Point(id),
        }
    }
}

impl Project {
    pub fn is_drawn(&self) -> bool {
        let first = || self.book.notes.iter().any(is_event);
        kept(&self.book).is_drawn.unwrap_or_else(first)
    }

    fn keep_lanes(&mut self, change: impl FnOnce(&mut Kept)) {
        let mut own = kept(&self.book);
        change(&mut own);
        if let Ok(own) = serde_json::to_value(own) {
            self.set(|book| {
                book.state.insert(KEPT.into(), own);
            });
        }
    }

    pub fn show_as_told(&mut self, is_as_told: bool, text: f32) {
        if self.is_as_told != is_as_told {
            self.is_as_told = is_as_told;
            (self.lanes.is_placed, self.lanes.over) = (false, None);
            self.keep_lanes(|own| own.is_as_told = is_as_told);
            self.place_lanes(text);
        }
    }

    fn order(&self) -> Order {
        if self.is_as_told {
            Order::Told
        } else {
            Order::Happened
        }
    }

    fn drawing(&self) -> Rc<Drawing> {
        let book = &self.book;
        let sizes = [book.notes.len(), book.points.len(), book.chapters.len()];
        let (number, order) = (self.number(), self.order());
        let mut known = self.lanes.known.borrow_mut();
        if let Some((.., drawing)) = known
            .as_ref()
            .filter(|own| (own.0, own.1, own.2) == (number, sizes, order))
        {
            return drawing.clone();
        }
        let drawing = Rc::new(Drawing::of(book, order));
        *known = Some((number, sizes, order, drawing.clone()));
        drawing
    }

    fn sight(&self, text: f32) -> Sight {
        let drawing = self.drawing();
        Sight {
            zoom: self.lanes.zoom,
            at: self.lanes.at,
            size: self.lanes.size,
            text,
            wide: drawing.wide,
            lanes: drawing.lanes.len(),
        }
    }

    fn here_in(&self, drawing: &Drawing) -> Option<(f32, f32)> {
        let here = self.chapter_here()?;
        drawing.here(self.book.order(here), here)
    }

    fn place_lanes(&mut self, text: f32) {
        let mut sight = self.sight(text).clamped();
        if self.lanes.size != Size::ZERO && !self.lanes.is_placed {
            let here = self.here_in(&self.drawing());
            sight = sight.placed(here.map_or(0.0, |(from, _)| from));
            self.lanes.is_placed = true;
        }
        self.lanes.at = sight.at;
    }

    fn see(&mut self, sight: Sight) {
        (self.lanes.zoom, self.lanes.at) = (sight.zoom, sight.at);
        self.lanes.over = None;
    }

    fn passage(&self, event: u32) -> Option<Place> {
        let note = note(&self.book, event)?;
        let mut pieces = self.book.pieces.iter();
        let piece = pieces.find(|piece| Some(piece.id) == note.from)?;
        let seams = self.book.seams(piece.chapter).into_iter();
        let (range, ..) = seams.into_iter().find(|(_, id, _)| *id == piece.id)?;
        let sheet = self.page.pages.order(piece.chapter)?;
        let at = self.page.pages.sheets[sheet].body() + range.start;
        Some(Place { sheet, at })
    }

    fn way_to(&self, hit: Hit) -> Option<Command> {
        let chapter = match hit {
            Hit::Mark(What::Event(id)) => {
                if let Some(place) = self.passage(id) {
                    return Some(Command::GoTo(place));
                }
                note(&self.book, id)?.chapter
            }
            Hit::Mark(What::Point(id)) => self.book.point(id)?.chapter,
            Hit::Line(_) => None,
        };
        let chapter = chapter.filter(|id| self.book.chapter(*id).is_some());
        chapter.map(Command::GoToChapter)
    }
}
