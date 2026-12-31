use super::{Play, piece};
use quill_book::book::{Book, Piece};
use quill_book::splice::difference;
use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Instant;

impl Play {
    pub fn edit(&mut self, place: usize, text: &str) -> bool {
        let text = piece(text);
        let trouble = self.bar(&text);
        let Some(known) = self.book.pieces.get(place) else {
            return false;
        };
        if trouble.is_some() || text.is_empty() {
            self.trouble = trouble;
            return false;
        }
        if known.text != text {
            self.steps.note(&self.book);
            self.change_piece(place, |piece| piece.change(text));
        }
        true
    }

    pub(super) fn change_piece(&mut self, place: usize, change: impl FnOnce(&mut Piece)) {
        let chapter = self.book.pieces[place].chapter;
        if let Some(piece) = self.book.piece_mut(place) {
            change(piece);
            piece.is_checked = true;
        }
        let start = self.book.range(chapter).start;
        self.book.cut_sums(chapter, place - start);
        self.mark(place);
        if !self.is_busy() {
            self.is_resting = false;
        }
        self.is_changed = true;
    }

    pub fn pick(&mut self, id: u32, take: usize) {
        if let Some(place) = self.book.place_of(id) {
            self.steps.note(&self.book);
            self.change_piece(place, |piece| piece.pick(take));
        }
    }

    pub fn lost(&self, chapter: u32, text: &str) -> usize {
        let cut = difference(&self.book.text(chapter), text);
        cut.map_or(0, |cut| self.book.lost(chapter, &cut))
    }

    pub fn rewrite(&mut self, chapter: u32, text: &str, now: Instant) -> bool {
        let Some(cut) = difference(&self.book.text(chapter), text) else {
            return false;
        };
        self.steps.note_typing(&self.book, cut.from, now);
        let before = self.book.pieces.clone();
        self.book.rewrite(chapter, text);
        self.mark_changed(&before);
        true
    }

    fn mark_changed(&mut self, before: &[Arc<Piece>]) {
        let known: BTreeSet<*const Piece> = before.iter().map(Arc::as_ptr).collect();
        let is_new = |piece: &Arc<Piece>| !known.contains(&Arc::as_ptr(piece));
        let places = 0..self.book.pieces.len();
        let changed = places.filter(|place| {
            let piece = &self.book.pieces[*place];
            is_new(piece) && !piece.is_checked
        });
        for place in changed.collect::<Vec<usize>>() {
            self.mark(place);
        }
        (self.is_changed, self.is_resting) = (true, false);
    }

    pub fn has_back(&self) -> bool {
        self.steps.has_back()
    }

    pub fn has_ahead(&self) -> bool {
        self.steps.has_ahead()
    }

    pub fn step(&mut self, is_ahead: bool) -> bool {
        let is_done = if is_ahead {
            self.steps.ahead(&mut self.book)
        } else {
            self.steps.back(&mut self.book)
        };
        if is_done {
            self.stop();
            self.older.clear();
            (self.fresh, self.is_changed) = (None, true);
        }
        is_done
    }

    pub fn change_text(&mut self, change: impl FnOnce(&mut Book) -> bool) -> bool {
        if self.is_busy() {
            return false;
        }
        let mut steps = self.steps.clone();
        steps.note(&self.book);
        let is_done = change(&mut self.book);
        if is_done {
            self.steps = steps;
            self.older.clear();
            (self.fresh, self.is_resting) = (None, false);
            self.is_changed = true;
        }
        is_done
    }

    pub fn pass(&mut self, is_passed: bool) {
        for place in 0..self.book.pieces.len() {
            let piece = &self.book.pieces[place];
            if !piece.is_read && piece.is_passed != is_passed {
                self.book.pieces[place] = Arc::new(Piece {
                    is_passed,
                    ..Piece::clone(piece)
                });
            }
        }
        (self.is_changed, self.is_resting) = (true, false);
    }
}
