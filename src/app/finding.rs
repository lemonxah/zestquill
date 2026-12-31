use crate::page::Page;
use quill_book::find::{Hit, How, keep_ticks};
use quill_book::pages::Place;
use std::ops::Range;

const ROWS: f32 = 6.0;
const MOST_ROWS: usize = 40;

#[derive(Clone, Debug)]
pub enum Hits {
    List,
    Top(f32),
    Go(usize),
    Tick(usize, bool),
    All(bool),
}

#[derive(Clone, Debug, Default)]
pub struct Finding {
    pub is_open: bool,
    pub is_listed: bool,
    pub words: String,
    pub new: String,
    pub how: How,
    pub rows: Vec<Hit>,
    top: f32,
    size: f32,
}

fn show_hit(page: &mut Page) {
    if let Some((from, until)) = page.hits.get(page.hit).copied() {
        page.select(from, until);
    }
}

impl Finding {
    pub fn open(&mut self, page: &mut Page, size: f32) {
        (self.is_open, self.size) = (true, size);
        let selected = page.selected();
        if !selected.is_empty() && !selected.contains('\n') {
            self.words = selected;
        }
        page.cover(self.cover(page));
        self.seek(page);
    }

    pub fn close(&mut self, page: &mut Page) {
        self.is_open = false;
        page.hits.clear();
        self.rows.clear();
        page.cover(0.0);
    }

    fn cover(&self, page: &Page) -> f32 {
        let bar = self.size * 5.2 + 22.0;
        if self.is_listed {
            bar + self.head_height() + self.list_height(page) + 12.0
        } else {
            bar
        }
    }

    pub fn head_height(&self) -> f32 {
        (self.size * 1.8).round()
    }

    pub fn row_height(&self) -> f32 {
        (self.size * 2.9).round()
    }

    pub fn list_height(&self, page: &Page) -> f32 {
        let most = self.row_height() * ROWS;
        most.min(page.height() * 0.45).round()
    }

    fn list(&mut self, page: &Page) {
        self.rows.clear();
        if self.is_listed {
            let hits = page.hits.iter();
            let rows = hits.map(|(from, until)| page.pages.hit(*from, *until));
            self.rows = rows.map(Option::unwrap_or_default).collect();
        }
    }

    pub fn seek(&mut self, page: &mut Page) {
        page.hits = if self.is_open {
            page.pages.find(&self.words, self.how)
        } else {
            Vec::new()
        };
        let at = page.from.min(page.at);
        let next = page.hits.iter().position(|(from, _)| *from >= at);
        page.hit = next.unwrap_or(0);
        self.list(page);
        show_hit(page);
    }

    pub fn seek_again(&mut self, page: &mut Page) {
        if self.is_open {
            let hit = page.hit;
            page.hits = page.pages.find(&self.words, self.how);
            page.hit = hit.min(page.hits.len().saturating_sub(1));
            let old = std::mem::take(&mut self.rows);
            self.list(page);
            keep_ticks(&old, &mut self.rows);
        }
    }

    pub fn next(page: &mut Page, is_back: bool) {
        let many = page.hits.len();
        if many > 0 {
            let by = if is_back { many - 1 } else { 1 };
            page.hit = (page.hit + by) % many;
            show_hit(page);
        }
    }

    pub fn chosen(&self) -> usize {
        self.rows.iter().filter(|row| !row.is_off).count()
    }

    pub fn hits(&self, page: &Page, is_all: bool) -> Vec<(Place, Place)> {
        if !is_all {
            return page.hits.get(page.hit).copied().into_iter().collect();
        }
        let is_off = |place: usize| self.rows.get(place).is_some_and(|row| row.is_off);
        let hits = page.hits.iter().enumerate();
        let hits = hits.filter(|(place, _)| !self.is_listed || !is_off(*place));
        hits.map(|(_, hit)| *hit).collect()
    }

    pub fn show(page: &mut Page) {
        show_hit(page);
    }

    pub fn tick_all(&mut self, is_on: bool) {
        self.rows.iter_mut().for_each(|row| row.is_off = !is_on);
    }

    pub fn follow(&mut self, page: &mut Page, act: Hits) {
        match act {
            Hits::List => {
                self.is_listed = !self.is_listed;
                self.list(page);
                page.cover(self.cover(page));
                show_hit(page);
            }
            Hits::Top(top) => self.top = top,
            Hits::Go(place) => {
                page.hit = place.min(page.hits.len().saturating_sub(1));
                show_hit(page);
            }
            Hits::Tick(place, is_on) => {
                if let Some(row) = self.rows.get_mut(place) {
                    row.is_off = !is_on;
                }
            }
            Hits::All(is_on) => self.tick_all(is_on),
        }
    }

    fn most_top(&self, page: &Page) -> f32 {
        let all = self.rows.len() as f32 * self.row_height();
        (all - self.list_height(page)).max(0.0)
    }

    pub fn rows_shown(&self, page: &Page) -> Range<usize> {
        let top = self.top.min(self.most_top(page));
        let first = (top / self.row_height().max(1.0)) as usize;
        let first = first.saturating_sub(1);
        first..(first + MOST_ROWS).min(self.rows.len())
    }

    pub fn row_in_sight(&mut self, page: &Page) -> Option<f32> {
        let (row, list) = (self.row_height(), self.list_height(page));
        let at = page.hit as f32 * row;
        let top = if at < self.top {
            at
        } else {
            self.top.max(at + row - list)
        };
        self.top = top.clamp(0.0, self.most_top(page));
        self.is_listed.then_some(self.top)
    }
}
