use crate::book::Book;
use crate::files::Loose;
use crate::words::{cut, plain};
use serde::{Deserialize, Serialize};

const MOST: usize = 20_000;
const LONG: usize = 600;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Cleared {
    pub right: Vec<Right>,
    #[serde(flatten)]
    pub more: Loose,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Right {
    pub quote: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub fact: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub card: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chapter: Option<u32>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub topic: String,
    #[serde(flatten)]
    pub more: Loose,
}

fn is_in(own: &[String], other: &[String]) -> bool {
    own.len() >= 2 && other.windows(own.len()).any(|part| part == own)
}

impl Right {
    pub fn has_words_of(&self, quote: &str) -> bool {
        let (one, two) = (plain(&self.quote), plain(quote));
        one == two || is_in(&one, &two) || is_in(&two, &one)
    }

    fn is_like(&self, other: &Self) -> bool {
        let source = |own: &Self| (own.card.clone(), own.note, own.chapter, own.topic.clone());
        let (fact, known) = (plain(&self.fact), plain(&other.fact));
        let is_other = !fact.is_empty() && !known.is_empty() && fact != known;
        if is_other || source(self) != source(other) {
            return false;
        }
        self.has_words_of(&other.quote)
    }
}

impl Cleared {
    pub fn is_empty(&self) -> bool {
        self.right.is_empty() && self.more.is_empty()
    }

    pub fn has(&self, own: &Right) -> bool {
        self.right.iter().any(|known| known.is_like(own))
    }

    pub fn add(&mut self, own: Right) {
        if !self.has(&own) && self.right.len() < MOST {
            self.right.push(own);
        }
    }

    pub fn take_out(&mut self, own: &Right) {
        self.right.retain(|known| !known.is_like(own));
    }

    pub(crate) fn rename(&mut self, old: &str, new: &str) {
        let own = self.right.iter_mut().filter(|own| own.card == old);
        own.for_each(|own| new.clone_into(&mut own.card));
    }

    pub(crate) fn checked(mut self, book: &Book) -> Self {
        self.right.truncate(MOST);
        self.right.retain_mut(|own| {
            own.quote = cut(&own.quote, LONG);
            own.fact = cut(&own.fact, LONG);
            let has_note = own
                .note
                .is_none_or(|id| book.notes.iter().any(|note| note.id == id));
            let has_chapter = own.chapter.is_none_or(|id| book.chapter(id).is_some());
            !own.quote.is_empty() && has_note && has_chapter
        });
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::samples::book;

    fn of_card(quote: &str, card: &str) -> Right {
        Right {
            quote: quote.into(),
            card: card.into(),
            ..Right::default()
        }
    }

    #[test]
    fn what_is_right_is_known_by_its_words_and_its_page() {
        let mut own = Cleared::default();
        own.add(of_card("her *black* hair", "Mara"));
        own.add(of_card("Her black hair", "Mara"));
        assert_eq!(own.right.len(), 1);
        for (quote, card, is_known) in [
            ("her black hair", "Mara", true),
            ("she pushed her black hair back", "Mara", true),
            ("black hair", "Mara", true),
            ("hair", "Mara", false),
            ("her black hair", "Jem", false),
            ("her brown hair", "Mara", false),
        ] {
            assert_eq!(own.has(&of_card(quote, card)), is_known, "{quote} {card}");
        }
        own.rename("Mara", "Mary");
        assert!(own.has(&of_card("her black hair", "Mary")));
        own.take_out(&of_card("black hair", "Mary"));
        assert!(own.is_empty());
    }

    #[test]
    fn it_counts_for_the_sentence_it_was_compared_with() {
        let of = |fact: &str| Right {
            fact: fact.into(),
            ..of_card("her black hair", "Mara")
        };
        let mut own = Cleared::default();
        own.add(of("Mara has a grey braid."));
        assert!(own.has(&of("mara has a *grey* braid")) && own.has(&of("")));
        assert!(!own.has(&of("Mara has a brown braid.")));
    }

    #[test]
    fn what_points_to_nothing_is_taken_out() {
        let mut book = book();
        let first = book.chapters[0].id;
        for chapter in [first, 900] {
            let own = Right {
                quote: "The bridge burned".into(),
                chapter: Some(chapter),
                ..Right::default()
            };
            book.cleared.add(own);
        }
        book.cleared.right.push(Right::default());
        let book = book.checked();
        assert_eq!(book.cleared.right.len(), 1);
        assert_eq!(book.cleared.right[0].chapter, Some(first));
    }
}
