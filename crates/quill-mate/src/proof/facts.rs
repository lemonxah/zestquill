use super::plainly::roots as all_roots;
use crate::known::{brief, ended, entry, named, stands};
use quill_book::Step;
use quill_book::book::{Book, Card, Field, Pronoun};
use quill_book::notes::{Kind, Note, roots};
use quill_book::words::{count, has_phrase, plain, sentences};
use std::collections::BTreeSet;

const ROOM: usize = 1200;
const SMALL: usize = 600;
const FIELD: usize = 60;
const NOTE: usize = 80;
const TIE: usize = 30;
const LINE: usize = 40;
const LEAST: usize = 24;
const EACH: usize = 12;
const NEWEST: usize = 12;
const LOOSE: usize = 10;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Basis {
    Card(String, Option<Field>),
    Note(u32),
    Chapter(u32),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fact {
    pub text: String,
    pub page: Basis,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Since {
    Stands,
    Step,
    Event,
    Before,
}

struct Known {
    fact: Fact,
    weight: usize,
    since: Since,
}

struct Finder<'a> {
    book: &'a Book,
    cut: Option<u32>,
    text: &'a str,
    words: Vec<String>,
    roots: BTreeSet<String>,
    all: Vec<Known>,
}

pub fn of_card(card: &Card, field: Field) -> Option<Fact> {
    let own = brief(&card.field(field), FIELD);
    let name = &card.name;
    let text = match field {
        Field::Age => format!("{name} is {own} years old."),
        Field::Who => format!("{name}: {}", ended(&own)),
        field => format!("{name}, {}: {}", field.name().to_lowercase(), ended(&own)),
    };
    let page = Basis::Card(name.clone(), Some(field));
    (!own.is_empty()).then_some(Fact { text, page })
}

pub fn of_step(card: &Card, step: &Step) -> Fact {
    let own = ended(&brief(&step.text, LINE));
    let is_named = card.is_named(&plain(&own));
    let text = if is_named {
        own
    } else {
        format!("{}: {own}", card.name)
    };
    let page = Basis::Card(card.name.clone(), None);
    Fact { text, page }
}

pub fn of_note(note: &Note) -> Fact {
    let when = Some(note.when.trim()).filter(|when| !when.is_empty());
    let when = when.map_or(String::new(), |when| format!(" ({when})"));
    let name = match (note.name.as_str(), when.as_str()) {
        ("", "") => String::new(),
        (name, when) => format!("{name}{when}").trim().to_owned(),
    };
    Fact {
        text: ended(&named(&name, &entry(note, NOTE))),
        page: Basis::Note(note.id),
    }
}

impl Finder<'_> {
    fn shared(&self, text: &str) -> usize {
        roots(text).intersection(&self.roots).count()
    }

    fn add(&mut self, since: Since, fact: Fact, weight: usize) {
        let has = |known: &Known| known.fact.text == fact.text;
        if weight > 0 && !fact.text.is_empty() && !self.all.iter().any(has) {
            self.all.push(Known {
                fact,
                weight,
                since,
            });
        }
    }

    fn put(&mut self, fact: Fact, weight: usize) {
        self.add(Since::Before, fact, weight);
    }

    fn is_told(&self, from: u32) -> bool {
        self.cut != Some(from)
    }

    fn card(&mut self, card: &Card) {
        let book = self.book;
        for field in Field::ALL {
            let weight = match field {
                Field::Name | Field::Arc => continue,
                Field::Age | Field::Who | Field::Look => 120,
                Field::Speech | Field::Wants => 60,
                _ => 90,
            };
            if let Some(fact) = of_card(card, field) {
                self.put(fact, weight);
            }
        }
        if card.pronoun != Pronoun::Unknown {
            let text = format!(
                "{} is a \u{201c}{}\u{201d}.",
                card.name,
                card.pronoun.word()
            );
            let page = Basis::Card(card.name.clone(), None);
            self.put(Fact { text, page }, 100);
        }
        for tie in card.relations.iter().filter(|tie| !tie.text.is_empty()) {
            let other = book.stage.card(&tie.to);
            let is_near = other.is_some_and(|other| other.is_named(&self.words));
            let own = ended(&brief(&tie.text, TIE));
            let text = format!("{} to {}: {own}", card.name, tie.to);
            let page = Basis::Card(card.name.clone(), None);
            self.put(Fact { text, page }, if is_near { 110 } else { 40 });
        }
        let steps = card.steps.iter().filter(|step| self.is_told(step.from));
        let steps: Vec<Fact> = steps.rev().map(|step| of_step(card, step)).collect();
        for (place, fact) in steps.into_iter().enumerate() {
            let late = 70_usize.saturating_sub(place * 5);
            let weight = late + self.shared(&fact.text) * EACH;
            self.add(Since::Step, fact, weight);
        }
    }

    fn cards(&mut self) {
        let book = self.book;
        for card in &book.stage.cast {
            if card.is_named(&self.words) {
                self.card(card);
            }
        }
        for line in stands(book) {
            let name = line.split([':', ',']).next().unwrap_or_default();
            let card = book.stage.card(name);
            let is_near = card.is_some_and(|card| card.is_named(&self.words));
            let page = card.map_or(Basis::Chapter(book.now), |card| {
                Basis::Card(card.name.clone(), None)
            });
            let text = format!("Just before, {}", ended(line));
            let weight = if is_near { 115 } else { 30 };
            self.add(Since::Stands, Fact { text, page }, weight);
        }
    }

    fn notes(&mut self) {
        let is_known = |note: &&Note| {
            let is_kind = Kind::WORLD.contains(&note.kind) || Kind::EVENTS.contains(&note.kind);
            is_kind && !note.is_over()
        };
        for note in self.book.notes.iter().filter(is_known) {
            if note.from.is_some_and(|from| !self.is_told(from)) {
                continue;
            }
            let mut name = plain(&note.name);
            name.retain(|word| !["the", "a", "an"].contains(&word.as_str()));
            let is_named = has_phrase(self.text, &name.join(" "));
            let fact = of_note(note);
            let first = match note.kind {
                _ if is_named => 90,
                Kind::Rule | Kind::Magic => 35,
                Kind::World => 20,
                _ => 0,
            };
            let shared = self.shared(&fact.text) * EACH;
            self.put(fact, first + shared + 1);
        }
    }

    fn told(&mut self) {
        let book = self.book;
        let own = book.pieces.iter().rev();
        let own = own.filter(|piece| !piece.happened.is_empty() && self.is_told(piece.id));
        let own: Vec<(usize, Fact)> = own
            .enumerate()
            .map(|(place, piece)| {
                let text = ended(&brief(&piece.happened, LINE));
                let page = Basis::Chapter(piece.chapter);
                (place, Fact { text, page })
            })
            .collect();
        let mut loose = 0;
        for (place, fact) in own {
            let shared = self.shared(&fact.text) * EACH;
            let late = NEWEST.saturating_sub(place);
            let is_loose = (1..LEAST).contains(&shared);
            loose += usize::from(is_loose);
            if shared >= LEAST || is_loose && loose <= LOOSE {
                self.add(Since::Event, fact, shared + late);
            }
        }
    }
}

pub fn facts(book: &Book, cut: Option<u32>, text: &str) -> (Vec<Fact>, usize) {
    let mut finder = Finder {
        book,
        cut,
        text,
        words: plain(text),
        roots: roots(text),
        all: Vec::new(),
    };
    finder.cards();
    finder.notes();
    finder.told();
    let mut order: Vec<usize> = (0..finder.all.len()).collect();
    order.sort_by_key(|place| std::cmp::Reverse(finder.all[*place].weight));
    let mut left = ROOM;
    let mut kept = BTreeSet::new();
    for place in order {
        let own = &finder.all[place];
        let long = count(&own.fact.text);
        let is_loose = own.weight < LEAST;
        if long <= left && !(is_loose && ROOM - left + long > SMALL) {
            left -= long;
            kept.insert(place);
        }
    }
    let all = finder.all.into_iter().enumerate();
    let all = all.filter(|(place, _)| kept.contains(place));
    let mut all: Vec<Known> = all.map(|(_, known)| known).collect();
    all.sort_by_key(|known| known.since);
    let new = all.iter().filter(|known| known.since < Since::Before);
    let new = new.count();
    (all.into_iter().map(|known| known.fact).collect(), new)
}

pub fn sentence(fact: &str, words: &str) -> String {
    let wanted = all_roots(words);
    let mut best = (0, String::new());
    for own in sentences(fact) {
        let shared = all_roots(&own).intersection(&wanted).count();
        if shared > best.0 || best.1.is_empty() {
            best = (shared, own);
        }
    }
    best.1
}

pub fn says(fact: &str, words: &str) -> bool {
    let (own, known) = (all_roots(words), all_roots(fact));
    let shared = own.intersection(&known).count();
    !own.is_empty() && shared * 10 >= own.len() * 7
}
