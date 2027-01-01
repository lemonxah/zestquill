use crate::book::Book;
use crate::files::Loose;
use crate::pads::MOST;
use crate::pins::{Pin, is_blank, paragraphs, quote};
use serde::{Deserialize, Serialize};
use std::ops::Range;
use std::sync::Arc;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Passage {
    pub pad: u32,
    pub first: Pin,
    pub last: Pin,
    pub text: Arc<str>,
    #[serde(flatten)]
    pub more: Loose,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Taken {
    pub passages: Vec<Passage>,
    #[serde(flatten)]
    pub more: Loose,
}

impl Passage {
    pub fn quote(&self) -> String {
        quote(&self.text)
    }

    pub(crate) fn pins(&mut self) -> [&mut Pin; 2] {
        [&mut self.first, &mut self.last]
    }

    pub(crate) fn is_in_one_chapter(&self) -> bool {
        self.first.chapter == self.last.chapter
    }
}

fn trimmed(text: &str, range: Range<usize>) -> Range<usize> {
    let own = &text[range.clone()];
    let from = range.start + own.len() - own.trim_start().len();
    from..from + own.trim().len()
}

impl Book {
    pub fn whole_paragraphs(&self, chapter: u32, range: &Range<usize>) -> Option<Range<usize>> {
        self.chapter(chapter)?;
        let text = self.text(chapter);
        let is_touched = |own: &Range<usize>| {
            if range.is_empty() {
                own.start <= range.start && own.end >= range.start
            } else {
                own.start < range.end && own.end > range.start
            }
        };
        let own = paragraphs(&text).filter(|own| is_touched(own) && !is_blank(&text, own));
        let own: Vec<Range<usize>> = own.collect();
        let (first, last) = (own.first()?, own.last()?);
        Some(first.start..last.end)
    }

    pub fn turn_range(&self, id: u32) -> Option<(u32, Range<usize>)> {
        let chapter = self.pieces.get(self.place_of(id)?)?.chapter;
        let mut seams = self.seams(chapter).into_iter();
        let (range, ..) = seams.find(|(_, own, _)| *own == id)?;
        Some((chapter, range))
    }

    pub fn passage_range(&self, pad: u32) -> Option<(u32, Range<usize>)> {
        let own = self.pad(pad)?.passage.as_ref()?;
        let from = self.spot(&own.first)?;
        let until = self.spot(&own.last)?.max(from);
        let text = self.text(own.first.chapter);
        Some((own.first.chapter, trimmed(&text, from..until)))
    }

    pub fn passage_now(&self, pad: u32) -> Option<String> {
        let (chapter, range) = self.passage_range(pad)?;
        Some(self.text(chapter)[range].to_owned())
    }

    pub fn is_passage_changed(&self, pad: u32) -> bool {
        let taken = self.pad(pad).and_then(|own| own.passage.as_ref());
        let now = self.passage_now(pad);
        taken.is_some_and(|own| now.as_deref() != Some(own.text.as_ref()))
    }

    fn passage(&self, pad: u32, chapter: u32, range: &Range<usize>) -> Option<Passage> {
        Some(Passage {
            pad,
            first: self.pin(chapter, range.start, false)?,
            last: self.pin(chapter, range.end, true)?,
            text: self.text(chapter)[range.clone()].into(),
            more: Loose::new(),
        })
    }

    pub fn pad_of(&self, chapter: u32, range: &Range<usize>) -> Option<u32> {
        let whole = (chapter, self.whole_paragraphs(chapter, range)?);
        let mut pads = self.pads.iter().rev();
        let same = pads.find(|pad| self.passage_range(pad.id).as_ref() == Some(&whole));
        same.map(|pad| pad.id)
    }

    pub fn take_passage(&mut self, chapter: u32, range: &Range<usize>, now: u64) -> Option<u32> {
        let range = self.whole_paragraphs(chapter, range)?;
        let id = self.new_pad(self.pin(chapter, range.start, false), now)?;
        let passage = self.passage(id, chapter, &range)?;
        let pad = self.pad_mut(id)?;
        pad.text = passage.text.to_string();
        pad.passage = Some(passage);
        Some(id)
    }

    fn know_passage(&mut self, pad: u32, chapter: u32, range: &Range<usize>) -> Option<Pin> {
        let new = self.passage(pad, chapter, range)?;
        let first = new.first.clone();
        let pad = self.pad_mut(pad)?;
        let more = pad.passage.take().map(|own| own.more).unwrap_or_default();
        pad.passage = Some(Passage { more, ..new });
        (pad.pin, pad.is_moved) = (Some(first.clone()), false);
        Some(first)
    }

    pub fn put_back(&mut self, pad: u32) -> Option<Pin> {
        let (chapter, range) = self.passage_range(pad)?;
        let own = self.pad(pad)?;
        let text = own.text.trim().to_owned();
        if text.is_empty() {
            return None;
        }
        let from = if range.is_empty() {
            let first = own.passage.as_ref()?.first.clone();
            let end = self.put_at(Some(&first), &text)?;
            self.spot(&end)?.checked_sub(text.len())?
        } else {
            let old = self.text(chapter);
            let new = [&old[..range.start], &text, &old[range.end..]].concat();
            self.rewrite(chapter, &new);
            range.start
        };
        let pin = self.know_passage(pad, chapter, &(from..from + text.len()))?;
        self.pad_mut(pad)?.is_used = true;
        Some(pin)
    }

    pub fn know_passage_again(&mut self, pad: u32) {
        if let Some((chapter, range)) = self.passage_range(pad).filter(|own| !own.1.is_empty()) {
            self.know_passage(pad, chapter, &range);
        }
    }

    pub(crate) fn all_taken(&self) -> Taken {
        let passages = self.pads.iter().filter_map(|pad| {
            pad.passage
                .clone()
                .map(|own| Passage { pad: pad.id, ..own })
        });
        Taken {
            passages: passages.collect(),
            more: self.taken.clone(),
        }
    }

    pub(crate) fn take_taken(&mut self, taken: Taken) {
        self.taken = taken.more;
        for passage in taken.passages.into_iter().take(MOST) {
            if let Some(pad) = self.pad_mut(passage.pad) {
                pad.passage = Some(passage);
            }
        }
    }
}

impl Taken {
    pub fn is_empty(&self) -> bool {
        self.passages.is_empty() && self.more.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::By;
    use crate::steps::Steps;

    const TEXT: &str = "Rain fell.\n\nMara opens.\n\nShe looks out.\n\nNobody asked.";
    const OWN: &str = "Mara opens.\n\nShe looks out.";

    fn over(text: &str, words: &str) -> Range<usize> {
        let from = text.find(words).unwrap();
        from..from + words.len()
    }

    fn book() -> (Book, u32, u32) {
        let mut book = Book::new("a");
        let id = book.new_chapter("One");
        book.rewrite(id, TEXT);
        let range = over(TEXT, "opens.\n\nShe");
        let pad = book.take_passage(id, &range, 5).unwrap();
        (book, id, pad)
    }

    fn change(book: &mut Book, chapter: u32, old: &str, new: &str) {
        let text = book.text(chapter);
        assert!(text.contains(old), "{text}");
        book.rewrite(chapter, &text.replacen(old, new, 1));
    }

    fn write(book: &mut Book, pad: u32, text: &str) {
        book.pad_mut(pad).unwrap().text = text.into();
    }

    #[test]
    fn the_paragraphs_of_a_selection_go_to_a_pad_and_stay_in_the_book() {
        let (mut book, id, pad) = book();
        let own = book.pad(pad).unwrap();
        assert_eq!((own.text.as_str(), book.text(id).as_str()), (OWN, TEXT));
        let pin = own.pin.as_ref().unwrap();
        assert_eq!((pin.words.as_str(), pin.is_after), ("Mara opens.", false));
        assert!(!book.is_passage_changed(pad));
        assert_eq!(book.pad_of(id, &over(TEXT, OWN)), Some(pad));
        assert_eq!(book.pad_of(id, &over(TEXT, "Mara")), None);
        let at = TEXT.len();
        let last = book.take_passage(id, &(at..at), 6).unwrap();
        assert_eq!(book.pad(last).unwrap().text, "Nobody asked.");
        let gap = TEXT.find("\n\n").unwrap();
        let none = book.take_passage(id, &(gap + 1..gap + 1), 7);
        assert_eq!((none, book.pads.len()), (None, 2));
        assert!(book.take_passage(99, &(0..1), 7).is_none());
    }

    #[test]
    fn a_passage_goes_back_where_it_came_from() {
        let (mut book, id, pad) = book();
        let mut steps = Steps::default();
        change(
            &mut book,
            id,
            "Rain fell.",
            "Heavy rain fell.\n\nIt is late.",
        );
        write(
            &mut book,
            pad,
            "\nMara waits.\n\nThen she opens.\n\nIt snows.\n",
        );
        steps.note(&book);
        let pin = book.put_back(pad).unwrap();
        let new = "Heavy rain fell.\n\nIt is late.\n\nMara waits.\n\nThen she opens.\n\n\
                   It snows.\n\nNobody asked.";
        assert_eq!(book.text(id), new);
        assert_eq!((pin.words.as_str(), pin.is_after), ("Mara waits.", false));
        assert!(book.pad(pad).unwrap().is_used && !book.is_passage_changed(pad));
        write(&mut book, pad, "Nothing.");
        book.put_back(pad).unwrap();
        assert!(
            book.text(id)
                .ends_with("It is late.\n\nNothing.\n\nNobody asked.")
        );
        steps.back(&mut book);
        assert!(book.text(id).contains(OWN) && !book.is_passage_changed(pad));
        assert!(!book.pad(pad).unwrap().is_used);
        assert_eq!(book.passage_now(pad).as_deref(), Some(OWN));
        write(&mut book, pad, " \n");
        assert!(book.put_back(pad).is_none());
    }

    #[test]
    fn a_change_of_the_passage_in_the_book_is_seen() {
        let after = |old: &str, new: &str| {
            let (mut book, id, pad) = book();
            change(&mut book, id, old, new);
            let is_changed = book.is_passage_changed(pad);
            (book.passage_now(pad).unwrap(), is_changed)
        };
        let same = (OWN.to_owned(), false);
        assert_eq!(after("fell.", "fell.\n\nIt is late."), same);
        assert_eq!(after("Nobody", "It snows.\n\nNobody"), same);
        assert_eq!(after("out.", "out.\n\nIt snows."), same);
        assert_eq!(after("Nobody asked.", ""), same);
        let changed = |text: &str| (text.to_owned(), true);
        assert_eq!(
            after("looks out", "looks away"),
            changed("Mara opens.\n\nShe looks away.")
        );
        assert_eq!(
            after("She looks", "She waits.\n\nShe looks"),
            changed("Mara opens.\n\nShe waits.\n\nShe looks out.")
        );
        assert_eq!(
            after("She looks out", "She looks.\n\nOut"),
            changed("Mara opens.\n\nShe looks.\n\nOut.")
        );
        assert_eq!(after("Mara opens.\n\n", ""), changed("She looks out."));
        assert_eq!(after("\n\nShe looks out.", ""), changed("Mara opens."));
        assert_eq!(
            after("Rain fell.\n\nMara opens.\n\n", ""),
            changed("She looks out.")
        );
        assert_eq!(after(OWN, ""), changed(""));
        assert_eq!(after(TEXT, ""), changed(""));
    }

    #[test]
    fn a_passage_that_was_removed_comes_back_at_its_place() {
        for gone in ["\n\nMara opens.\n\nShe looks out.", TEXT] {
            let (mut book, id, pad) = book();
            change(&mut book, id, gone, "");
            write(&mut book, pad, "It snows.");
            book.put_back(pad).unwrap();
            assert_eq!(book.text(id), TEXT.replace(gone, "\n\nIt snows.").trim());
            assert_eq!(book.passage_now(pad).as_deref(), Some("It snows."));
        }
    }

    #[test]
    fn a_passage_follows_its_chapter() {
        let (mut book, id, pad) = book();
        let mut steps = Steps::default();
        let new = book.split_chapter(id, TEXT.find("Mara").unwrap()).unwrap();
        assert_eq!(book.passage_range(pad).unwrap().0, new);
        assert!(!book.is_passage_changed(pad));
        book.join_chapter(id);
        assert_eq!(book.passage_range(pad), Some((id, over(TEXT, OWN))));
        steps.note(&book);
        book.split_chapter(id, TEXT.find("She").unwrap()).unwrap();
        assert!(book.pad(pad).unwrap().passage.is_none());
        steps.back(&mut book);
        assert!(!book.is_passage_changed(pad) && book.passage_now(pad).is_some());
        let other = book.new_chapter("Two");
        steps.note(&book);
        book.remove_chapter(id);
        assert!(book.pad(pad).unwrap().passage.is_none());
        assert_eq!(book.pad(pad).unwrap().text, OWN);
        steps.back(&mut book);
        book.remove_chapter(other);
        assert_eq!(book.passage_now(pad).as_deref(), Some(OWN));
    }

    #[test]
    fn a_turn_goes_to_a_pad_and_stays_the_same_turn() {
        let mut book = Book::new("a");
        let id = book.new_chapter("One");
        book.now = id;
        for (by, text) in [
            (By::Writer, "Jem knocks.\n\nTwice."),
            (By::Mate, "Mara opens."),
            (By::Writer, "It rains."),
        ] {
            book.add(by, text, Vec::new());
        }
        let turn = book.pieces[1].id;
        let (chapter, range) = book.turn_range(turn).unwrap();
        let pad = book.take_passage(chapter, &range, 5).unwrap();
        write(&mut book, pad, "Nobody opens.\n\nNobody at all.");
        book.put_back(pad).unwrap();
        let all: Vec<(u32, By, &str)> = book.pieces[1..]
            .iter()
            .map(|own| (own.id, own.by, own.text.as_str()))
            .collect();
        assert_eq!(all[0], (turn, By::Mate, "Nobody opens.\n\nNobody at all."));
        assert_eq!(all[1].2, "It rains.");
        assert!(book.turn_range(77).is_none());
    }
}
