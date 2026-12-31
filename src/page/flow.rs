use super::lay::{Face, Laid, Role};
use iced::Size;
use iced::advanced::graphics::text::{cosmic_text, font_system};
use quill_book::pages::{Pages, Place, Spot};
use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;

const MOST_LAID: usize = 700;
const GUESS: f32 = 0.43;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Anchor {
    pub sheet: usize,
    pub para: usize,
    pub off: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub size: Size,
    pub width: f32,
    pub left: f32,
    pub paper: f32,
    pub side: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    pub gap: f32,
    pub top: f32,
    pub number: f32,
    pub title: f32,
    pub bottom: f32,
}

#[derive(Clone, Debug)]
pub struct Seen {
    pub sheet: usize,
    pub para: usize,
    pub top: f32,
    pub laid: Rc<Laid>,
}

#[derive(Debug)]
pub struct Flow {
    pub face: Face,
    pub room: Room,
    pub anchor: Anchor,
    pub frame: Frame,
    pub measure: f32,
    pub tint: cosmic_text::Color,
    pub cover: f32,
    laid: HashMap<u64, (Rc<Laid>, u64)>,
    heights: HashMap<u64, f32>,
    turn: u64,
}

pub type Tints = Vec<Vec<Range<usize>>>;

impl Flow {
    pub fn new(face: Face, room: Room, measure: f32) -> Self {
        Self {
            face,
            room,
            anchor: Anchor::default(),
            frame: Frame {
                size: Size::new(800.0, 600.0),
                width: measure,
                left: 100.0,
                paper: 700.0,
                side: 80.0,
            },
            measure,
            tint: cosmic_text::Color::rgb(0, 0, 0),
            cover: 0.0,
            laid: HashMap::new(),
            heights: HashMap::new(),
            turn: 0,
        }
    }

    pub fn forget(&mut self) {
        self.laid.clear();
        self.heights.clear();
    }

    pub fn dress(&mut self, face: Face, room: Room, measure: f32) {
        if (self.face, self.room, self.measure) != (face, room, measure) {
            (self.face, self.room, self.measure) = (face, room, measure);
            self.forget();
            self.resize(self.frame.size);
        }
    }

    pub fn paint(&mut self, tint: cosmic_text::Color) {
        if self.tint != tint {
            self.tint = tint;
            self.laid.clear();
        }
    }

    pub fn resize(&mut self, size: Size) {
        let side = (self.measure * 0.14).clamp(24.0, 110.0);
        let most = (size.width - 40.0).max(120.0);
        let paper = (self.measure + side * 2.0).min(most).round();
        let side = side.min(paper * 0.12).round();
        let width = paper - side * 2.0;
        let left = ((size.width - paper) / 2.0 + side).round();
        if (width - self.frame.width).abs() > 0.5 {
            self.forget();
        }
        self.frame = Frame {
            size,
            width,
            left,
            paper,
            side,
        };
    }

    fn role(pages: &Pages, sheet: usize, para: usize) -> Role {
        let paras = &pages.sheets[sheet].paras;
        match para {
            0 => Role::Title,
            _ if paras[para].is_break => Role::Break,
            1 => Role::First,
            _ if paras[para - 1].is_break => Role::First,
            _ => Role::Text,
        }
    }

    fn tints(pages: &Pages, tints: &Tints, sheet: usize, para: usize) -> Vec<Range<usize>> {
        let own = &pages.sheets[sheet].paras[para];
        let Some(tints) = tints.get(sheet).filter(|_| para > 0) else {
            return Vec::new();
        };
        let body = pages.sheets[sheet].body();
        let ranges = tints.iter().filter_map(|range| {
            let from = (range.start + body).clamp(own.from, own.end()) - own.from;
            let until = (range.end + body).clamp(own.from, own.end()) - own.from;
            let shown = own.shown.place(from)..own.shown.place(until);
            (shown.start < shown.end).then_some(shown)
        });
        ranges.collect()
    }

    pub fn lay(&mut self, pages: &Pages, tints: &Tints, sheet: usize, para: usize) -> Rc<Laid> {
        let own = &pages.sheets[sheet].paras[para];
        let role = Self::role(pages, sheet, para);
        let tint = Self::tints(pages, tints, sheet, para);
        self.turn += 1;
        if let Some((laid, last)) = self.laid.get_mut(&own.key)
            && laid.tint == tint
            && laid.role == role
        {
            *last = self.turn;
            return laid.clone();
        }
        let mut fonts = match font_system().write() {
            Ok(fonts) => fonts,
            Err(broken) => broken.into_inner(),
        };
        let width = self.frame.width;
        let laid = Laid::new(fonts.raw(), &self.face, own, role, width, tint, self.tint);
        let laid = Rc::new(laid);
        self.heights.insert(own.key, laid.height);
        self.laid.insert(own.key, (laid.clone(), self.turn));
        if self.laid.len() > MOST_LAID {
            let old = self.turn.saturating_sub(MOST_LAID as u64 / 2);
            self.laid.retain(|_, (_, last)| *last > old);
        }
        laid
    }

    fn guess(&self, pages: &Pages, sheet: usize, para: usize) -> f32 {
        let own = &pages.sheets[sheet].paras[para];
        if let Some(height) = self.heights.get(&own.key) {
            return *height;
        }
        let size = if para == 0 {
            self.face.title
        } else {
            self.face.size
        };
        let wide = own.shown.text.len() as f32 * size * GUESS;
        let rows = (wide / self.frame.width).ceil().max(1.0);
        rows * (self.face.size * self.face.leading).round()
    }

    pub fn above(&self, sheet: usize, para: usize) -> f32 {
        let room = &self.room;
        match para {
            0 if sheet == 0 => room.gap + room.top + room.number,
            0 => room.top + room.number,
            1 => room.title,
            _ => 0.0,
        }
    }

    fn below(&self, pages: &Pages, sheet: usize, para: usize) -> f32 {
        if para + 1 == pages.sheets[sheet].paras.len() {
            self.room.bottom + self.room.gap
        } else {
            0.0
        }
    }

    fn whole(&mut self, pages: &Pages, tints: &Tints, at: (usize, usize)) -> f32 {
        let height = self.lay(pages, tints, at.0, at.1).height;
        self.above(at.0, at.1) + height + self.below(pages, at.0, at.1)
    }

    fn before(pages: &Pages, at: (usize, usize)) -> Option<(usize, usize)> {
        match at {
            (0, 0) => None,
            (sheet, 0) => Some((sheet - 1, pages.sheets[sheet - 1].paras.len() - 1)),
            (sheet, para) => Some((sheet, para - 1)),
        }
    }

    fn after(pages: &Pages, at: (usize, usize)) -> Option<(usize, usize)> {
        let (sheet, para) = at;
        if para + 1 < pages.sheets[sheet].paras.len() {
            Some((sheet, para + 1))
        } else {
            (sheet + 1 < pages.sheets.len()).then_some((sheet + 1, 0))
        }
    }

    pub fn settle(&mut self, pages: &Pages, tints: &Tints) {
        if pages.is_empty() {
            self.anchor = Anchor::default();
            return;
        }
        let sheet = self.anchor.sheet.min(pages.sheets.len() - 1);
        let para = self.anchor.para.min(pages.sheets[sheet].paras.len() - 1);
        let mut at = (sheet, para);
        let mut off = self.anchor.off;
        while off < 0.0 {
            let Some(before) = Self::before(pages, at) else {
                off = off.max(-self.cover);
                break;
            };
            at = before;
            off += self.whole(pages, tints, at);
        }
        loop {
            let height = self.whole(pages, tints, at);
            if off < height {
                break;
            }
            let Some(after) = Self::after(pages, at) else {
                break;
            };
            off -= height;
            at = after;
        }
        self.anchor = Anchor {
            sheet: at.0,
            para: at.1,
            off,
        };
        self.stay_inside(pages, tints);
    }

    fn stay_inside(&mut self, pages: &Pages, tints: &Tints) {
        let wanted = self.frame.size.height * 0.6;
        let mut at = (self.anchor.sheet, self.anchor.para);
        let mut rest = self.whole(pages, tints, at) - self.anchor.off;
        while rest < wanted {
            let Some(after) = Self::after(pages, at) else {
                let missing = wanted - rest;
                let mut at = (self.anchor.sheet, self.anchor.para);
                let mut off = self.anchor.off - missing;
                while off < 0.0 {
                    let Some(before) = Self::before(pages, at) else {
                        off = 0.0;
                        break;
                    };
                    at = before;
                    off += self.whole(pages, tints, at);
                }
                self.anchor = Anchor {
                    sheet: at.0,
                    para: at.1,
                    off,
                };
                return;
            };
            at = after;
            rest += self.whole(pages, tints, at);
        }
    }

    pub fn seen(&mut self, pages: &Pages, tints: &Tints) -> Vec<Seen> {
        let mut seen = Vec::new();
        if pages.is_empty() {
            return seen;
        }
        let mut at = (self.anchor.sheet, self.anchor.para);
        let mut top = -self.anchor.off;
        while top < self.frame.size.height {
            let laid = self.lay(pages, tints, at.0, at.1);
            let start = top + self.above(at.0, at.1);
            top = start + laid.height + self.below(pages, at.0, at.1);
            seen.push(Seen {
                sheet: at.0,
                para: at.1,
                top: start.round(),
                laid,
            });
            let Some(after) = Self::after(pages, at) else {
                break;
            };
            at = after;
        }
        seen
    }

    pub fn scroll(&mut self, pages: &Pages, tints: &Tints, by: f32) {
        self.anchor.off += by;
        self.settle(pages, tints);
    }

    pub fn go(&mut self, pages: &Pages, tints: &Tints, place: Place, from_top: f32) {
        let spot = pages.spot(place);
        if pages.is_empty() {
            return;
        }
        let laid = self.lay(pages, tints, spot.sheet, spot.para);
        let (_, row) = laid.caret(spot.shown);
        self.anchor = Anchor {
            sheet: spot.sheet,
            para: spot.para,
            off: self.above(spot.sheet, spot.para) + row.top - from_top,
        };
        self.settle(pages, tints);
    }

    pub fn show(&mut self, pages: &Pages, tints: &Tints, place: Place) {
        let spot = pages.spot(place);
        let height = self.frame.size.height;
        let edge = (height * 0.12).min(90.0);
        let high = (self.cover + 12.0).min(height * 0.7).max(edge);
        let seen = self.seen(pages, tints);
        let own = seen
            .iter()
            .find(|seen| (seen.sheet, seen.para) == (spot.sheet, spot.para));
        let Some(own) = own else {
            self.go(pages, tints, place, (height * 0.4).max(high));
            return;
        };
        let (_, row) = own.laid.caret(spot.shown);
        let (top, bottom) = (own.top + row.top, own.top + row.top + row.height);
        if top < high {
            self.scroll(pages, tints, top - high);
        } else if bottom > height - edge {
            self.scroll(pages, tints, bottom - height + edge);
        }
    }

    pub fn hit(&mut self, pages: &Pages, tints: &Tints, x: f32, y: f32) -> Place {
        let seen = self.seen(pages, tints);
        let own = seen.iter().rfind(|seen| seen.top <= y).or(seen.first());
        let Some(own) = own else {
            return Place::default();
        };
        let shown = own.laid.hit(x - self.frame.left, y - own.top);
        pages.place(Spot {
            sheet: own.sheet,
            para: own.para,
            shown,
        })
    }

    pub fn extent(&self, pages: &Pages) -> (f32, f32) {
        let (mut before, mut whole) = (0.0, 0.0);
        for (sheet, own) in pages.sheets.iter().enumerate() {
            for para in 0..own.paras.len() {
                if (sheet, para) == (self.anchor.sheet, self.anchor.para) {
                    before = whole + self.anchor.off.max(0.0);
                }
                whole += self.above(sheet, para) + self.guess(pages, sheet, para);
                whole += self.below(pages, sheet, para);
            }
        }
        let most = (whole - self.frame.size.height * 0.6).max(1.0);
        (before.clamp(0.0, most), most)
    }

    pub fn go_part(&mut self, pages: &Pages, tints: &Tints, part: f32) {
        let (_, most) = self.extent(pages);
        let wanted = part.clamp(0.0, 1.0) * most;
        let mut whole = 0.0;
        for (sheet, own) in pages.sheets.iter().enumerate() {
            for para in 0..own.paras.len() {
                let height = self.above(sheet, para)
                    + self.guess(pages, sheet, para)
                    + self.below(pages, sheet, para);
                if whole + height > wanted {
                    let off = wanted - whole;
                    self.anchor = Anchor { sheet, para, off };
                    self.settle(pages, tints);
                    return;
                }
                whole += height;
            }
        }
    }
}
