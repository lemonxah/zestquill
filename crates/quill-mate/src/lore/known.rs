use super::found::Found;
use super::names::{bare, core};
use super::sort::{Slot, Sort};
use quill_book::idea::Part;
use quill_book::points::walk;
use quill_book::words::plain;
use quill_book::{Book, Card, Kind, Note};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    New,
    Card(String),
    Note(u32),
    Part(Part),
    Genre,
    There,
}

type Words = Vec<String>;

#[derive(Default)]
pub struct Known {
    cards: HashMap<Words, usize>,
    cores: Vec<Words>,
    names: HashMap<Words, Vec<(u32, Kind)>>,
    texts: HashMap<Words, Vec<(u32, Kind)>>,
    points: HashSet<Words>,
    thoughts: HashSet<Words>,
}

fn is_near(one: &[String], two: &[String]) -> bool {
    let has = |short: &[String], long: &[String]| short.iter().all(|word| long.contains(word));
    !one.is_empty() && !two.is_empty() && (has(one, two) || has(two, one))
}

fn is_like(kind: Kind, own: Kind) -> bool {
    own == kind || Kind::WORLD.contains(&kind) && Kind::WORLD.contains(&own)
}

impl Known {
    pub fn of(book: &Book) -> Self {
        let mut known = Self::default();
        for card in &book.stage.cast {
            known.card(card);
        }
        for note in &book.notes {
            known.note(note);
        }
        for (_, point) in walk(&book.points) {
            known.point(&point.text);
        }
        for thought in &book.thoughts {
            known.thought(&thought.text);
        }
        known
    }

    pub fn card(&mut self, card: &Card) {
        let place = self.cores.len();
        for name in std::iter::once(&card.name).chain(&card.others) {
            self.cards.entry(bare(name)).or_insert(place);
        }
        self.cores.push(core(&card.name));
    }

    pub fn note(&mut self, note: &Note) {
        if note.over.is_some() {
            return;
        }
        let own = (note.id, note.kind);
        if !note.name.is_empty() {
            self.names.entry(bare(&note.name)).or_default().push(own);
        }
        self.texts.entry(plain(&note.text)).or_default().push(own);
    }

    pub fn point(&mut self, text: &str) {
        self.points.insert(plain(text));
    }

    pub fn thought(&mut self, text: &str) {
        self.thoughts.insert(plain(text));
    }

    pub fn card_of(&self, found: &Found) -> Option<usize> {
        let exact = found.names().filter_map(|name| self.cards.get(&bare(name)));
        if let Some(place) = exact.min() {
            return Some(*place);
        }
        let words = core(&found.name);
        let places = self.cores.iter().enumerate();
        let mut near = places.filter(|(_, own)| is_near(own, &words));
        let first = near.next().map(|(place, _)| place);
        first.filter(|_| near.next().is_none())
    }

    fn note_of(&self, book: &Book, found: &Found) -> Option<u32> {
        let kind = found.sort.kind()?;
        let first = |all: Option<&Vec<(u32, Kind)>>| {
            let all = all.into_iter().flatten();
            let mut all = all.filter(|(_, own)| is_like(kind, *own));
            all.next().map(|(id, _)| *id)
        };
        if found.name.is_empty() {
            return first(self.texts.get(&plain(found.text(Slot::What))));
        }
        let exact = found.names().map(|name| first(self.names.get(&bare(name))));
        let exact = exact.flatten().min();
        exact.or_else(|| {
            let known = || book.known_note(kind, &found.name).map(|note| note.id);
            found.sort.is_asked().then(known).flatten()
        })
    }

    pub fn target(&self, book: &Book, found: &Found) -> Target {
        let words = || plain(found.text(Slot::What));
        let is_there = match found.sort {
            Sort::Person => {
                let card = self.card_of(found);
                let card = card.and_then(|place| book.stage.cast.get(place));
                return card.map_or(Target::New, |card| Target::Card(card.name.clone()));
            }
            Sort::Genre => return Target::Genre,
            Sort::Point => self.points.contains(&words()),
            Sort::Thought => self.thoughts.contains(&words()),
            sort => {
                if let Some(part) = sort.part() {
                    return Target::Part(part);
                }
                return self.note_of(book, found).map_or(Target::New, Target::Note);
            }
        };
        if is_there { Target::There } else { Target::New }
    }
}
