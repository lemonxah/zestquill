use super::{Change, Play, piece};
use quill_book::book::Piece;
use quill_book::chats::Desk;
use std::collections::BTreeSet;
use std::sync::Arc;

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
            self.touch(Change::Step);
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
        self.touch(Change::Quiet);
    }

    pub fn pick(&mut self, id: u32, take: usize) {
        if let Some(place) = self.book.place_of(id) {
            self.touch(Change::Step);
            self.change_piece(place, |piece| piece.pick(take));
        }
    }

    pub fn take_out(&mut self, id: u32) -> bool {
        let Some(place) = self.book.place_of(id) else {
            return false;
        };
        self.stop_at(Desk::Story);
        self.touch(Change::Step);
        let chapter = self.book.pieces[place].chapter;
        if place + 1 == self.book.pieces.len() && chapter == self.book.now {
            self.book.take_back();
            return true;
        }
        self.book.set_out(place, true);
        self.book.pieces.remove(place);
        let start = self.book.range(chapter).start;
        self.book.cut_sums(chapter, place.saturating_sub(start));
        self.book.kept.retain(|(known, _)| *known != id);
        self.book.forget(&BTreeSet::from([id]));
        true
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
        self.touch(Change::Quiet);
        self.is_resting = false;
    }
}
