mod flags;
mod flow;
mod lay;
#[cfg(test)]
mod tests;
mod widget;
mod wrong;

pub use flags::Flag;
use flow::{Flow, Room, Tints};
use iced::Point;
use iced::advanced::graphics::text::cosmic_text::Color;
use lay::Face;
use quill_book::mark::Look;
use quill_book::pages::{Edit, GAP, Pages, Pick, Place, Spot, Step, pasted};
use quill_book::{Book, By};
use std::cell::RefCell;
pub use widget::{Paint, page};
pub use wrong::Found;
use wrong::Wrong;

pub const READING: f32 = 0.4;
const BOOK_FONT: &str = "Libertinus Serif";
pub const TYPE_FONT: &str = "Courier Prime";
const LEAST_ZOOM: f32 = 0.6;
const MOST_ZOOM: f32 = 3.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Dress {
    #[default]
    Book,
    Manuscript,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Motion {
    By(Step),
    Up,
    Down,
    Home,
    End,
    PageUp,
    PageDown,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    Put(String),
    Paste(String),
    Insert(String),
    Enter,
    Line,
    Erase(Step),
    Go(Motion, bool),
    Press(Point, u8, bool),
    Aim(Point),
    Drag(Point),
    Wheel(f32),
    Bar(f32),
    All,
    Look(Pick),
    Scene,
    Copied,
    Undo,
    Redo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Typed,
    Other,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Wish {
    pub edit: Edit,
    pub from: Option<Place>,
    pub kind: Kind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Fresh,
    Select,
    Hit,
    Found,
}

pub struct Page {
    pub pages: Pages,
    pub from: Place,
    pub at: Place,
    pub hits: Vec<(Place, Place)>,
    pub hit: usize,
    pub zoom: f32,
    pub dress: Dress,
    pub has_tint: bool,
    pub flags: Vec<Flag>,
    news: Vec<u32>,
    pub fresh: Vec<(Place, Place)>,
    pub is_aiming: bool,
    pub is_tall: bool,
    pub is_asking: bool,
    is_typing: bool,
    wrong: Wrong,
    goal: Option<f32>,
    look: Option<Look>,
    grain: Option<(u8, Place, Place)>,
    copied: Option<(String, String)>,
    tints: Tints,
    heads: Vec<String>,
    flow: RefCell<Flow>,
}

fn heads(book: &Book) -> Vec<String> {
    let heads = book.chapters.iter().zip(book.numbers());
    let heads = heads.map(|(chapter, number)| match number {
        Some(number) => format!("Chapter {number}"),
        None if chapter.is_out => "Not part of the book".into(),
        None => String::new(),
    });
    heads.collect()
}

fn face(dress: Dress, zoom: f32) -> (Face, Room, f32) {
    match dress {
        Dress::Book => (
            Face {
                family: BOOK_FONT,
                size: 18.0 * zoom,
                leading: 1.45,
                title: 27.0 * zoom,
                indent: 6,
                is_first_indented: false,
                is_justified: true,
                has_caps: true,
                ornament: "*\u{2003}*\u{2003}*",
            },
            Room {
                gap: 28.0,
                top: 56.0 * zoom,
                number: 30.0 * zoom,
                title: 34.0 * zoom,
                bottom: 72.0 * zoom,
            },
            560.0 * zoom,
        ),
        Dress::Manuscript => (
            Face {
                family: TYPE_FONT,
                size: 16.0 * zoom,
                leading: 2.0,
                title: 16.0 * zoom,
                indent: 5,
                is_first_indented: true,
                is_justified: false,
                has_caps: false,
                ornament: "#",
            },
            Room {
                gap: 28.0,
                top: 160.0 * zoom,
                number: 32.0 * zoom,
                title: 32.0 * zoom,
                bottom: 96.0 * zoom,
            },
            624.0 * zoom,
        ),
    }
}

impl Page {
    pub fn new(book: &Book) -> Self {
        let (face, room, measure) = face(Dress::Book, 1.0);
        let mut page = Self {
            pages: Pages::default(),
            from: Place::default(),
            at: Place::default(),
            hits: Vec::new(),
            hit: 0,
            zoom: 1.0,
            dress: Dress::Book,
            has_tint: true,
            flags: Vec::new(),
            news: Vec::new(),
            fresh: Vec::new(),
            is_aiming: false,
            is_tall: false,
            is_asking: false,
            is_typing: false,
            wrong: Wrong::default(),
            goal: None,
            look: None,
            grain: None,
            copied: None,
            tints: Vec::new(),
            heads: Vec::new(),
            flow: RefCell::new(Flow::new(face, room, measure)),
        };
        page.sync(book);
        page
    }

    pub fn dress(&mut self, dress: Dress, zoom: f32) {
        (self.dress, self.zoom) = (dress, zoom.clamp(LEAST_ZOOM, MOST_ZOOM));
        let (face, room, measure) = face(self.dress, self.zoom);
        let flow = self.flow.get_mut();
        flow.dress(face, room, measure);
        flow.settle(&self.pages, &self.tints);
    }

    fn mark(&self, place: Place) -> Option<(u32, bool, usize)> {
        let sheet = self.pages.sheets.get(place.sheet)?;
        let body = sheet.body();
        let is_title = place.at < body;
        let at = if is_title { place.at } else { place.at - body };
        Some((sheet.id, is_title, at))
    }

    fn marked(&self, place: Place, mark: Option<(u32, bool, usize)>) -> Place {
        let known = mark.and_then(|(id, is_title, at)| {
            let sheet = self.pages.order(id)?;
            let own = &self.pages.sheets[sheet];
            let at = if is_title {
                at.min(own.title().len())
            } else {
                own.body() + at
            };
            Some(Place { sheet, at })
        });
        self.pages.clamp(known.unwrap_or(place))
    }

    pub fn sync(&mut self, book: &Book) {
        let marks = [self.mark(self.from), self.mark(self.at)];
        let sheets = &self.pages.sheets;
        let top = sheets.get(self.flow.get_mut().anchor.sheet);
        let top = top.map(|sheet| sheet.id);
        self.pages.sync(book);
        if let Some(sheet) = top.and_then(|id| self.pages.order(id)) {
            self.flow.get_mut().anchor.sheet = sheet;
        }
        self.tints = self
            .pages
            .sheets
            .iter()
            .map(|sheet| {
                let seams = book.seams(sheet.id).into_iter();
                let seams = seams.filter(|(_, _, by)| self.has_tint && *by == By::Mate);
                seams.map(|(range, _, _)| range).collect()
            })
            .collect();
        self.find_news(book);
        self.heads = heads(book);
        self.from = self.marked(self.from, marks[0]);
        self.at = self.marked(self.at, marks[1]);
        self.flow.get_mut().settle(&self.pages, &self.tints);
    }

    pub fn follow(&mut self, book: &Book) {
        let old = self.pages.sheets.clone();
        self.sync(book);
        if let Some(place) = self.pages.end_of_change(&old) {
            self.select(place, place);
        }
    }

    fn find_news(&mut self, book: &Book) {
        self.fresh.clear();
        if self.news.is_empty() {
            return;
        }
        for (place, sheet) in self.pages.sheets.iter().enumerate() {
            let body = sheet.body();
            let seams = book.seams(sheet.id).into_iter();
            let seams = seams.filter(|(_, id, _)| self.news.contains(id));
            let at = |at: usize| Place {
                sheet: place,
                at: body + at,
            };
            self.fresh
                .extend(seams.map(|(range, ..)| (at(range.start), at(range.end))));
        }
    }

    pub fn add_news(&mut self, book: &Book, id: u32) {
        self.news.push(id);
        self.find_news(book);
    }

    pub fn end_news(&mut self) {
        self.news.clear();
        self.fresh.clear();
    }

    pub fn take(&mut self, book: &Book, wish: &Wish) {
        self.pages.sync(book);
        self.at = self.pages.clamp(wish.edit.at);
        self.from = wish.from.map_or(self.at, |from| self.pages.clamp(from));
        self.sync(book);
        self.reveal();
    }

    pub fn go(&mut self, place: Place) {
        let place = self.pages.clamp(place);
        (self.from, self.at, self.goal, self.look) = (place, place, None, None);
        self.look_at(place);
    }

    pub fn look_at(&mut self, place: Place) {
        let place = self.pages.clamp(place);
        let top = self.flow.borrow().frame.size.height * 0.2;
        let flow = self.flow.get_mut();
        flow.go(&self.pages, &self.tints, place, top);
    }

    pub fn select(&mut self, from: Place, at: Place) {
        (self.from, self.at) = (self.pages.clamp(from), self.pages.clamp(at));
        self.goal = None;
        self.reveal();
    }

    pub fn cover(&mut self, high: f32) {
        let flow = self.flow.get_mut();
        flow.cover = high;
        flow.settle(&self.pages, &self.tints);
    }

    pub fn height(&self) -> f32 {
        self.flow.borrow().frame.size.height
    }

    pub fn reveal(&mut self) {
        let flow = self.flow.get_mut();
        flow.show(&self.pages, &self.tints, self.at);
    }

    pub fn show(&mut self, place: Place) {
        let place = self.pages.clamp(place);
        let flow = self.flow.get_mut();
        flow.show(&self.pages, &self.tints, place);
    }

    pub fn is_in_sight(&self, place: Place) -> bool {
        let spot = self.pages.spot(place);
        let mut flow = self.flow.borrow_mut();
        let height = flow.frame.size.height;
        let seen = flow.seen(&self.pages, &self.tints);
        let mut seen = seen.iter();
        let own = seen.find(|own| (own.sheet, own.para) == (spot.sheet, spot.para));
        own.is_some_and(|own| {
            let (_, row) = own.laid.caret(spot.shown);
            (0.0..height).contains(&(own.top + row.top))
        })
    }

    pub fn has_selection(&self) -> bool {
        self.from != self.at
    }

    pub fn selected(&self) -> String {
        self.pages.copied(self.from, self.at)
    }

    pub fn sheet_in_sight(&self) -> usize {
        let mut flow = self.flow.borrow_mut();
        let middle = flow.frame.size.height * READING;
        let seen = flow.seen(&self.pages, &self.tints);
        let own = seen.iter().rfind(|own| own.top <= middle);
        own.or(seen.first()).map_or(0, |own| own.sheet)
    }

    pub fn is_picked(&self, pick: Pick) -> bool {
        if self.has_selection() {
            return self.pages.has_look(self.from, self.at, pick);
        }
        let look = self.look.unwrap_or_else(|| self.look_here());
        match pick {
            Pick::Italic => look.is_italic,
            Pick::Bold => look.is_bold,
        }
    }

    fn look_here(&self) -> Look {
        let spot = self.pages.spot(self.at);
        let para = self.pages.para(spot.sheet, spot.para);
        para.map_or(Look::default(), |para| para.shown.look(spot.shown))
    }

    pub(crate) fn before(&self) -> &str {
        let spot = self.pages.spot(self.from.min(self.at));
        let para = self.pages.para(spot.sheet, spot.para);
        para.and_then(|para| para.shown.text.get(..spot.shown))
            .unwrap_or_default()
    }

    fn put(&self, text: &str, kind: Kind) -> Option<Wish> {
        let edit = self.pages.put(self.from, self.at, text, self.look);
        Some(Wish {
            edit,
            from: None,
            kind,
        })
    }

    fn other(edit: Edit) -> Option<Wish> {
        Some(Wish {
            edit,
            from: None,
            kind: Kind::Other,
        })
    }

    pub fn act(&mut self, act: Act) -> Option<Wish> {
        if !matches!(act, Act::Wheel(_) | Act::Bar(_) | Act::Copied) {
            self.is_typing = matches!(act, Act::Put(_) | Act::Erase(_));
        }
        let is_blank = matches!(&act, Act::Put(text) if text.trim().is_empty());
        let is_move = matches!(
            act,
            Act::Go(..) | Act::Press(..) | Act::Aim(_) | Act::Drag(_)
        );
        if !matches!(
            act,
            Act::Go(
                Motion::Up | Motion::Down | Motion::PageUp | Motion::PageDown,
                _
            )
        ) {
            self.goal = None;
        }
        let wish = match act {
            Act::Put(text) => self.put(&text, Kind::Typed),
            Act::Paste(text) => {
                let known = self.copied.as_ref().filter(|(shown, _)| *shown == text);
                let text = known.map_or_else(|| pasted(&text), |(_, source)| source.clone());
                self.put(&text, Kind::Other)
            }
            Act::Insert(text) => self.put(&text, Kind::Other),
            Act::Enter => self.put(GAP, Kind::Typed),
            Act::Line => self.put("\n", Kind::Typed),
            Act::Erase(_) if self.has_selection() => self.put("", Kind::Other),
            Act::Erase(step) => {
                let edit = self.pages.back_to(self.at, step);
                let is_letter = matches!(step, Step::Left | Step::Right);
                Some(Wish {
                    edit,
                    from: None,
                    kind: if is_letter { Kind::Typed } else { Kind::Other },
                })
            }
            Act::Scene => Self::other(self.pages.scene(self.from, self.at)),
            Act::Look(pick) if self.has_selection() => {
                let (edit, start) = self.pages.set_look(self.from, self.at, pick);
                Some(Wish {
                    edit,
                    from: Some(start),
                    kind: Kind::Other,
                })
            }
            Act::Look(pick) => {
                let mut look = self.look.unwrap_or_else(|| self.look_here());
                match pick {
                    Pick::Italic => look.is_italic = !look.is_italic,
                    Pick::Bold => look.is_bold = !look.is_bold,
                }
                self.look = Some(look);
                return None;
            }
            Act::Go(motion, is_selecting) => {
                self.walk(motion, is_selecting);
                None
            }
            Act::Press(point, clicks, is_selecting) => {
                self.press(point, clicks, is_selecting);
                None
            }
            Act::Aim(point) => {
                let place = self.place_under(point);
                let selected = self.from.min(self.at)..self.from.max(self.at);
                if !selected.contains(&place) {
                    (self.from, self.at) = (place, place);
                }
                None
            }
            Act::Drag(point) => {
                self.drag(point);
                None
            }
            Act::Wheel(by) => {
                let flow = self.flow.get_mut();
                flow.scroll(&self.pages, &self.tints, by);
                return None;
            }
            Act::Bar(part) => {
                let flow = self.flow.get_mut();
                flow.go_part(&self.pages, &self.tints, part);
                return None;
            }
            Act::All => {
                self.select_all();
                None
            }
            Act::Copied => {
                self.copied = Some(self.copy(self.from, self.at));
                return None;
            }
            Act::Undo | Act::Redo => return None,
        };
        if is_move || wish.is_some() && !is_blank {
            self.look = None;
        }
        wish
    }

    fn select_all(&mut self) {
        let sheet = self.pages.whole_sheet(self.at);
        let is_whole = (self.from.min(self.at), self.from.max(self.at)) == sheet;
        (self.from, self.at) = if is_whole || sheet.0 == sheet.1 {
            let end = self.pages.walk(self.at, Step::End);
            (Place::default(), end)
        } else {
            sheet
        };
    }

    fn copy(&self, from: Place, at: Place) -> (String, String) {
        let source = self.pages.copied_marks(from, at);
        (self.pages.copied(from, at), source)
    }

    pub fn copy_body(&mut self, sheet: usize) -> String {
        let end = self
            .pages
            .sheets
            .get(sheet)
            .map(|own| (own.body(), own.end()));
        let (from, until) = end.unwrap_or_default();
        let place = |at: usize| Place { sheet, at };
        let copied = self.copy(place(from), place(until));
        let shown = copied.0.clone();
        self.copied = Some(copied);
        shown
    }

    pub fn copied(&self) -> Option<(String, String)> {
        self.copied.clone()
    }

    pub fn know_copied(&mut self, copied: Option<(String, String)>) {
        self.copied = copied;
    }

    fn place_under(&mut self, point: Point) -> Place {
        let flow = self.flow.get_mut();
        flow.hit(&self.pages, &self.tints, point.x, point.y)
    }

    fn press(&mut self, point: Point, clicks: u8, is_selecting: bool) {
        let place = self.place_under(point);
        if is_selecting && clicks == 1 {
            self.at = place;
            self.grain = Some((1, self.from, self.from));
            return;
        }
        let (from, until) = self.grain_at(place, clicks);
        (self.from, self.at) = (from, until);
        self.grain = Some((clicks, from, until));
    }

    fn grain_at(&self, place: Place, clicks: u8) -> (Place, Place) {
        match clicks {
            1 => (place, place),
            2 => self.pages.word(place),
            _ => self.pages.paragraph(place),
        }
    }

    fn drag(&mut self, point: Point) {
        let Some((clicks, from, until)) = self.grain else {
            return;
        };
        let flow = self.flow.get_mut();
        let height = flow.frame.size.height;
        let beyond = if point.y < 0.0 {
            point.y
        } else {
            (point.y - height).max(0.0)
        };
        if beyond != 0.0 {
            let by = beyond.clamp(-60.0, 60.0) * 0.6;
            flow.scroll(&self.pages, &self.tints, by);
        }
        let y = point.y.clamp(0.0, height - 1.0);
        let place = flow.hit(&self.pages, &self.tints, point.x, y);
        let (start, end) = self.grain_at(place, clicks);
        (self.from, self.at) = if start < from {
            (until, start)
        } else {
            (from, end)
        };
    }

    fn walk(&mut self, motion: Motion, is_selecting: bool) {
        let (low, high) = (self.from.min(self.at), self.from.max(self.at));
        let place = match motion {
            Motion::By(Step::Left) if self.has_selection() && !is_selecting => low,
            Motion::By(Step::Right) if self.has_selection() && !is_selecting => high,
            Motion::By(step) => self.pages.walk(self.at, step),
            Motion::Home | Motion::End => self.edge(motion == Motion::Home),
            Motion::Up => self.climb(false),
            Motion::Down => self.climb(true),
            Motion::PageUp => self.turn(-1.0),
            Motion::PageDown => self.turn(1.0),
        };
        self.at = place;
        if !is_selecting {
            self.from = place;
        }
        self.reveal();
    }

    fn edge(&mut self, is_start: bool) -> Place {
        let spot = self.pages.spot(self.at);
        let flow = self.flow.get_mut();
        if self.pages.is_empty() {
            return self.at;
        }
        let laid = flow.lay(&self.pages, &self.tints, spot.sheet, spot.para);
        let (_, row) = laid.caret(spot.shown);
        let x = if is_start { 0.0 } else { f32::MAX };
        let shown = laid.hit(x, row.top + row.height / 2.0);
        self.pages.place(Spot { shown, ..spot })
    }

    fn climb(&mut self, is_down: bool) -> Place {
        if self.pages.is_empty() {
            return self.at;
        }
        let spot = self.pages.spot(self.at);
        let flow = self.flow.get_mut();
        let laid = flow.lay(&self.pages, &self.tints, spot.sheet, spot.para);
        let (x, row) = laid.caret(spot.shown);
        let goal = *self.goal.get_or_insert(x);
        let y = if is_down {
            row.top + row.height * 1.5
        } else {
            row.top - row.height * 0.5
        };
        if (0.0..laid.height).contains(&y) {
            let shown = laid.hit(goal, y);
            return self.pages.place(Spot { shown, ..spot });
        }
        let step = if is_down {
            Step::ParaDown
        } else {
            Step::ParaUp
        };
        let edge = if is_down {
            spot
        } else {
            Spot { shown: 0, ..spot }
        };
        let next = self
            .pages
            .spot(self.pages.walk(self.pages.place(edge), step));
        if (next.sheet, next.para) == (spot.sheet, spot.para) {
            let step = if is_down { Motion::End } else { Motion::Home };
            return self.edge(step == Motion::Home);
        }
        let laid = flow.lay(&self.pages, &self.tints, next.sheet, next.para);
        let y = if is_down { 1.0 } else { laid.height - 1.0 };
        let shown = laid.hit(goal, y);
        self.pages.place(Spot { shown, ..next })
    }

    fn turn(&mut self, pages: f32) -> Place {
        let flow = self.flow.get_mut();
        let height = flow.frame.size.height;
        let seen = flow.seen(&self.pages, &self.tints);
        let spot = self.pages.spot(self.at);
        let own = seen
            .iter()
            .find(|seen| (seen.sheet, seen.para) == (spot.sheet, spot.para));
        let (x, y) = own.map_or((0.0, height / 2.0), |own| {
            let (x, row) = own.laid.caret(spot.shown);
            (x, own.top + row.top + row.height / 2.0)
        });
        let goal = *self.goal.get_or_insert(x);
        let before = flow.anchor;
        flow.scroll(&self.pages, &self.tints, pages * height * 0.85);
        if flow.anchor == before {
            let step = if pages < 0.0 { Step::Start } else { Step::End };
            return self.pages.walk(self.at, step);
        }
        let y = y.clamp(height * 0.15, height * 0.85);
        flow.hit(&self.pages, &self.tints, goal + flow.frame.left, y)
    }

    pub fn paint(&self, tint: iced::Color) {
        let [red, green, blue, _] = tint.into_rgba8();
        self.flow.borrow_mut().paint(Color::rgb(red, green, blue));
    }

    pub fn is_empty(&self) -> bool {
        self.pages.is_empty()
    }
}
