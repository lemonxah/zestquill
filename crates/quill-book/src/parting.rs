use crate::book::{Book, Piece};
use crate::chapters::Chapter;
use std::sync::Arc;

const GAP: &str = "\n\n";

impl Book {
    fn halve(&mut self, place: usize, at: usize) {
        let id = self.next_id();
        let Some(piece) = self.piece_mut(place) else {
            return;
        };
        let (left, right) = piece.text.split_at(at);
        let (left, right) = (left.trim_end().to_owned(), right.trim_start().to_owned());
        let mut next = Piece {
            id,
            gap: String::new(),
            ..piece.clone()
        };
        piece.change(left);
        next.change(right);
        (next.takes, next.take) = (Vec::new(), 0);
        self.pieces.insert(place + 1, Arc::new(next));
    }

    fn first_after(&mut self, id: u32, at: usize) -> usize {
        let mut start = 0;
        for place in self.range(id) {
            let piece = &self.pieces[place];
            if piece.is_out {
                continue;
            }
            let from = start + piece.gap.len();
            let end = from + piece.text.len();
            let inside = at.clamp(from, end) - from;
            if piece.text[..inside].trim().is_empty() {
                return place;
            }
            if !piece.text[inside..].trim().is_empty() {
                self.halve(place, inside);
                return place + 1;
            }
            start = end;
        }
        self.range(id).end
    }

    pub fn split_chapter(&mut self, id: u32, at: usize) -> Option<u32> {
        let place = self.order(id);
        if place >= self.chapters.len() || !self.text(id).is_char_boundary(at) {
            return None;
        }
        let start = self.range(id).start;
        let first = self.first_after(id, at);
        let until = self.range(id).end;
        let new = self.next_id();
        for place in first..until {
            if let Some(piece) = self.piece_mut(place) {
                piece.chapter = new;
                if place == first {
                    piece.gap.clear();
                }
            }
        }
        let mut chapter = Chapter::new(new, "");
        self.cut_sums(id, first - start);
        if let Some(old) = self.chapter_mut(id) {
            let tail = old.take_tail();
            if first < until {
                chapter.tail = tail;
            }
        }
        self.chapters.insert(place + 1, chapter);
        let later = self.remarks.iter_mut();
        for remark in later.filter(|own| own.chapter == id && own.from >= at) {
            remark.chapter = new;
            (remark.from, remark.until) = (remark.from - at, remark.until - at);
        }
        self.split_pads(id, at, new);
        self.settle_parts();
        Some(new)
    }

    pub fn join_chapter(&mut self, id: u32) -> bool {
        let place = self.order(id);
        let Some(next) = self.chapters.get(place + 1).map(|next| next.id) else {
            return false;
        };
        let long = self.text(id).trim_end().len();
        let gap = if long > 0 { GAP } else { "" };
        let count = self.range(id).len();
        let mut is_first = true;
        let range = self.range(next);
        let mut moved: Vec<Arc<Piece>> = self.pieces.drain(range).collect();
        for piece in &mut moved {
            let piece = Arc::make_mut(piece);
            piece.chapter = id;
            if !piece.is_out && std::mem::take(&mut is_first) {
                gap.clone_into(&mut piece.gap);
            }
        }
        let end = match self.range(id) {
            own if own.is_empty() => self.pieces.len(),
            own => own.end,
        };
        self.pieces.splice(end..end, moved);
        let gone = self.chapters.remove(place + 1);
        if let Some(chapter) = self.chapter_mut(id) {
            chapter.tail = gone.tail;
        }
        for remark in self.remarks.iter_mut().filter(|own| own.chapter == next) {
            remark.chapter = id;
            remark.from += long + gap.len();
            remark.until += long + gap.len();
        }
        self.join_pads(next, id, long + gap.len());
        self.link_points(next, id);
        if self.now == next {
            self.now = id;
        }
        self.cut_sums(id, count);
        self.settle_parts();
        true
    }

    fn settle_parts(&mut self) {
        self.kept.clear();
        self.arrange();
        self.find_remarks();
        self.find_pads();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::book::By;

    const TEXT: &str = "Jem waits. It rains.\n\nMara *opens*.\n\n***\n\nLater.";

    fn book() -> (Book, u32) {
        let mut book = Book::new("a");
        let id = book.new_chapter("One");
        book.rewrite(id, "Jem waits. It rains.");
        book.add(By::Mate, "Mara *opens*.", Vec::new());
        book.add(By::Writer, "***\n\nLater.", Vec::new());
        assert_eq!(book.text(id), TEXT);
        (book, id)
    }

    #[test]
    fn a_chapter_is_split_anywhere_and_joined_again() {
        for at in 0..=TEXT.len() {
            let (mut book, id) = book();
            let new = book.split_chapter(id, at).unwrap();
            let (left, right) = (book.text(id), book.text(new));
            assert_eq!(left.trim(), TEXT[..at].trim(), "{at}");
            assert_eq!(right.trim(), TEXT[at..].trim(), "{at}");
            assert_eq!(book.chapters[1].id, new);
            let joined = |text: &str| text.split_whitespace().collect::<String>();
            assert!(book.join_chapter(id));
            assert_eq!(joined(&book.text(id)), joined(TEXT), "{at}");
            assert_eq!(book.chapters.len(), 1);
        }
    }

    #[test]
    fn the_writer_of_a_part_and_its_remark_stay_with_it() {
        let (mut book, id) = book();
        let at = TEXT.find("Mara").unwrap();
        let mark = book.remark(id, at, at + 4, "who?").unwrap();
        let new = book.split_chapter(id, at).unwrap();
        let by: Vec<By> = book.pieces.iter().map(|piece| piece.by).collect();
        assert!(by.contains(&By::Mate));
        let own = |book: &Book| {
            let remark = book.remarks.iter().find(|own| own.id == mark).unwrap();
            let text = book.text(remark.chapter);
            (remark.chapter, text[remark.from..remark.until].to_owned())
        };
        assert_eq!(own(&book), (new, "Mara".to_owned()));
        book.join_chapter(id);
        assert_eq!(own(&book), (id, "Mara".to_owned()));
        assert!(!book.join_chapter(id));
        assert_eq!(book.split_chapter(99, 0), None);
    }
}
