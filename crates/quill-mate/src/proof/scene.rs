use super::plainly::{Word, is_in, spans, speech, words};
use quill_book::book::{Book, Card, Pronoun};
use std::ops::Range;

const BACK: usize = 2;

pub struct Sentence {
    pub at: Range<usize>,
    pub words: Vec<Word>,
    pub is_first: bool,
}

pub struct Scene<'a> {
    pub book: &'a Book,
    pub text: &'a str,
    pub sentences: Vec<Sentence>,
    speech: Vec<Range<usize>>,
}

fn bare(word: &str) -> &str {
    word.strip_suffix("'s").unwrap_or(word)
}

pub fn name_at(card: &Card, words: &[Word]) -> Option<Range<usize>> {
    let names = card.names().into_iter();
    let places = names.filter_map(|name| {
        let own = quill_book::words::plain(&name);
        let mut parts = words.windows(own.len().max(1));
        let is_own = |part: &[Word]| part.iter().map(|word| bare(&word.text)).eq(&own);
        parts.position(is_own).map(|at| at..at + own.len())
    });
    let first = places.min_by_key(|own| own.start)?;
    let mut end = first.end;
    let names = card.names();
    while words
        .get(end)
        .is_some_and(|next| names.iter().any(|name| name == bare(&next.text)))
    {
        end += 1;
    }
    Some(first.start..end)
}

impl<'a> Scene<'a> {
    pub fn new(book: &'a Book, text: &'a str) -> Self {
        let mut end = 0;
        let sentences = spans(text).into_iter().map(|at| {
            let mut words = words(&text[at.clone()]);
            for word in &mut words {
                word.at = word.at.start + at.start..word.at.end + at.start;
            }
            let is_first = end == 0 || text[end..at.start].contains("\n\n");
            end = at.end;
            Sentence {
                at,
                words,
                is_first,
            }
        });
        Self {
            book,
            text,
            sentences: sentences.collect(),
            speech: speech(text),
        }
    }

    pub fn is_said(&self, at: usize) -> bool {
        is_in(&self.speech, at)
    }

    pub fn named(&self, words: &[Word]) -> Vec<&'a Card> {
        let cast = self.book.stage.cast.iter();
        cast.filter(|card| name_at(card, words).is_some()).collect()
    }

    pub fn meant(&self, sentence: usize, before: usize, word: &str) -> Option<&'a Card> {
        let wanted = match word {
            "her" | "she" => Pronoun::She,
            "his" | "he" | "him" => Pronoun::He,
            "their" | "they" => Pronoun::They,
            _ => return None,
        };
        let mut part = &self.sentences[sentence].words[..before];
        for back in 0..=BACK {
            let named = self.named(part);
            let mut fits = named.iter().filter(|card| card.pronoun == wanted);
            match (fits.next(), fits.next()) {
                (Some(card), None) => return Some(card),
                (Some(_), Some(_)) => return None,
                (None, _) => {
                    if let [card] = named[..]
                        && card.pronoun == Pronoun::Unknown
                    {
                        return Some(card);
                    }
                }
            }
            if self.sentences[sentence - back].is_first {
                return None;
            }
            part = &self.sentences[sentence - back - 1].words;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quill_book::samples::book;

    #[test]
    fn a_pronoun_means_the_one_who_was_named_before_it() {
        let book = book();
        let text = "Mara sits down. Tobin laughs at her coat. He drinks.\n\nHer hands are cold. \
                    Jem looks at Mara and her hands.";
        let scene = Scene::new(&book, text);
        let meant = |sentence: usize, before: usize, word: &str| {
            let card = scene.meant(sentence, before, word);
            card.map(|card| card.name.as_str())
        };
        assert_eq!(meant(1, 3, "her"), Some("Mara"));
        assert_eq!(meant(2, 0, "he"), Some("Tobin"));
        assert_eq!(meant(3, 0, "her"), None);
        assert_eq!(meant(4, 5, "her"), None);
        assert_eq!(scene.named(&scene.sentences[4].words).len(), 2);
        let mut book = book.clone();
        book.stage.card_mut("Mara").unwrap().pronoun = Pronoun::Unknown;
        let scene = Scene::new(&book, text);
        let card = scene.meant(1, 3, "her").map(|card| card.name.as_str());
        assert_eq!(card, Some("Mara"));
    }
}
