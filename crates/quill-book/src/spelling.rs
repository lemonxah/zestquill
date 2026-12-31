use crate::book::Book;
use crate::files::Loose;
use crate::notes::Kind;
use serde::{Deserialize, Serialize};

const MOST: usize = 50_000;
const LONGEST: usize = 200;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Spelling {
    pub words: Vec<String>,
    pub passed: Vec<String>,
    #[serde(flatten)]
    pub more: Loose,
}

fn put(all: &mut Vec<String>, own: &str) {
    if !own.is_empty() && !all.iter().any(|known| known == own) {
        all.push(own.to_owned());
    }
}

impl Spelling {
    pub fn is_empty(&self) -> bool {
        self.words.is_empty() && self.passed.is_empty() && self.more.is_empty()
    }

    pub fn checked(mut self) -> Self {
        for all in [&mut self.words, &mut self.passed] {
            all.retain(|own| own.len() <= LONGEST);
            all.truncate(MOST);
        }
        self
    }

    pub fn add(&mut self, word: &str) {
        put(&mut self.words, word);
    }

    pub fn drop_word(&mut self, word: &str) {
        self.words.retain(|known| known != word);
    }

    pub fn pass(&mut self, trace: &str) {
        put(&mut self.passed, trace);
    }

    pub fn mark_again(&mut self, trace: &str) {
        self.passed.retain(|known| known != trace);
    }
}

impl Book {
    pub fn known_names(&self) -> impl Iterator<Item = &str> {
        let cards = self.stage.cast.iter();
        let cards = cards.flat_map(|card| std::iter::once(&card.name).chain(&card.others));
        let notes = self.notes.iter().filter(|note| note.over.is_none());
        let notes = notes.flat_map(|note| {
            let has_words = note.kind == Kind::Language;
            let texts = [&note.text, &note.page].into_iter();
            std::iter::once(&note.name).chain(texts.filter(move |_| has_words))
        });
        let names = cards.chain(notes).chain([&self.stage.place]);
        names.map(String::as_str).filter(|name| !name.is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Card, Note, Owner};

    #[test]
    fn the_names_of_a_book_are_those_of_its_entries() {
        let mut book = Book::new("a");
        let mut card = Card::new("Tobin Vell", Owner::Shared);
        card.others = vec!["Old Tob".into()];
        card.who = "a smith from Kharn".into();
        book.stage.cast.push(card);
        book.note(Note::new(Kind::Place, "Aldmoor", "A town of the Edrim."));
        book.note(Note::new(Kind::Language, "Low Edric", "vael: a river"));
        book.stage.place = "The Vane".into();
        let names: Vec<&str> = book.known_names().collect();
        let own = [
            "Tobin Vell",
            "Old Tob",
            "Aldmoor",
            "Low Edric",
            "vael: a river",
            "The Vane",
        ];
        assert_eq!(names, own);
    }

    #[test]
    fn words_are_kept_once_and_can_be_taken_out() {
        let mut own = Spelling::default();
        own.add("Vael");
        own.add("Vael");
        own.pass("to vael then");
        assert_eq!((own.words.len(), own.passed.len()), (1, 1));
        own.words.push("a".repeat(300));
        let mut own = own.checked();
        assert_eq!(own.words, ["Vael"]);
        own.drop_word("Vael");
        own.mark_again("to vael then");
        assert!(own.is_empty());
    }
}
