mod edit;
mod walk;

use crate::book::Book;
use crate::mark::{Shown, is_break};
use crate::words::count;
pub use edit::{Change, Edit, Pick, pasted};
use std::ops::Range;
pub use walk::Step;

pub const GAP: &str = "\n\n";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Place {
    pub sheet: usize,
    pub at: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Spot {
    pub sheet: usize,
    pub para: usize,
    pub shown: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Para {
    pub from: usize,
    pub source: String,
    pub shown: Shown,
    pub is_break: bool,
    pub key: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sheet {
    pub id: u32,
    pub paras: Vec<Para>,
}

#[derive(Clone, Debug, Default)]
pub struct Pages {
    pub sheets: Vec<Sheet>,
    next: u64,
}

impl Para {
    fn new(from: usize, source: &str, is_title: bool, key: u64) -> Self {
        let shown = if is_title {
            Shown::plain(source)
        } else {
            Shown::of(source)
        };
        Self {
            from,
            source: source.to_owned(),
            shown,
            is_break: !is_title && is_break(source),
            key,
        }
    }

    pub fn end(&self) -> usize {
        self.from + self.source.len()
    }
}

impl Sheet {
    pub fn text(&self) -> String {
        let sources: Vec<&str> = self.paras.iter().map(|para| para.source.as_str()).collect();
        sources.join(GAP)
    }

    fn written(&self) -> String {
        self.text().split_off(self.body().min(self.end()))
    }

    pub fn title(&self) -> &str {
        self.paras.first().map_or("", |para| &para.source)
    }

    pub fn body(&self) -> usize {
        self.title().len() + GAP.len()
    }

    pub fn end(&self) -> usize {
        self.paras.last().map_or(0, Para::end)
    }

    fn is_same(&self, title: &str, body: &str) -> bool {
        let mut rest = body;
        let mut paras = self.paras.iter();
        if paras.next().is_none_or(|para| para.source != title) {
            return false;
        }
        for (place, para) in paras.enumerate() {
            if place > 0 {
                let Some(next) = rest.strip_prefix(GAP) else {
                    return false;
                };
                rest = next;
            }
            let Some(next) = rest.strip_prefix(para.source.as_str()) else {
                return false;
            };
            rest = next;
        }
        rest.is_empty()
    }
}

fn common(one: impl Iterator<Item = u8>, two: impl Iterator<Item = u8>) -> usize {
    one.zip(two).take_while(|(one, two)| one == two).count()
}

fn end_of_change(old: &str, new: &str) -> Option<usize> {
    if old == new {
        return None;
    }
    let first = common(old.bytes(), new.bytes());
    let least = common(old.bytes().rev(), new.bytes().rev());
    let least = new.len() - least;
    let (old, rest) = (&old.as_bytes()[first..], &new.as_bytes()[first..]);
    let most = new.len() - common(old.iter().rev().copied(), rest.iter().rev().copied());
    let is_word = |at: usize| {
        let is_letter = |letter: Option<char>| letter.is_some_and(char::is_alphanumeric);
        is_letter(new[..at].chars().next_back()) && is_letter(new[at..].chars().next())
    };
    let places = (least..=most).rev().filter(|at| new.is_char_boundary(*at));
    let mut words = places.clone().filter(|at| !is_word(*at));
    let end = (most..=new.len()).find(|at| new.is_char_boundary(*at));
    words.next().or(places.clone().next()).or(end)
}

impl Pages {
    pub fn of(book: &Book) -> Self {
        let mut pages = Self::default();
        pages.sync(book);
        pages
    }

    fn sheet(&mut self, old: Option<Sheet>, id: u32, title: &str, body: &str) -> Sheet {
        let old = old.unwrap_or_default();
        if !old.paras.is_empty() && old.is_same(title, body) {
            return old;
        }
        let sources: Vec<&str> = std::iter::once(title).chain(body.split(GAP)).collect();
        let is_same = |(para, source): &(&Para, &&str)| para.source == **source;
        let first = old.paras.iter().zip(&sources).take_while(is_same).count();
        let ends = old.paras[first..]
            .iter()
            .rev()
            .zip(sources[first..].iter().rev());
        let last = ends.take_while(is_same).count();
        let mut known: Vec<Option<Para>> = old.paras.into_iter().map(Some).collect();
        let (many, most) = (known.len(), sources.len());
        let mut from = 0;
        let mut paras = Vec::with_capacity(most);
        for (place, source) in sources.into_iter().enumerate() {
            let same = match place {
                _ if place < first => Some(place),
                _ if place + last >= most => Some(many + place - most),
                _ => None,
            };
            let same = same.filter(|same| (*same == 0) == (place == 0));
            let para = match same.and_then(|place| known[place].take()) {
                Some(para) => Para { from, ..para },
                None => {
                    self.next += 1;
                    Para::new(from, source, place == 0, self.next)
                }
            };
            from += source.len() + GAP.len();
            paras.push(para);
        }
        Sheet { id, paras }
    }

    pub fn sync(&mut self, book: &Book) {
        let mut old = std::mem::take(&mut self.sheets);
        for chapter in &book.chapters {
            let known = old.iter().position(|sheet| sheet.id == chapter.id);
            let known = known.map(|place| old.swap_remove(place));
            let body = book.text(chapter.id);
            let sheet = self.sheet(known, chapter.id, &chapter.title, &body);
            self.sheets.push(sheet);
        }
    }

    pub fn end_of_change(&self, old: &[Sheet]) -> Option<Place> {
        let places = self.sheets.iter().enumerate();
        let mut places = places.filter_map(|(sheet, own)| {
            let old = old.iter().find(|old| old.id == own.id);
            let at = match old {
                Some(old) => end_of_change(&old.written(), &own.written())?,
                None => 0,
            };
            let at = own.body() + at;
            Some(Place { sheet, at })
        });
        places.next()
    }

    pub fn is_empty(&self) -> bool {
        self.sheets.is_empty()
    }

    pub fn order(&self, id: u32) -> Option<usize> {
        self.sheets.iter().position(|sheet| sheet.id == id)
    }

    pub fn para(&self, sheet: usize, para: usize) -> Option<&Para> {
        self.sheets.get(sheet)?.paras.get(para)
    }

    pub fn clamp(&self, place: Place) -> Place {
        let Some(last) = self.sheets.len().checked_sub(1) else {
            return Place::default();
        };
        let sheet = place.sheet.min(last);
        let at = if place.sheet > last {
            usize::MAX
        } else {
            place.at
        };
        let own = &self.sheets[sheet];
        let para = own.paras.iter().rfind(|para| para.from <= at);
        let Some(para) = para.or(own.paras.first()) else {
            return Place { sheet, at: 0 };
        };
        let mut inside = at.saturating_sub(para.from).min(para.source.len());
        while !para.source.is_char_boundary(inside) {
            inside -= 1;
        }
        let at = para.from + inside;
        Place { sheet, at }
    }

    pub fn spot(&self, place: Place) -> Spot {
        let place = self.clamp(place);
        let Some(sheet) = self.sheets.get(place.sheet) else {
            return Spot::default();
        };
        let para = sheet.paras.iter().rposition(|para| para.from <= place.at);
        let para = para.unwrap_or(0);
        let own = &sheet.paras[para];
        Spot {
            sheet: place.sheet,
            para,
            shown: own.shown.place(place.at - own.from),
        }
    }

    pub fn place(&self, spot: Spot) -> Place {
        let Some(para) = self.para(spot.sheet, spot.para) else {
            return self.clamp(Place {
                sheet: spot.sheet,
                at: usize::MAX,
            });
        };
        let shown = spot.shown.min(para.shown.text.len());
        Place {
            sheet: spot.sheet,
            at: para.from + para.shown.source(shown),
        }
    }

    pub fn parts(&self, from: Place, until: Place) -> Vec<(usize, usize, Range<usize>)> {
        let (from, until) = (self.spot(from.min(until)), self.spot(from.max(until)));
        let mut parts = Vec::new();
        let sheets = self.sheets.iter().enumerate();
        for (sheet, own) in sheets.take(until.sheet + 1).skip(from.sheet) {
            for (para, own) in own.paras.iter().enumerate() {
                let is_before = (sheet, para) < (from.sheet, from.para);
                if is_before || (sheet, para) > (until.sheet, until.para) {
                    continue;
                }
                let is_first = (sheet, para) == (from.sheet, from.para);
                let is_last = (sheet, para) == (until.sheet, until.para);
                let start = if is_first { from.shown } else { 0 };
                let end = if is_last {
                    until.shown
                } else {
                    own.shown.text.len()
                };
                parts.push((sheet, para, start..end));
            }
        }
        parts
    }

    fn joined(
        &self,
        from: Place,
        until: Place,
        part: impl Fn(&Para, Range<usize>) -> String,
    ) -> String {
        let parts = self.parts(from, until).into_iter();
        let parts = parts.filter_map(|(sheet, para, range)| {
            let own = &self.sheets[sheet].paras[para];
            let is_unnamed = para == 0 && own.source.is_empty();
            (!is_unnamed).then(|| part(own, range))
        });
        parts.collect::<Vec<_>>().join(GAP)
    }

    pub fn copied(&self, from: Place, until: Place) -> String {
        self.joined(from, until, |para, range| para.shown.text[range].to_owned())
    }

    pub fn copied_marks(&self, from: Place, until: Place) -> String {
        self.joined(from, until, |para, range| {
            if para.shown.is_plain() {
                para.shown.text[range].to_owned()
            } else {
                crate::mark::written(&para.shown.part(range))
            }
        })
    }

    pub fn count(&self, from: Place, until: Place) -> usize {
        let parts = self.parts(from, until).into_iter();
        let text = parts
            .map(|(sheet, para, range)| count(&self.sheets[sheet].paras[para].shown.text[range]));
        text.sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_changed_paragraph_is_the_only_new_one() {
        let mut book = edit::tests::book();
        let mut pages = Pages::of(&book);
        let keys = |pages: &Pages| -> Vec<u64> {
            pages.sheets[0].paras.iter().map(|para| para.key).collect()
        };
        let before = keys(&pages);
        assert_eq!(before.len(), 4);
        let id = book.chapters[0].id;
        let text = book.text(id).replace("Mara", "Tobin");
        book.rewrite(id, &text);
        pages.sync(&book);
        let after = keys(&pages);
        assert_eq!(
            (after[0], after[1], after[3]),
            (before[0], before[1], before[3])
        );
        assert_ne!(after[2], before[2]);
        assert_eq!(pages.sheets[0].text(), format!("The Inn\n\n{text}"));
        let last = pages.sheets[0].paras.last().unwrap();
        assert_eq!(last.end(), pages.sheets[0].end());
    }

    #[test]
    fn the_end_of_a_change_is_found_in_the_new_text() {
        assert_eq!(end_of_change("one two", "one two"), None);
        assert_eq!(end_of_change("one three", "one two three"), Some(8));
        assert_eq!(end_of_change("one two three", "one three"), Some(4));
        assert_eq!(end_of_change("\u{e4}", "\u{f6}"), Some(2));
        assert_eq!(end_of_change("\u{e4}", "\u{103}"), Some(2));
        assert_eq!(end_of_change("aaa", "aaaa"), Some(4));
        let mut book = edit::tests::book();
        let old = Pages::of(&book).sheets;
        let id = book.chapters[1].id;
        book.rewrite(id, "New");
        let pages = Pages::of(&book);
        let sheet = &pages.sheets[1];
        let wanted = Place {
            sheet: 1,
            at: sheet.end(),
        };
        assert_eq!(pages.end_of_change(&old), Some(wanted));
        assert_eq!(pages.end_of_change(&pages.sheets), None);
        let old = pages.sheets;
        book.set_title(id, "Another name");
        assert_eq!(Pages::of(&book).end_of_change(&old), None);
    }

    #[test]
    fn a_place_becomes_a_spot_and_back() {
        let pages = Pages::of(&edit::tests::book());
        for (sheet, own) in pages.sheets.iter().enumerate() {
            for at in 0..own.end() + 3 {
                let spot = pages.spot(Place { sheet, at });
                let place = pages.place(spot);
                assert_eq!(pages.spot(place), spot);
            }
        }
        let end = pages.clamp(Place { sheet: 9, at: 0 });
        assert_eq!((end.sheet, end.at), (1, pages.sheets[1].end()));
        assert_eq!(
            Pages::default().spot(Place { sheet: 3, at: 9 }),
            Spot::default()
        );
    }

    #[test]
    fn a_selection_over_chapters_is_copied_with_its_paragraphs() {
        let pages = Pages::of(&edit::tests::book());
        let from = Place { sheet: 0, at: 4 };
        let until = pages.place(Spot {
            sheet: 1,
            para: 1,
            shown: 9,
        });
        let wanted = "Inn\n\nJem opens the door.\n\nMara looks up.\n\n***\n\nRain\n\nIt rains.";
        assert_eq!(pages.copied(from, until), wanted);
        assert_eq!(pages.copied(until, from), wanted);
        assert!(pages.copied_marks(from, until).contains("Mara *looks* up."));
        assert_eq!(pages.count(from, until), 11);
    }
}
