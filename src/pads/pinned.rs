use super::{Open, Paper};
use crate::app::finding::Finding;
use crate::app::project::{MANY_WORDS, Project, Section};
use crate::page::{Act, Flag, Page};
use crate::settings::Split;
use iced::Point;
use quill_book::Pin;
use quill_book::pages::{Edit, Place};
use quill_book::quotes::is_straight;

const END: Place = Place {
    sheet: usize::MAX,
    at: usize::MAX,
};

impl Project {
    pub fn pad_shown(&self) -> Option<u32> {
        let is_page_needed = self.moving.is_some() && self.split == Split::Whole;
        let is_shown = self.has_pad && self.is_page_shown() && !is_page_needed;
        let pad = self.book.pad(self.pad).filter(|_| is_shown);
        pad.map(|pad| pad.id)
    }

    pub fn pad_in_use(&self) -> Option<u32> {
        let is_used = self.split == Split::Whole || self.is_on_pad;
        self.pad_shown().filter(|_| is_used)
    }

    pub fn open(&self, id: u32) -> Option<&Open> {
        self.opens.iter().find(|own| own.id == id)
    }

    fn open_mut(&mut self, id: u32) -> Option<&mut Open> {
        self.opens.iter_mut().find(|own| own.id == id)
    }

    pub fn page_of(&self, paper: Paper) -> &Page {
        let own = match paper {
            Paper::Page => None,
            Paper::Pad(id) => self.open(id),
        };
        own.map_or(&self.page, |own| &own.page)
    }

    pub fn sought(&mut self, paper: Paper) -> (&mut Finding, &mut Page) {
        let place = match paper {
            Paper::Page => None,
            Paper::Pad(id) => self.opens.iter().position(|own| own.id == id),
        };
        match place {
            Some(place) => {
                let own = &mut self.opens[place];
                (&mut own.finding, &mut own.page)
            }
            None => (&mut self.finding, &mut self.page),
        }
    }

    pub(crate) fn lay_out(&mut self, ids: &[u32]) {
        for id in ids {
            if self.open(*id).is_none()
                && let Some(pad) = self.book.pad(*id)
            {
                self.opens.push(Open::new(pad, &self.page));
            }
        }
    }

    pub(crate) fn match_pads(&mut self) {
        self.book.find_pads();
        let book = &self.book;
        self.opens.retain_mut(|own| {
            let pad = book.pad(own.id);
            if let Some(pad) = pad {
                own.match_to(pad);
            }
            pad.is_some()
        });
    }

    pub(crate) fn mark_pins(&mut self, open: &[u32]) {
        let pages = &self.page.pages;
        let pads = self.book.pads.iter().filter_map(|pad| {
            let (place, is_after) = match &pad.pin {
                Some(pin) => (pages.place_in(pin.chapter, pin.at)?, pin.is_after),
                None => (END, true),
            };
            let spot = pages.spot(place);
            Some(Flag {
                pad: pad.id,
                name: pad.name.clone(),
                sheet: spot.sheet,
                para: spot.para,
                is_after,
                is_on: open.contains(&pad.id),
            })
        });
        let mut flags: Vec<Flag> = pads.collect();
        flags.sort_by_key(|flag| (flag.sheet, flag.para, flag.is_after));
        self.page.flags = flags;
        self.page.is_aiming = self.moving.is_some();
    }

    pub fn new_pad(&mut self, pin: Option<Pin>) -> Option<u32> {
        let id = self.book.new_pad(pin, crate::shelf::now())?;
        self.touch();
        Some(id)
    }

    pub fn show_pad(&mut self, id: u32) {
        self.has_board = false;
        if !self.is_page_shown() {
            self.show(Section::Pads);
        }
        (self.pad, self.has_pad, self.is_on_pad) = (id, true, true);
    }

    fn pin_at(&self, place: Place, is_after: bool) -> Option<Pin> {
        let (chapter, at) = self.page.pages.body_at(place)?;
        self.book.pin(chapter, at, is_after)
    }

    pub fn pin_here(&self) -> Option<Pin> {
        let pages = &self.page.pages;
        let (at, end) = (pages.spot(self.page.at), pages.spot(END));
        let is_end = (at.sheet, at.para) == (end.sheet, end.para);
        self.pin_at(self.page.at, true).filter(|_| !is_end)
    }

    pub fn pin_beside(&self, is_after: bool) -> Option<Pin> {
        let (from, at) = (self.page.from, self.page.at);
        let place = if is_after { from.max(at) } else { from.min(at) };
        self.pin_at(place, is_after)
    }

    pub fn look_at_pin(&mut self, id: u32) {
        let pin = self.book.pad(id).map(|pad| pad.pin.as_ref());
        let place = match pin {
            Some(Some(pin)) => self.page.pages.place_in(pin.chapter, pin.at),
            Some(None) => Some(END),
            None => None,
        };
        if let Some(place) = place {
            self.page.look_at(place);
        }
    }

    pub fn move_pin(&mut self, id: u32) {
        self.moving = (self.moving != Some(id)).then_some(id);
        if self.moving.is_some() {
            self.has_board = false;
            if !self.is_page_shown() {
                self.show(Section::Pads);
            }
            self.look_at_pin(id);
        }
    }

    pub fn set_pin(&mut self, id: u32, pin: Option<Pin>) {
        self.steps.note(&self.book);
        if let Some(pad) = self.book.pad_mut(id) {
            (pad.pin, pad.is_moved, pad.passage) = (pin, false, None);
        }
        self.moving = None;
        self.touch();
    }

    pub(crate) fn take_pin(&mut self, point: Point) {
        let Some(id) = self.moving.take() else {
            return;
        };
        let pin = self.page.gap(point.y).and_then(|gap| {
            let para = self.page.pages.para(gap.sheet, gap.para)?;
            let place = Place {
                sheet: gap.sheet,
                at: para.from,
            };
            self.pin_at(place, gap.is_after)
        });
        if pin.is_some() {
            self.set_pin(id, pin);
        }
    }

    pub fn pin_name(&self, id: u32) -> String {
        let Some(pad) = self.book.pad(id) else {
            return String::new();
        };
        if let Some(own) = &pad.passage {
            let heading = self.book.heading(own.first.chapter);
            let place = format!("Taken from \u{201c}{}\u{201d}, {heading}", own.quote());
            return if pad.is_moved {
                format!("Its paragraph was removed. {place}")
            } else {
                place
            };
        }
        let place = match &pad.pin {
            None => "at the end of the book".to_owned(),
            Some(pin) => {
                let heading = self.book.heading(pin.chapter);
                let side = if pin.is_after { "after" } else { "before" };
                match pin.quote() {
                    words if words.is_empty() => format!("in {heading}"),
                    words => format!("{side} \u{201c}{words}\u{201d}, {heading}"),
                }
            }
        };
        if pad.is_moved {
            return format!("Its paragraph was removed. Now {place}");
        }
        let mut letters = place.chars();
        let first = letters.next().into_iter().flat_map(char::to_uppercase);
        first.chain(letters).collect()
    }

    fn keep_pad(&mut self, id: u32) {
        let own = self.open(id).map(|own| (own.name(), own.text()));
        let (Some((name, text)), Some(pad)) = (own, self.book.pad_mut(id)) else {
            return;
        };
        (pad.name, pad.text) = (name, text);
        pad.changed = crate::shelf::now();
        self.touch();
    }

    pub(super) fn change_pad(&mut self, id: u32, change: impl FnOnce(&mut Open) -> bool) {
        if self.open_mut(id).is_some_and(change) {
            self.keep_pad(id);
        }
    }

    pub fn act_on(&mut self, paper: Paper, act: Act) {
        let act = match act {
            Act::Put(text) if text.contains(is_straight) => {
                Act::Put(self.typed_quotes(paper, text))
            }
            act => act,
        };
        let Paper::Pad(id) = paper else {
            return self.act(act);
        };
        match act {
            Act::Undo => self.undo_pad(id),
            Act::Redo => self.redo_pad(id),
            Act::Copied => self.copied(paper),
            act if self.is_waiting && !matches!(act, Act::Wheel(_) | Act::Bar(_)) => {}
            act => self.change_pad(id, |own| own.act(act)),
        }
    }

    pub(crate) fn copied(&mut self, paper: Paper) {
        let (_, page) = self.sought(paper);
        page.act(Act::Copied);
        self.share_copied(paper);
    }

    fn share_copied(&mut self, paper: Paper) {
        let copied = self.page_of(paper).copied();
        self.page.know_copied(copied.clone());
        for own in &mut self.opens {
            own.page.know_copied(copied.clone());
        }
    }

    pub fn copy_selected(&mut self, paper: Paper) -> String {
        self.copied(paper);
        self.page_of(paper).selected()
    }

    pub fn copy_pad(&mut self, id: u32) -> String {
        self.lay_out(&[id]);
        let text = self.open_mut(id).map(|own| own.page.copy_body(0));
        self.share_copied(Paper::Pad(id));
        text.unwrap_or_default()
    }

    pub fn has_back_on(&self, paper: Paper) -> bool {
        match paper {
            Paper::Page => self.has_back(),
            Paper::Pad(id) => {
                self.put == Some((id, true)) || self.open(id).is_some_and(Open::has_back)
            }
        }
    }

    pub fn has_ahead_on(&self, paper: Paper) -> bool {
        match paper {
            Paper::Page => self.has_ahead(),
            Paper::Pad(id) => {
                self.put == Some((id, false)) || self.open(id).is_some_and(Open::has_ahead)
            }
        }
    }

    pub fn undo_pad(&mut self, id: u32) {
        if self.put == Some((id, true)) {
            self.undo();
            self.put = Some((id, false));
        } else {
            self.change_pad(id, Open::undo);
        }
    }

    pub fn redo_pad(&mut self, id: u32) {
        if self.put == Some((id, false)) {
            self.redo();
            self.put = Some((id, true));
        } else {
            self.change_pad(id, Open::redo);
        }
    }

    pub fn put_pad(&mut self, id: u32) -> bool {
        let text = self.book.pad(id).map(|pad| pad.text.trim().len());
        let Some(long) = text.filter(|long| *long > 0 && !self.is_waiting) else {
            return false;
        };
        self.steps.note(&self.book);
        let Some(pin) = self.book.put_pad(id) else {
            return false;
        };
        self.shown_again();
        self.touch();
        self.put = Some((id, true));
        let until = self.book.spot(&pin).unwrap_or(0);
        let place = |at: usize| self.page.pages.place_in(pin.chapter, at);
        if let Some((from, until)) = place(until.saturating_sub(long)).zip(place(until)) {
            self.page.go(until);
            self.page.look_at(from);
        }
        true
    }

    pub fn replace_on(&mut self, paper: Paper, is_all: bool) -> usize {
        let (finding, page) = self.sought(paper);
        let hits = finding.hits(page, is_all);
        if hits.is_empty() {
            return 0;
        }
        let edit = page.pages.replace(&hits, &finding.new);
        if is_all && paper == Paper::Page {
            self.keep_version("before replacing");
        }
        self.apply_on(paper, &edit);
        let (finding, page) = self.sought(paper);
        if is_all {
            finding.tick_all(false);
        }
        Finding::show(page);
        hits.len()
    }

    fn apply_on(&mut self, paper: Paper, edit: &Edit) {
        match paper {
            Paper::Page => self.change(|book| {
                book.apply(&edit.changes);
            }),
            Paper::Pad(id) => self.change_pad(id, |own| {
                own.change(|book, _| {
                    book.apply(&edit.changes);
                })
            }),
        }
    }

    pub(crate) fn put_word(&mut self, paper: Paper, from: Place, until: Place, word: &str) {
        if self.is_waiting {
            return;
        }
        let edit = self.page_of(paper).pages.replace(&[(from, until)], word);
        self.apply_on(paper, &edit);
        let page = self.sought(paper).1;
        let end = Place {
            at: from.at + word.len(),
            ..from
        };
        page.select(end, end);
    }

    fn keep_before(&self, id: u32) {
        let text = self.book.pad(id).map(|pad| pad.text.as_str());
        if quill_book::words::count(text.unwrap_or_default()) >= MANY_WORDS {
            self.keep_version("before a deletion");
        }
    }

    pub fn empty_pad(&mut self, id: u32) {
        self.keep_before(id);
        self.lay_out(&[id]);
        self.change_pad(id, |own| {
            own.change(|book, chapter| {
                book.rewrite(chapter, "");
            })
        });
        if let Some(pad) = self.book.pad_mut(id) {
            pad.is_used = false;
        }
    }

    pub fn name_pad(&mut self, id: u32, name: &str) {
        self.lay_out(&[id]);
        self.change_pad(id, |own| {
            own.change(|book, chapter| {
                book.set_title(chapter, name);
            })
        });
    }

    pub fn remove_pad(&mut self, id: u32) -> String {
        self.keep_before(id);
        let name = self.book.pad(id).map(|pad| pad.name.clone());
        self.steps.note_pad(&self.book, id);
        self.book.drop_pad(id);
        self.moving = self.moving.filter(|own| *own != id);
        self.match_pads();
        self.touch();
        name.unwrap_or_default()
    }
}
