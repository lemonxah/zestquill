use crate::page::Page;
use quill_book::find::How;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Finding {
    pub is_open: bool,
    pub words: String,
    pub new: String,
    pub how: How,
}

fn show_hit(page: &mut Page) {
    if let Some((from, until)) = page.hits.get(page.hit).copied() {
        page.select(from, until);
    }
}

impl Finding {
    pub fn open(&mut self, page: &mut Page) {
        self.is_open = true;
        let selected = page.selected();
        if !selected.is_empty() && !selected.contains('\n') {
            self.words = selected;
        }
        self.seek(page);
    }

    pub fn close(&mut self, page: &mut Page) {
        self.is_open = false;
        page.hits.clear();
    }

    pub fn seek(&self, page: &mut Page) {
        page.hits = if self.is_open {
            page.pages.find(&self.words, self.how)
        } else {
            Vec::new()
        };
        let at = page.from.min(page.at);
        let next = page.hits.iter().position(|(from, _)| *from >= at);
        page.hit = next.unwrap_or(0);
        show_hit(page);
    }

    pub fn seek_again(&self, page: &mut Page) {
        if self.is_open {
            let hit = page.hit;
            page.hits = page.pages.find(&self.words, self.how);
            page.hit = hit.min(page.hits.len().saturating_sub(1));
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

    pub fn hits(
        page: &Page,
        is_all: bool,
    ) -> Vec<(quill_book::pages::Place, quill_book::pages::Place)> {
        if is_all {
            page.hits.clone()
        } else {
            page.hits.get(page.hit).copied().into_iter().collect()
        }
    }

    pub fn show(page: &mut Page) {
        show_hit(page);
    }
}
