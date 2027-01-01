use crate::app::finding::Finding;
use crate::app::project::write_down;
use crate::page::{Act, Page};
use quill_book::pages::{Place, Sheet};
use quill_book::steps::Steps;
use quill_book::words::count;
use quill_book::{Book, Pad};
use std::ops::Range;

pub struct Open {
    pub id: u32,
    pub page: Page,
    pub finding: Finding,
    pub words: usize,
    book: Book,
    steps: Steps,
}

impl Open {
    pub fn new(pad: &Pad, like: &Page) -> Self {
        let mut book = Book::new("");
        let chapter = book.new_chapter(&pad.name);
        book.rewrite(chapter, &pad.text);
        if let Some(chapter) = book.chapter_mut(chapter) {
            chapter.is_plain = true;
        }
        let mut page = Page::new(&book);
        page.dress(like.dress, like.zoom);
        page.know_copied(like.copied());
        page.is_tall = true;
        let end = page.pages.sheets.first().map_or(0, Sheet::end);
        page.go(Place { sheet: 0, at: end });
        Self {
            id: pad.id,
            page,
            finding: Finding::default(),
            words: count(&pad.text),
            book,
            steps: Steps::default(),
        }
    }

    fn chapter(&self) -> u32 {
        self.book.chapters.first().map_or(0, |own| own.id)
    }

    pub fn name(&self) -> String {
        let own = self.book.chapters.first();
        own.map(|own| own.title.clone()).unwrap_or_default()
    }

    pub fn text(&self) -> String {
        self.book.text(self.chapter())
    }

    pub fn part_here(&self) -> Option<Range<usize>> {
        let page = &self.page;
        let (from, until) = (page.from.min(page.at), page.from.max(page.at));
        let (chapter, from) = page.pages.body_at(from)?;
        let (_, until) = page.pages.body_at(until)?;
        self.book.whole_paragraphs(chapter, &(from..until))
    }

    pub fn words_selected(&self) -> usize {
        if self.page.has_selection() {
            self.page.pages.count(self.page.from, self.page.at)
        } else {
            0
        }
    }

    fn changed(&mut self) {
        self.words = count(&self.text());
        self.finding.seek_again(&mut self.page);
    }

    pub fn act(&mut self, act: Act) -> bool {
        let Some(wish) = self.page.act(act) else {
            return false;
        };
        if wish.edit.changes.is_empty() {
            self.page.take(&self.book, &wish);
            return false;
        }
        write_down(&mut self.book, &mut self.page, &mut self.steps, &wish);
        self.changed();
        true
    }

    pub fn change(&mut self, change: impl FnOnce(&mut Book, u32)) -> bool {
        self.steps.note(&self.book);
        let chapter = self.chapter();
        change(&mut self.book, chapter);
        self.page.sync(&self.book);
        self.changed();
        true
    }

    pub fn match_to(&mut self, pad: &Pad) {
        if self.name() != pad.name || self.text() != pad.text {
            self.change(|book, chapter| {
                book.set_title(chapter, &pad.name);
                book.rewrite(chapter, &pad.text);
            });
        }
    }

    pub fn has_back(&self) -> bool {
        self.steps.has_back()
    }

    pub fn has_ahead(&self) -> bool {
        self.steps.has_ahead()
    }

    fn step(&mut self, step: impl FnOnce(&mut Steps, &mut Book) -> bool) -> bool {
        let is_done = step(&mut self.steps, &mut self.book);
        self.page.follow(&self.book);
        self.changed();
        is_done
    }

    pub fn undo(&mut self) -> bool {
        self.step(Steps::back)
    }

    pub fn redo(&mut self) -> bool {
        self.step(Steps::ahead)
    }
}
