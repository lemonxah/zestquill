use crate::book::Book;
use crate::cast::{Card, Relation, Stage, Step};
use crate::notes::{INSIDE, Kind, Note};
use crate::words::{has_phrase, is_alike, plain, root, short};
use std::collections::BTreeSet;

const TEXT: usize = 240;
const ARTICLES: [&str; 3] = ["the", "a", "an"];

fn add(book: &Book, steps: &mut Vec<Step>, from: u32, text: &str) -> bool {
    let text = short(text, TEXT);
    let is_known = |step: &Step| plain(&step.text) == plain(&text) || is_alike(&step.text, &text);
    let when = |from: u32| {
        let place = book.place_of(from);
        place.map(|place| (book.order(book.pieces[place].chapter), place))
    };
    let own = when(from);
    let place = steps.iter().rposition(|step| when(step.from) <= own);
    let place = place.map_or(0, |place| place + 1);
    let near = [place.checked_sub(1), Some(place)].into_iter().flatten();
    let mut near = near.filter_map(|place| steps.get(place));
    if text.is_empty() || near.any(is_known) {
        return false;
    }
    steps.insert(
        place,
        Step {
            from,
            text,
            ..Step::default()
        },
    );
    true
}

fn name_roots(name: &str) -> Vec<String> {
    let words = plain(name).into_iter();
    let words = words.filter(|word| !ARTICLES.contains(&word.as_str()));
    words.map(|word| root(&word).to_owned()).collect()
}

pub fn is_same_name(one: &str, two: &str) -> bool {
    let (one, two) = (name_roots(one), name_roots(two));
    let (few, many) = if one.len() < two.len() {
        (&one, &two)
    } else {
        (&two, &one)
    };
    let is_inside = few.iter().all(|word| many.contains(word));
    !few.is_empty() && is_inside && few.last() == many.last()
}

impl Relation {
    fn renew(&mut self) {
        if self.is_found {
            let last = self.steps.last();
            self.text = last.map(|step| step.text.clone()).unwrap_or_default();
        }
    }
}

impl Card {
    pub fn is_refused(&self, words: &str) -> bool {
        let own = plain(words);
        let mut refused = self.refused.iter();
        refused.any(|known| plain(known) == own || is_alike(known, words))
    }

    pub fn drop_relation(&mut self, place: usize) {
        if place < self.relations.len() {
            let own = self.relations.remove(place);
            if own.is_found {
                self.refused.push(own.to);
            }
        }
    }

    pub fn drop_step(&mut self, place: usize) {
        if place < self.steps.len() {
            let own = self.steps.remove(place);
            self.refused.push(own.text);
        }
    }

    fn keep_steps(&mut self, is_kept: &impl Fn(u32) -> bool) {
        self.steps.retain(|step| is_kept(step.from));
        for own in &mut self.relations {
            own.steps.retain(|step| is_kept(step.from));
            own.renew();
        }
        self.relations
            .retain(|own| !own.is_found || !own.steps.is_empty());
    }
}

impl Stage {
    pub fn keep_steps(&mut self, is_kept: impl Fn(u32) -> bool) {
        for card in &mut self.cast {
            card.keep_steps(&is_kept);
        }
    }

    pub fn grow_like(&mut self, live: &Self, is_kept: impl Fn(u32) -> bool) {
        for card in &mut self.cast {
            let Some(own) = live.cast.iter().find(|own| own.name == card.name) else {
                continue;
            };
            card.steps.clone_from(&own.steps);
            card.relations.clone_from(&own.relations);
        }
        self.keep_steps(is_kept);
    }
}

impl Note {
    pub fn drop_step(&mut self, place: usize) -> Option<String> {
        (place < self.steps.len()).then(|| self.steps.remove(place).text)
    }

    pub fn tell_inside(&mut self, inside: &str) {
        let is_known = self.extra.iter().any(|(name, _)| name == INSIDE);
        if !is_known && !inside.is_empty() {
            self.extra.push((INSIDE.into(), short(inside, TEXT)));
        }
    }
}

impl Book {
    pub fn is_told(&self, name: &str) -> bool {
        let mut words = plain(name);
        words.retain(|word| !ARTICLES.contains(&word.as_str()));
        let name = words.join(" ");
        let mut pieces = self.pieces.iter();
        pieces.any(|piece| has_phrase(&piece.text, &name))
    }

    pub fn is_card_told(&self, name: &str) -> bool {
        let card = self.stage.cast.iter().find(|card| card.name == name);
        card.is_some_and(|card| {
            let mut pieces = self.pieces.iter();
            pieces.any(|piece| card.is_named(&plain(&piece.text)))
        })
    }

    pub fn is_note_told(&self, id: u32) -> bool {
        let note = self.notes.iter().find(|note| note.id == id);
        let is_there = |id: u32| self.place_of(id).is_some();
        note.is_some_and(|note| {
            let is_found = note.from.is_some_and(is_there);
            Kind::WORLD.contains(&note.kind) && (is_found || self.is_told(&note.name))
        })
    }

    pub fn known_note(&self, kind: Kind, name: &str) -> Option<&Note> {
        let own = |note: &&Note| note.kind == kind && !note.is_over() && !note.name.is_empty();
        let known = || self.notes.iter().filter(own);
        let exact = known().find(|note| name_roots(&note.name) == name_roots(name));
        exact.or_else(|| {
            let mut like = known().filter(|note| is_same_name(&note.name, name));
            like.next().filter(|_| like.next().is_none())
        })
    }

    pub fn note_fact(&mut self, from: u32, note: Note) -> Option<u32> {
        let known = self.known_note(note.kind, &note.name).map(|note| note.id);
        let Some(id) = known else {
            let before = self.next;
            self.learn(note, from);
            return (self.next > before).then_some(self.next);
        };
        let place = self.notes.iter().position(|note| note.id == id)?;
        let words = format!("{}: {}", self.notes[place].name, note.text);
        let is_refused = |known: &String| *known == words || is_alike(known, &words);
        if self.refused.iter().any(is_refused) {
            return Some(id);
        }
        let own = &self.notes[place];
        let is_first = own.from == Some(from) && !own.is_own;
        let is_known = plain(&own.text) == plain(&note.text) || is_alike(&own.text, &note.text);
        if is_first && own.steps.is_empty() || own.text.is_empty() {
            let own = &mut self.notes[place];
            note.text.clone_into(&mut own.text);
        } else if !is_known {
            let mut steps = own.steps.clone();
            if add(self, &mut steps, from, &note.text) {
                let own = &mut self.notes[place];
                (own.steps, own.is_new) = (steps, true);
            }
        }
        for (_, inside) in note.extra.iter().filter(|(name, _)| name == INSIDE) {
            self.notes[place].tell_inside(inside);
        }
        Some(id)
    }

    pub fn drop_fact(&mut self, id: u32, place: usize) {
        let Some(at) = self.notes.iter().position(|note| note.id == id) else {
            return;
        };
        let name = self.notes[at].name.clone();
        if let Some(text) = self.notes[at].drop_step(place) {
            self.refused.push(format!("{name}: {text}"));
        }
    }

    pub(crate) fn forget_facts(&mut self, pieces: &BTreeSet<u32>) {
        let has = |id: Option<u32>| id.is_some_and(|id| pieces.contains(&id));
        for note in &mut self.notes {
            note.steps.retain(|step| !pieces.contains(&step.from));
            if has(note.from) && !note.is_own && !note.steps.is_empty() {
                let step = note.steps.remove(0);
                (note.from, note.text) = (Some(step.from), step.text);
            }
        }
    }

    pub fn relate(&mut self, from: u32, one: &str, other: &str, text: &str) {
        let name = |name: &str| self.stage.card(name).map(|card| card.name.clone());
        let (Some(one), Some(other)) = (name(one), name(other)) else {
            return;
        };
        if one == other || text.trim().is_empty() {
            return;
        }
        for (own, to) in [(&one, &other), (&other, &one)] {
            let Some(place) = self.stage.cast.iter().position(|card| card.name == *own) else {
                continue;
            };
            let card = &self.stage.cast[place];
            if card.refused.contains(to) {
                continue;
            }
            let known = card.relations.iter().position(|own| own.to == *to);
            let mut relation = known.map_or_else(
                || Relation {
                    to: to.clone(),
                    is_found: true,
                    ..Relation::default()
                },
                |place| card.relations[place].clone(),
            );
            if !add(self, &mut relation.steps, from, text) {
                continue;
            }
            relation.renew();
            let relations = &mut self.stage.cast[place].relations;
            match known {
                Some(place) => relations[place] = relation,
                None => relations.push(relation),
            }
        }
    }

    pub fn grow(&mut self, from: u32, name: &str, text: &str) {
        let Some(name) = self.stage.card(name).map(|card| card.name.clone()) else {
            return;
        };
        let place = self.stage.cast.iter().position(|card| card.name == name);
        let Some(place) = place.filter(|place| !self.stage.cast[*place].is_refused(text)) else {
            return;
        };
        let mut steps = self.stage.cast[place].steps.clone();
        if add(self, &mut steps, from, text) {
            self.stage.cast[place].steps = steps;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::book::By;
    use crate::samples::book;
    use std::collections::BTreeSet;

    fn told() -> (Book, Vec<u32>) {
        let mut book = book();
        for text in ["One.", "Two.", "Three."] {
            book.add(By::Mate, text, Vec::new());
        }
        let ids = book.pieces.iter().map(|piece| piece.id).collect();
        (book, ids)
    }

    fn tie(book: &Book, name: &str) -> String {
        let card = book.stage.card(name).unwrap();
        card.relations
            .first()
            .map_or(String::new(), |own| own.text.clone())
    }

    #[test]
    fn a_relation_follows_the_story_whatever_is_read_first() {
        let (mut book, ids) = told();
        book.relate(ids[2], "Jem", "Mara", "They are lovers.");
        book.relate(ids[0], "Mara", "Jem", "Strangers.");
        assert_eq!(tie(&book, "Jem"), "They are lovers.");
        assert_eq!(tie(&book, "Mara"), "They are lovers.");
        let before = book.moment_before(ids[2]).unwrap();
        let then = book.at(before).into_owned();
        assert_eq!(tie(&then, "Jem"), "Strangers.");
        book.forget(&BTreeSet::from([ids[2]]));
        assert_eq!(tie(&book, "Jem"), "Strangers.");
        book.forget(&BTreeSet::from([ids[0]]));
        assert!(book.stage.card("Jem").unwrap().relations.is_empty());
    }

    #[test]
    fn what_the_author_wrote_and_took_away_stays_so() {
        let (mut book, ids) = told();
        book.stage.cast[0].relations.push(Relation {
            to: "Mara".into(),
            text: "owes her money".into(),
            ..Relation::default()
        });
        book.relate(ids[0], "Jem", "Mara", "friends");
        assert_eq!(tie(&book, "Jem"), "owes her money");
        assert_eq!(tie(&book, "Mara"), "friends");
        let place = book.stage.cast.iter().position(|card| card.name == "Mara");
        let mara = &mut book.stage.cast[place.unwrap()];
        mara.drop_relation(0);
        book.relate(ids[1], "Jem", "Mara", "lovers");
        assert_eq!(tie(&book, "Mara"), "");
        book.relate(ids[1], "Jem", "Jem", "alone");
        book.relate(ids[1], "Jem", "Nobody", "alone");
        assert_eq!(book.stage.cast[0].relations.len(), 1);
    }

    #[test]
    fn a_place_grows_and_stays_while_the_text_names_it() {
        let (mut book, ids) = told();
        let place = |text: &str, inside: &str| {
            let mut note = Note::new(Kind::Place, "The castle library", text);
            note.tell_inside(inside);
            note
        };
        let id = book.note_fact(ids[0], place("Shelves up to the roof.", "the castle"));
        let again = Note::new(
            Kind::Place,
            "the library",
            "A fire burns there day and night.",
        );
        assert_eq!(book.note_fact(ids[2], again), id);
        let castle = Note::new(Kind::Place, "the castle", "It stands on a cliff.");
        assert_ne!(book.note_fact(ids[0], castle), id);
        assert_eq!(book.notes.len(), 2);
        let own = &book.notes[0];
        assert_eq!(own.text, "Shelves up to the roof.");
        assert_eq!(own.steps.len(), 1);
        assert_eq!(own.extra[0], (INSIDE.to_owned(), "the castle".to_owned()));
        let before = book.moment_before(ids[2]).unwrap();
        assert!(book.at(before).notes[0].steps.is_empty());
        book.forget(&BTreeSet::from([ids[0]]));
        assert_eq!(book.notes.len(), 1);
        assert_eq!(book.notes[0].text, "A fire burns there day and night.");
        assert!(book.is_note_told(book.notes[0].id));
        let own = book.note(Note::new(Kind::Place, "The old mill", ""));
        assert!(!book.is_note_told(own));
        book.add(By::Writer, "They meet at an old mill.", Vec::new());
        assert!(book.is_note_told(own));
        assert!(!book.is_card_told("Mara"));
        book.add(By::Writer, "Mara\u{2019}s room is cold.", Vec::new());
        assert!(book.is_card_told("Mara") && !book.is_card_told("Nobody"));
    }

    #[test]
    fn a_person_grows_in_the_order_of_the_story() {
        let (mut book, ids) = told();
        book.grow(ids[1], "Jem", "She lies to Mara for the first time.");
        book.grow(ids[0], "Jem", "She leaves her old crew.");
        book.grow(ids[1], "Jem", "She lies to Mara for the first time.");
        let texts = |book: &Book| -> Vec<String> {
            let steps = book.stage.cast[0].steps.iter();
            steps.map(|step| step.text.clone()).collect()
        };
        let all = [
            "She leaves her old crew.",
            "She lies to Mara for the first time.",
        ];
        assert_eq!(texts(&book), all);
        book.stage.cast[0].drop_step(1);
        book.grow(ids[1], "Jem", "She lies to Mara for the first time.");
        assert_eq!(texts(&book), all[..1]);
    }
}
