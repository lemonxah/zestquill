use crate::book::{Book, Owner, Piece};
use crate::mark::is_break;
use crate::pins::{Pin, paragraphs};
use crate::splice::difference;
use std::sync::Arc;

const GAP: &str = "\n\n";
const AHEAD: usize = 120;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Spot {
    pub pin: Pin,
    pub pad: Option<u32>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Held {
    pieces: Vec<Arc<Piece>>,
    tail: String,
    text: String,
    whole: Option<Arc<Piece>>,
    last: Option<u32>,
    count: usize,
    is_first: bool,
}

pub struct Here<'a> {
    pub before: &'a [Arc<Piece>],
    pub part: &'a str,
    pub next: String,
}

fn is_blank(text: &str) -> bool {
    text.trim().is_empty()
}

fn first_paragraph(pieces: &[Arc<Piece>], from: usize) -> String {
    let mut text = String::new();
    for (place, piece) in pieces.iter().filter(|piece| !piece.is_out).enumerate() {
        let own = if place == 0 {
            piece.text[from..].trim_start()
        } else {
            text.push_str(&piece.gap);
            &piece.text
        };
        text.push_str(own);
        if text.contains(GAP) {
            break;
        }
    }
    let own = paragraphs(&text).next().map(|own| text[own].trim());
    own.filter(|own| !is_break(own)).unwrap_or("").to_owned()
}

fn brief(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    match words.get(..AHEAD) {
        Some(first) if words.len() > AHEAD => format!("{}\u{2026}", first.join(" ")),
        _ => words.join(" "),
    }
}

fn halves(whole: &Piece, at: usize, id: u32) -> (Piece, Piece) {
    let (left, right) = whole.text.split_at(at);
    let (left, right) = (left.trim_end(), right.trim_start());
    let gap = &whole.text[left.len()..whole.text.len() - right.len()];
    let half = |text: &str| Piece {
        text: text.to_owned(),
        takes: Vec::new(),
        take: 0,
        speakers: Vec::new(),
        happened: String::new(),
        now: Vec::new(),
        is_checked: false,
        is_asking: false,
        is_read: true,
        is_heard: true,
        ..whole.clone()
    };
    let next = Piece {
        id,
        gap: gap.to_owned(),
        wishes: Vec::new(),
        ..half(right)
    };
    (half(left), next)
}

fn read_again(piece: &mut Arc<Piece>) {
    let piece = Arc::make_mut(piece);
    (piece.is_read, piece.is_passed, piece.is_heard) = (false, false, false);
}

impl Book {
    pub(crate) fn cut_at(&self, chapter: u32, at: usize) -> (usize, usize) {
        let mut start = 0;
        for place in self.range(chapter) {
            let piece = &self.pieces[place];
            if piece.is_out {
                continue;
            }
            let from = start + piece.gap.len();
            let end = from + piece.text.len();
            let inside = at.clamp(from, end) - from;
            if is_blank(&piece.text[..inside]) {
                return (place, 0);
            }
            if !is_blank(&piece.text[inside..]) {
                return (place, inside);
            }
            start = end;
        }
        (self.range(chapter).end, 0)
    }

    fn cut_here(&self) -> Option<(usize, usize)> {
        let spot = self.play.as_ref()?;
        let at = self.spot(&spot.pin)?;
        Some(self.cut_at(self.now, at))
    }

    pub fn here(&self) -> Here<'_> {
        let range = self.range(self.now);
        let Some((place, inside)) = self.cut_here() else {
            return Here {
                before: &self.pieces[range],
                part: "",
                next: String::new(),
            };
        };
        let part = self.pieces.get(place).filter(|_| inside > 0);
        Here {
            before: &self.pieces[range.start..place],
            part: part.map_or("", |piece| piece.text[..inside].trim_end()),
            next: first_paragraph(&self.pieces[place..range.end], inside),
        }
    }

    pub fn is_inside(&self) -> bool {
        let end = self.range(self.now).end;
        self.cut_here().is_some_and(|(place, _)| place < end)
    }

    pub fn last_here(&self) -> Option<(u32, usize)> {
        let range = self.range(self.now);
        let (place, inside) = self.cut_here().unwrap_or((range.end, 0));
        if inside > 0 {
            return Some((self.pieces[place].id, inside));
        }
        let own = self.pieces[range.start..place].last();
        own.map(|piece| (piece.id, 0))
    }

    pub fn follows(&self) -> Option<String> {
        let held = self.held.as_ref()?;
        let next = brief(&first_paragraph(&held.pieces, 0));
        Some(next).filter(|next| !next.is_empty())
    }

    pub(crate) fn later(&self) -> &[Arc<Piece>] {
        self.held.as_ref().map_or(&[], |held| &held.pieces)
    }

    pub fn play_at(&mut self, pin: &Pin, pad: Option<u32>) -> bool {
        if self.chapter(pin.chapter).is_none() {
            return false;
        }
        self.go_to(pin.chapter);
        self.play = Some(Spot {
            pin: pin.clone(),
            pad,
        });
        if pad.is_none() && !self.is_inside() {
            self.play = None;
        }
        self.kept.clear();
        self.meet_here();
        self.stage.place.clear();
        true
    }

    pub(crate) fn meet_here(&mut self) {
        let end = self.pieces.len();
        let (place, inside) = self.cut_here().unwrap_or((end, 0));
        let until = place + usize::from(inside > 0);
        let now = self.order(self.now);
        let known = self.pieces[..until].iter();
        let known = known.filter(|piece| !piece.here.is_empty());
        let known = known.filter(|piece| self.order(piece.chapter) <= now);
        let last = known.max_by_key(|piece| self.order(piece.chapter));
        if let Some(here) = last.map(|piece| piece.here.clone()) {
            for card in &mut self.stage.cast {
                card.is_here = card.owner == Owner::Writer || here.contains(&card.name);
            }
        }
    }

    pub fn hold(&mut self) {
        let Some((place, inside)) = self.cut_here().filter(|_| self.held.is_none()) else {
            return;
        };
        let start = self.range(self.now).start;
        let mut held = Held {
            text: self.text(self.now),
            ..Held::default()
        };
        held.pieces = self.pieces.split_off(place);
        if inside > 0 {
            let id = self.next_id();
            let whole = held.pieces.remove(0);
            let (left, right) = halves(&whole, inside, id);
            self.pieces.push(Arc::new(left));
            held.pieces.insert(0, Arc::new(right));
            held.whole = Some(whole);
        }
        if !held.pieces.is_empty()
            && let Some(chapter) = self.chapter_mut(self.now)
        {
            held.tail = chapter.take_tail();
        }
        let own = &self.pieces[start.min(self.pieces.len())..];
        held.last = own.last().map(|piece| piece.id);
        held.count = own.len();
        held.is_first = own.iter().all(|piece| piece.is_out);
        self.held = Some(Box::new(held));
    }

    pub fn release(&mut self) {
        let Some(mut held) = self.held.take() else {
            return;
        };
        let range = self.range(self.now);
        let own = &self.pieces[range.clone()];
        let is_same = own.last().map(|piece| piece.id) == held.last;
        let is_first = own.iter().all(|piece| piece.is_out);
        if let Some(whole) = held.whole.take() {
            if is_same {
                self.pieces.pop();
                self.next -= u32::from(held.pieces[0].id == self.next);
                held.pieces[0] = whole;
            } else {
                let left = self.pieces.iter_mut().find(|piece| piece.id == whole.id);
                left.into_iter()
                    .chain(held.pieces.first_mut())
                    .for_each(read_again);
            }
        }
        let is_inside = !held.pieces.is_empty();
        let next = held.pieces.iter_mut().find(|piece| !piece.is_out);
        if let Some(next) = next.filter(|_| is_first != held.is_first) {
            let gap = if is_first { "" } else { GAP };
            Arc::make_mut(next).gap = gap.into();
        }
        self.pieces.append(&mut held.pieces);
        if is_inside && let Some(chapter) = self.chapter_mut(self.now) {
            chapter.tail = held.tail;
        }
        if is_same {
            return;
        }
        self.cut_sums(self.now, held.count.min(range.len()));
        let new = self.text(self.now);
        if let Some(cut) = difference(&held.text, &new) {
            self.carry_remarks(self.now, cut.from, cut.until, cut.new.len());
            self.carry_pads(self.now, &held.text, &new, &cut);
        }
        self.follow(range.start..range.end, is_first, is_inside);
    }

    fn follow(&mut self, before: std::ops::Range<usize>, is_first: bool, is_inside: bool) {
        let own = self.pieces[before].iter().filter(|piece| !piece.is_out);
        let end = own
            .map(|piece| piece.gap.len() + piece.text.len())
            .sum::<usize>();
        let pin = self.pin(self.now, end, !is_first);
        let Some((mut spot, pin)) = self.play.take().zip(pin) else {
            return;
        };
        if let Some(pad) = spot.pad.and_then(|id| self.pad_mut(id)) {
            (pad.is_used, pad.is_moved) = (true, false);
            pad.pin = Some(pin.clone());
        }
        spot.pin = pin;
        self.play = Some(spot).filter(|spot| is_inside || spot.pad.is_some());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::book::By;
    use crate::moment::Moment;
    use crate::samples;
    use crate::steps::Steps;

    const TEXT: &str = "Rain fell.\n\nMara opens.\n\nNobody asked.\n\n";

    fn book() -> (Book, u32) {
        let mut book = samples::book();
        let id = book.now;
        book.rewrite(id, TEXT);
        book.new_chapter("Two");
        book.add(By::Writer, "The bridge burns.", Vec::new());
        (book, id)
    }

    fn pinned(book: &mut Book, id: u32, words: &str, is_after: bool) {
        let at = book.text(id).find(words).unwrap();
        let pin = book.pin(id, at, is_after).unwrap();
        assert!(book.play_at(&pin, None));
    }

    fn turn(book: &mut Book, by: By, text: &str) {
        book.hold();
        book.add(by, text, Vec::new());
        book.release();
    }

    #[test]
    fn turns_go_in_at_the_place_one_after_the_other() {
        let new = "\"Who is it?\"\n\nNo answer.\n\nShe waits.";
        for (words, is_after, wanted) in [
            (
                "Mara",
                true,
                TEXT.replace("opens.", &format!("opens.\n\n{new}")),
            ),
            (
                "Nobody",
                false,
                TEXT.replace("Nobody", &format!("{new}\n\nNobody")),
            ),
            ("Rain", false, format!("{new}\n\n{TEXT}")),
        ] {
            let (mut book, id) = book();
            let later = book.text(book.now);
            pinned(&mut book, id, words, is_after);
            assert!(book.is_inside() && book.now == id);
            turn(&mut book, By::Writer, "\"Who is it?\"");
            turn(&mut book, By::Mate, "No answer.");
            turn(&mut book, By::Writer, "She waits.");
            assert_eq!(book.text(id), wanted);
            assert_eq!(book.play.as_ref().unwrap().pin.words, "She waits.");
            assert_eq!(book.text(book.chapters[1].id), later);
            assert!(book.is_inside());
        }
    }

    #[test]
    fn a_look_at_the_place_changes_nothing() {
        for words in ["Rain", "Mara", "Nobody"] {
            for is_after in [false, true] {
                let (mut book, id) = book();
                pinned(&mut book, id, words, is_after);
                let old = book.clone();
                book.hold();
                assert_eq!(book.play, old.play);
                book.release();
                assert_eq!(book, old, "{words} {is_after}");
            }
        }
    }

    #[test]
    fn nothing_behind_the_place_is_known_there() {
        let (mut book, id) = book();
        pinned(&mut book, id, "Mara", true);
        let here = book.here();
        assert_eq!(
            (here.part, here.next.as_str()),
            ("Rain fell.\n\nMara opens.", "Nobody asked.")
        );
        book.hold();
        assert_eq!(book.follows().as_deref(), Some("Nobody asked."));
        let then = book.at(Moment::end_of(id)).into_owned();
        assert_eq!(then.text(id).trim_end(), "Rain fell.\n\nMara opens.");
        assert_eq!((then.chapters.len(), then.pieces.len()), (1, 1));
        assert!(then.later().is_empty() && then.play.is_none());
        assert!(!format!("{then:?}").contains("Nobody") && !format!("{then:?}").contains("bridge"));
    }

    #[test]
    fn a_scene_break_is_nothing_to_lead_up_to() {
        let (mut book, id) = book();
        book.rewrite(id, "Rain fell.\n\n***\n\nMara opens.");
        pinned(&mut book, id, "Rain", true);
        book.hold();
        assert_eq!(book.follows(), None);
        book.release();
        assert!(book.is_inside());
        let long = "word ".repeat(300);
        book.rewrite(id, &format!("Rain fell.\n\n{}", long.trim_end()));
        pinned(&mut book, id, "Rain", true);
        book.hold();
        assert_eq!(book.follows().unwrap().split_whitespace().count(), AHEAD);
    }

    #[test]
    fn a_taken_back_turn_leaves_the_place_as_it_was() {
        let (mut book, id) = book();
        for (words, is_after) in [("Rain", false), ("Mara", true)] {
            pinned(&mut book, id, words, is_after);
            turn(&mut book, By::Writer, "She waits.");
            book.hold();
            assert_eq!(book.take_back().unwrap().text, "She waits.");
            book.release();
            assert_eq!(book.text(id), TEXT);
            assert!(book.is_inside());
        }
    }

    #[test]
    fn the_place_goes_along_with_the_text_the_chapters_and_the_steps() {
        let (mut book, id) = book();
        pinned(&mut book, id, "Nobody", false);
        let words = |book: &Book| book.play.as_ref().map(|own| own.pin.words.clone());
        book.rewrite(id, &TEXT.replace("Rain fell.", "It rains.\n\nIt pours."));
        assert_eq!(words(&book).as_deref(), Some("Nobody asked."));
        let mut steps = Steps::default();
        steps.note(&book);
        turn(&mut book, By::Writer, "She waits.");
        let told = book.text(id);
        assert_eq!(words(&book).as_deref(), Some("She waits."));
        assert!(steps.back(&mut book));
        assert_eq!(words(&book).as_deref(), Some("Nobody asked."));
        assert!(steps.ahead(&mut book));
        assert_eq!(
            (words(&book).as_deref(), book.text(id)),
            (Some("She waits."), told)
        );
        let at = book.text(id).find("Mara").unwrap();
        let new = book.split_chapter(id, at).unwrap();
        assert_eq!(
            (book.now, words(&book).as_deref()),
            (new, Some("She waits."))
        );
        assert!(book.join_chapter(id));
        assert_eq!(
            (book.now, words(&book).as_deref()),
            (id, Some("She waits."))
        );
        assert!(book.move_chapter(id, true) && book.is_inside());
        assert!(book.remove_chapter(id) && book.play.is_none());
    }

    #[test]
    fn a_pad_goes_along_with_the_play_and_the_others_stay() {
        let (mut book, id) = book();
        let pin = book.pin(id, TEXT.find("Mara").unwrap(), true);
        let ids = [0, 1].map(|_| book.new_pad(pin.clone(), 1).unwrap());
        assert!(book.play_at(&pin.unwrap(), Some(ids[0])));
        turn(&mut book, By::Writer, "She waits.");
        let words = |book: &Book, id: u32| book.pad(id).unwrap().pin.clone().unwrap().words;
        assert_eq!(
            (words(&book, ids[0]), words(&book, ids[1])),
            ("She waits.".into(), "Mara opens.".into())
        );
        assert!(book.pad(ids[0]).unwrap().is_used && !book.pad(ids[1]).unwrap().is_used);
        let end = book.pin_end(id).unwrap();
        assert!(book.play_at(&end, Some(ids[1])) && !book.is_inside());
        turn(&mut book, By::Mate, "The door closes.");
        assert_eq!(words(&book, ids[1]), "The door closes.");
        assert!(book.play_at(&end, None) && book.play.is_none());
    }

    #[test]
    fn those_who_are_there_are_the_ones_of_the_place() {
        let (mut book, id) = book();
        book.play_in(id);
        let place = book.pieces.len() - 1;
        book.piece_mut(place).unwrap().here = vec!["Jem".into(), "Tobin".into()];
        let at = TEXT.find("Nobody").unwrap();
        let end = book.pin(id, at, true).unwrap();
        book.add(By::Mate, "Tobin leaves.", Vec::new());
        book.piece_mut(place + 1).unwrap().here = vec!["Jem".into(), "Mara".into()];
        let here = |book: &Book| -> Vec<String> {
            book.stage.here().map(|card| card.name.clone()).collect()
        };
        assert!(book.play_at(&end, None));
        assert_eq!(here(&book), ["Jem", "Tobin"]);
        assert!(book.play_in(id));
        assert_eq!(here(&book), ["Jem", "Mara"]);
    }
}
