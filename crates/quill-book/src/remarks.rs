use crate::book::Book;
use crate::files::Loose;
use crate::pages::{Pages, Place};
use crate::words::cut;
use serde::{Deserialize, Serialize};

const MOST: usize = 50_000;
const LONG: usize = 4000;
const QUOTE: usize = 200;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Remark {
    pub id: u32,
    pub chapter: u32,
    pub from: usize,
    pub until: usize,
    pub quote: String,
    pub text: String,
    pub is_done: bool,
    #[serde(flatten)]
    pub more: Loose,
}

fn nearest(text: &str, quote: &str, wanted: usize) -> Option<usize> {
    if quote.is_empty() {
        return None;
    }
    let places = text.match_indices(quote).map(|(at, _)| at);
    places.min_by_key(|at| at.abs_diff(wanted))
}

impl Book {
    pub fn remark(&mut self, chapter: u32, from: usize, until: usize, text: &str) -> Option<u32> {
        let body = self.text(chapter);
        let quote = body.get(from..until).filter(|quote| !quote.is_empty())?;
        if self.remarks.len() >= MOST {
            return None;
        }
        let quote = cut(quote, QUOTE);
        let id = self.next_id();
        self.remarks.push(Remark {
            id,
            chapter,
            from,
            until,
            quote,
            text: cut(text, LONG),
            ..Remark::default()
        });
        Some(id)
    }

    pub fn change_remark(&mut self, id: u32, text: &str) {
        if let Some(remark) = self.remarks.iter_mut().find(|remark| remark.id == id) {
            remark.text = cut(text, LONG);
        }
    }

    pub fn drop_remark(&mut self, id: u32) {
        self.remarks.retain(|remark| remark.id != id);
    }

    pub(crate) fn carry_remarks(&mut self, chapter: u32, from: usize, until: usize, long: usize) {
        for remark in self
            .remarks
            .iter_mut()
            .filter(|remark| remark.chapter == chapter)
        {
            let moved = |at: usize, is_end: bool| {
                if at < from || at == from && is_end {
                    at
                } else if at >= until {
                    at - (until - from) + long
                } else if is_end {
                    from
                } else {
                    from + long
                }
            };
            let (start, end) = (moved(remark.from, false), moved(remark.until, true));
            (remark.from, remark.until) = (start, end.max(start));
        }
        self.remarks
            .retain(|remark| remark.chapter != chapter || remark.from < remark.until);
    }

    pub fn find_remarks(&mut self) {
        let mut remarks = std::mem::take(&mut self.remarks);
        remarks.truncate(MOST);
        remarks.retain_mut(|remark| {
            let text = self.text(remark.chapter);
            let own = text.get(remark.from..remark.until);
            if own.is_some_and(|own| !own.is_empty() && own.starts_with(&remark.quote)) {
                return true;
            }
            let Some(from) = nearest(&text, &remark.quote, remark.from) else {
                return false;
            };
            (remark.from, remark.until) = (from, from + remark.quote.len());
            true
        });
        self.remarks = remarks;
    }
}

impl Pages {
    pub fn place_in(&self, chapter: u32, at: usize) -> Option<Place> {
        let sheet = self.order(chapter)?;
        let at = self.sheets[sheet].body() + at;
        Some(self.clamp(Place { sheet, at }))
    }

    pub fn body_at(&self, place: Place) -> Option<(u32, usize)> {
        let sheet = self.sheets.get(place.sheet)?;
        Some((sheet.id, place.at.saturating_sub(sheet.body())))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn book() -> (Book, u32) {
        let mut book = Book::new("a");
        let id = book.new_chapter("One");
        book.rewrite(id, "Jem opens the door. Mara waits.");
        book.remark(id, 4, 9, "why now?");
        (book, id)
    }

    fn quoted(book: &Book) -> Option<String> {
        let own = book.remarks.first()?;
        Some(book.text(own.chapter)[own.from..own.until].to_owned())
    }

    #[test]
    fn a_remark_goes_along_with_its_words() {
        let (mut book, id) = book();
        assert_eq!(quoted(&book).unwrap(), "opens");
        book.rewrite(id, "Then Jem opens the door. Mara waits.");
        assert_eq!(quoted(&book).unwrap(), "opens");
        book.rewrite(id, "Then Jem opens a door. Mara waits.");
        assert_eq!(quoted(&book).unwrap(), "opens");
        book.rewrite(id, "Then Jem openly holds a door. Mara waits.");
        assert_eq!(quoted(&book).unwrap(), "openly holds");
        book.rewrite(id, "Mara waits.");
        assert!(book.remarks.is_empty());
    }

    #[test]
    fn a_remark_finds_its_words_after_a_change_from_outside() {
        let (mut book, id) = book();
        let known = book.remarks.clone();
        book.rewrite(id, "It is late and it rains when Jem opens the door.");
        book.remarks = known;
        book.find_remarks();
        assert_eq!(quoted(&book).unwrap(), "opens");
        book.remarks[0].quote = "nowhere".into();
        book.find_remarks();
        assert!(book.remarks.is_empty());
    }
}
