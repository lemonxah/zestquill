use super::close::telling;
use crate::known::{ended, entry, named as titled};
use crate::proof::plainly::roots;
use quill_book::notes::Kind;
use quill_book::words::{count, has_phrase, listed, plain};
use quill_book::{Book, Note};
use std::collections::BTreeSet;

const SENTENCE: usize = 45;
const WORLD: usize = 260;
const NAMES: usize = 60;

#[derive(Clone, Debug, Default)]
pub struct World {
    pub text: String,
    names: Vec<String>,
    pages: Vec<(String, BTreeSet<String>)>,
}

fn bare(name: &str) -> String {
    let mut words = plain(name);
    words.retain(|word| !["the", "a", "an"].contains(&word.as_str()));
    words.join(" ")
}

impl World {
    pub fn of(book: &Book, text: &str) -> Self {
        let notes = book.notes.iter();
        let notes = notes.filter(|note| Kind::WORLD.contains(&note.kind) && !note.is_over());
        let notes: Vec<&Note> = notes.collect();
        let cards = book.stage.cast.iter();
        let cards = cards.flat_map(|card| std::iter::once(&card.name).chain(&card.others));
        let names = cards.chain(notes.iter().map(|note| &note.name));
        let names: Vec<String> = names
            .filter(|name| bare(name).chars().count() > 2)
            .cloned()
            .collect();
        let mut own = String::new();
        let genres = book.genre.names();
        if !genres.is_empty() {
            own.push_str(&format!("Genre of the novel: {}.\n", listed(&genres)));
        }
        if !names.is_empty() {
            let names: Vec<&str> = names.iter().take(NAMES).map(String::as_str).collect();
            own.push_str(&format!("Names of this story: {}.\n", names.join(", ")));
        }
        let pages = notes.iter().map(|note| {
            let text = entry(note, SENTENCE);
            (bare(&note.name), telling(&text))
        });
        let pages = pages.filter(|(name, _)| !name.is_empty()).collect();
        let near = roots(text);
        let shared = |note: &&Note| {
            let first = usize::from([Kind::World, Kind::Rule, Kind::Magic].contains(&note.kind));
            roots(&entry(note, SENTENCE)).intersection(&near).count() + first * 3
        };
        let mut notes = notes;
        notes.sort_by_key(|note| std::cmp::Reverse(shared(note)));
        let mut left = WORLD;
        let mut lines = String::new();
        for note in notes {
            let line = ended(&titled(&note.name, &entry(note, SENTENCE)));
            let long = count(&line);
            if long > 0 && long <= left {
                left -= long;
                lines.push_str(&format!("- {line}\n"));
            }
        }
        if !lines.is_empty() {
            own.push_str(&format!("Made up for this story:\n{lines}"));
        }
        Self {
            text: own,
            names,
            pages,
        }
    }

    pub fn is_own(&self, topic: &str) -> bool {
        let is_in = |name: &String| has_phrase(topic, &bare(name));
        self.names.iter().any(is_in)
    }

    pub fn is_told(&self, words: &str) -> bool {
        let own = telling(words);
        let is_about = |(name, text): &(String, BTreeSet<String>)| {
            let mut more = text.intersection(&own);
            has_phrase(words, name) && more.any(|word| !roots(name).contains(word))
        };
        self.pages.iter().any(is_about)
    }
}
