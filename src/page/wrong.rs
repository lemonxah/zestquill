use super::flow::Seen;
use super::{Page, Place, Spot};
use iced::advanced::Renderer as _;
use iced::advanced::graphics::geometry::Renderer as _;
use iced::widget::canvas::{Frame, Stroke, path};
use iced::{Color, Point, Rectangle, Vector};
use quill_spell::{Speller, trace, word_at};
use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;

const MOST_KNOWN: usize = 4000;
const WAVE: f32 = 5.0;
const HIGH: f32 = 1.3;
const THICK: f32 = 1.2;
const BELOW: f32 = 0.17;

type Ranges = Rc<[Range<usize>]>;

#[derive(Default)]
pub(super) struct Wrong {
    speller: Option<Rc<Speller>>,
    known: RefCell<HashMap<u64, Ranges>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    pub from: Place,
    pub until: Place,
    pub text: String,
    pub trace: String,
}

fn wave(builder: &mut path::Builder, from: Point, wide: f32) {
    let half = WAVE / 2.0;
    let count = (wide / half).round().max(2.0) as usize;
    builder.move_to(from);
    for step in 0..count {
        let start = from.x + step as f32 * half;
        let side = if step % 2 == 0 { -HIGH } else { HIGH };
        let top = Point::new(start + half / 2.0, from.y + side * 2.0);
        builder.quadratic_curve_to(top, Point::new(start + half, from.y));
    }
}

impl Page {
    pub fn spell(&mut self, speller: Option<&Rc<Speller>>) {
        let is_same = match (&self.wrong.speller, speller) {
            (Some(own), Some(new)) => Rc::ptr_eq(own, new),
            (None, None) => true,
            _ => false,
        };
        if !is_same {
            self.wrong.speller = speller.cloned();
            self.wrong.known.get_mut().clear();
        }
    }

    fn wrong_in(&self, sheet: usize, para: usize) -> Ranges {
        let para = self.pages.para(sheet, para).filter(|own| !own.is_break);
        let (Some(speller), Some(para)) = (&self.wrong.speller, para) else {
            return Rc::default();
        };
        let mut known = self.wrong.known.borrow_mut();
        if known.len() > MOST_KNOWN {
            known.clear();
        }
        let own = known.entry(para.key);
        own.or_insert_with(|| speller.wrong(&para.shown.text).into())
            .clone()
    }

    fn found(&self, sheet: usize, para: usize, range: &Range<usize>) -> Option<Found> {
        let text = &self.pages.para(sheet, para)?.shown.text;
        let place = |shown: usize| self.pages.place(Spot { sheet, para, shown });
        Some(Found {
            from: place(range.start),
            until: place(range.end),
            text: text.get(range.clone())?.to_owned(),
            trace: trace(text, range),
        })
    }

    pub fn word_at(&self, place: Place) -> Option<Found> {
        let Spot { sheet, para, shown } = self.pages.spot(place);
        let own = self.pages.para(sheet, para).filter(|own| !own.is_break)?;
        self.found(sheet, para, &word_at(&own.shown.text, shown)?)
    }

    pub fn wrong_at(&self, place: Place) -> Option<Found> {
        let Spot { sheet, para, shown } = self.pages.spot(place);
        let wrong = self.wrong_in(sheet, para);
        let mut wrong = wrong.iter();
        let range = wrong.find(|range| (range.start..=range.end).contains(&shown))?;
        self.found(sheet, para, range)
    }

    pub fn next_wrong(&self, is_back: bool) -> Option<Found> {
        let pages = &self.pages;
        let at = if is_back {
            self.from.min(self.at)
        } else {
            self.from.max(self.at)
        };
        let Spot { sheet, para, shown } = pages.spot(at);
        let sheets = pages.sheets.iter().enumerate();
        let all =
            sheets.flat_map(|(sheet, own)| (0..own.paras.len()).map(move |para| (sheet, para)));
        let all: Vec<(usize, usize)> = all.collect();
        let here = all.iter().position(|own| *own == (sheet, para))?;
        let near = |(sheet, para): (usize, usize), room: Range<usize>| {
            let wrong = self.wrong_in(sheet, para);
            let mut own = wrong.iter();
            let is_inside =
                |range: &&Range<usize>| room.start <= range.start && range.end <= room.end;
            let range = if is_back {
                own.rfind(is_inside)
            } else {
                own.find(is_inside)
            };
            range.and_then(|range| self.found(sheet, para, range))
        };
        let (first, last) = if is_back {
            (0..shown, 0..usize::MAX)
        } else {
            (shown..usize::MAX, 0..usize::MAX)
        };
        let others = (1..=all.len()).map(|step| {
            let step = if is_back { all.len() - step } else { step };
            all[(here + step) % all.len()]
        });
        let others = others.map(|own| (own, last.clone()));
        let mut rooms = std::iter::once(((sheet, para), first)).chain(others);
        rooms.find_map(|(own, room)| near(own, room))
    }

    fn is_in_work(&self, seen: &Seen, range: &Range<usize>) -> bool {
        let at = self.pages.spot(self.at);
        self.is_typing
            && (at.sheet, at.para) == (seen.sheet, seen.para)
            && (range.start..=range.end).contains(&at.shown)
    }

    fn waved(&self, seen: &[Seen]) -> Vec<(Point, f32)> {
        let (left, size) = {
            let flow = self.flow.borrow();
            (flow.frame.left, flow.face.size)
        };
        let mut waves = Vec::new();
        for own in seen {
            let wrong = self.wrong_in(own.sheet, own.para);
            for range in wrong.iter().filter(|range| !self.is_in_work(own, range)) {
                for (x, wide, row) in own.laid.boxes(range.clone(), false) {
                    let y = (own.top + row.base + size * BELOW).round() + 0.5;
                    waves.push((Point::new(left + x, y), wide));
                }
            }
        }
        waves
    }

    pub(super) fn waves(
        &self,
        renderer: &mut iced::Renderer,
        bounds: Rectangle,
        seen: &[Seen],
        colour: Color,
    ) {
        let waves = self.waved(seen);
        if waves.is_empty() {
            return;
        }
        let mut builder = path::Builder::new();
        for (from, wide) in waves {
            wave(&mut builder, from, wide);
        }
        let mut frame = Frame::new(renderer, bounds.size());
        let stroke = Stroke::default().with_color(colour).with_width(THICK);
        frame.stroke(&builder.build(), stroke);
        let geometry = frame.into_geometry();
        renderer.with_translation(Vector::new(bounds.x, bounds.y), |renderer| {
            renderer.draw_geometry(geometry);
        });
    }
}

#[cfg(test)]
impl Page {
    pub(crate) fn count_waves(&self) -> usize {
        let seen = self.flow.borrow_mut().seen(&self.pages, &self.tints);
        self.waved(&seen).len()
    }

    pub(crate) fn point_of(&self, place: Place) -> Option<Point> {
        let mut flow = self.flow.borrow_mut();
        let spot = self.pages.spot(place);
        let left = flow.frame.left;
        let seen = flow.seen(&self.pages, &self.tints);
        let mut seen = seen.iter();
        let own = seen.find(|own| (own.sheet, own.para) == (spot.sheet, spot.para))?;
        let (x, row) = own.laid.caret(spot.shown);
        Some(Point::new(left + x, own.top + row.top))
    }
}
