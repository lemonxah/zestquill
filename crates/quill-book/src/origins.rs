use crate::book::Book;
use crate::files::Loose;
use crate::links::Entry;
use crate::words::cut;
use serde::{Deserialize, Serialize};
use std::ops::Range;

const MOST: usize = 100_000;
const MOST_EACH: usize = 60;
const QUOTE: usize = 600;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Origin {
    #[serde(skip_serializing_if = "String::is_empty")]
    pub card: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub point: Option<u32>,
    pub page: u32,
    pub from: usize,
    pub quote: String,
    #[serde(flatten)]
    pub more: Loose,
}

impl Origin {
    fn is_of(&self, entry: &Entry) -> bool {
        match entry {
            Entry::Card(name) => !self.card.is_empty() && self.card == *name,
            Entry::Note(id) => self.note == Some(*id),
            Entry::Point(id) => self.point == Some(*id),
        }
    }
}

impl Book {
    pub fn add_origin(&mut self, entry: &Entry, page: u32, from: usize, quote: &str) {
        let own = Origin {
            page,
            from,
            quote: cut(quote, QUOTE),
            ..match entry {
                Entry::Card(name) => Origin {
                    card: name.clone(),
                    ..Origin::default()
                },
                Entry::Note(id) => Origin {
                    note: Some(*id),
                    ..Origin::default()
                },
                Entry::Point(id) => Origin {
                    point: Some(*id),
                    ..Origin::default()
                },
            }
        };
        let is_full = self.origins.len() >= MOST || self.origins_of(entry).count() >= MOST_EACH;
        if !is_full && !own.quote.trim().is_empty() && !self.origins.contains(&own) {
            self.origins.push(own);
        }
    }

    pub fn origins_of(&self, entry: &Entry) -> impl Iterator<Item = &Origin> {
        self.origins.iter().filter(move |own| own.is_of(entry))
    }

    pub fn origin_at(&self, origin: &Origin) -> Option<Range<usize>> {
        let page = self.notes.iter().find(|note| note.id == origin.page)?;
        let places = page.page.match_indices(&origin.quote).map(|(at, _)| at);
        let from = places.min_by_key(|at| at.abs_diff(origin.from))?;
        Some(from..from + origin.quote.len())
    }

    pub(crate) fn rename_origins(&mut self, old: &str, new: &str) {
        for own in self.origins.iter_mut().filter(|own| own.card == old) {
            new.clone_into(&mut own.card);
        }
    }

    pub(crate) fn check_origins(&mut self) {
        self.origins.truncate(MOST);
        for own in &mut self.origins {
            own.quote = cut(&own.quote, QUOTE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cast::{Card, Owner};
    use crate::notes::{Kind, Note};

    #[test]
    fn an_entry_knows_its_place_in_the_text() {
        let mut book = Book::new("a");
        book.stage.cast.push(Card::new("Ilse", Owner::Shared));
        let page = book.note(Note {
            page: "She draws. She limps. She draws.".into(),
            ..Note::new(Kind::Research, "Lore", "")
        });
        let ilse = Entry::Card("Ilse".into());
        book.add_origin(&ilse, page, 22, "She draws.");
        book.add_origin(&ilse, page, 22, "She draws.");
        book.add_origin(&ilse, page, 0, " ");
        let known: Vec<Origin> = book.origins_of(&ilse).cloned().collect();
        assert_eq!(known.len(), 1);
        assert_eq!(book.origin_at(&known[0]), Some(22..32));
        book.notes[0].page.insert_str(0, "First. ");
        assert_eq!(book.origin_at(&known[0]), Some(29..39));
        book.notes[0].page = "Something else.".into();
        assert_eq!(book.origin_at(&known[0]), None);
        book.rename_card("Ilse", "Ilse Marrow");
        assert_eq!(
            book.origins_of(&Entry::Card("Ilse Marrow".into())).count(),
            1
        );
        assert_eq!(book.origins_of(&Entry::Note(page)).count(), 0);
    }
}
