use super::asides::role;
use super::ask::{Form, field, list};
use super::guard::stated_age;
use super::prompts;
use super::seeds::{NAMES, PLACES, RUBS, draw};
use quill_book::book::{Book, Card, Field, Owner};
use quill_book::chance::Chance;
use quill_book::notes::{Kind, Note};
use quill_book::words::{capital, count, short};
use serde_json::Value;

const MOST_OTHERS: usize = 8;

pub const QUESTIONS: [(&str, &str); 3] = [
    ("Who do you play?", "For example: Jem, a thief"),
    ("Who do I play?", "For example: Mara, the innkeeper"),
    ("Where are we?", "For example: an old inn, in the rain"),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Start {
    writer: String,
    own: String,
    place: String,
    name: String,
    rub: String,
    usual: String,
}

fn parts(text: &str) -> Vec<&str> {
    let mut parts: Vec<&str> = Vec::new();
    for part in text.split([';', '\n']) {
        let low = part.to_lowercase();
        let marks = [" and you play ", ". you play ", ", you play "];
        let at = marks.iter().find_map(|mark| Some((low.find(mark)?, *mark)));
        match at.filter(|_| low.len() == part.len()) {
            Some((at, mark)) => {
                let from = at + mark.len() - "you play ".len();
                parts.extend([part.get(..at), part.get(from..)].into_iter().flatten());
            }
            None => parts.push(part),
        }
    }
    let parts = parts.into_iter().map(str::trim);
    parts.filter(|part| !part.is_empty()).collect()
}

impl Start {
    pub fn new([writer, own, place]: [&str; 3], chance: &mut Chance) -> Self {
        let clean = |text: &str| short(text, 400);
        let is_yours = |part: &&str| part.to_lowercase().starts_with("you ");
        let all = parts(writer);
        let yours: Vec<&str> = all.iter().copied().filter(is_yours).collect();
        let writers: Vec<&str> = all.iter().copied().filter(|part| !is_yours(part)).collect();
        let own = if own.trim().is_empty() {
            yours.join("; ")
        } else {
            own.to_owned()
        };
        let name = NAMES[draw(chance, NAMES.len(), &[])];
        Self {
            writer: clean(&writers.join("; ")),
            own: clean(&own),
            place: clean(place),
            name: name.to_owned(),
            rub: RUBS[draw(chance, RUBS.len(), &[])].to_owned(),
            usual: PLACES[draw(chance, PLACES.len(), &[])].to_owned(),
        }
    }

    fn card(text: &str, owner: Owner) -> Option<Card> {
        let (name, who) = role(text)?;
        let mut card = Card::new(&name, owner);
        card.set(Field::Who, &who);
        let mut ages = who.split(',').filter_map(|part| part.trim().parse().ok());
        card.age = stated_age(text, &card).or_else(|| ages.next_back());
        Some(card)
    }

    pub fn settle(&self, book: &mut Book) {
        let writer = Self::card(&self.writer, Owner::Writer);
        let own = Self::card(&self.own, Owner::Mate);
        for card in writer.into_iter().chain(own) {
            book.stage.add(card);
        }
        book.stage.place = short(&self.place, 90);
    }

    fn rub(&self, book: &Book) -> String {
        let writer = book.stage.of(Owner::Writer).next();
        let writer = writer.map_or("the other one", |card| &card.name);
        self.rub.replace("{w}", writer)
    }

    pub fn asked(&self) -> (String, String, Form) {
        let rub = self.rub.replace("{w}", "the character of the first writer");
        prompts::start(&self.writer, &self.own, &self.place, &self.name, &rub)
    }

    pub fn finish(self, value: &Value, book: &mut Book) {
        let text = |name: &str| field(value, name);
        let title = text("title");
        book.title = capital(short(&title, 60).trim_matches(['"', '.']));
        let world = Note::new(Kind::World, "", &text("world"));
        if !world.is_empty() {
            let id = book.note(world);
            book.pin_note(id, true);
        }
        if book.stage.place.is_empty() {
            let place = text("place");
            let place = if place.is_empty() {
                self.usual.clone()
            } else {
                place
            };
            book.stage.place = short(&place, 90);
        }
        if book.stage.own().is_none() {
            let known = role(&text("name")).map(|(name, _)| name);
            let is_free = |name: &String| book.stage.card(name).is_none();
            let name = known.filter(is_free).unwrap_or_else(|| self.name.clone());
            let mut card = Card::new(&name, Owner::Mate);
            card.who = text("who");
            book.stage.add(card);
        }
        let rub = self.rub(book);
        if let Some(own) = book
            .stage
            .cast
            .iter_mut()
            .find(|card| card.owner == Owner::Mate)
        {
            let stands = text("stands");
            if own.who.is_empty() {
                own.who = text("who");
            }
            own.stands = if count(&stands) < 3 { rub } else { stands };
        }
        for other in list(value, "others").iter().take(MOST_OTHERS) {
            if let Some(card) = Self::card(other, Owner::Shared) {
                book.stage.add(card);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn begun(answers: [&str; 3], value: &Value) -> Book {
        let mut book = Book::new("a");
        let start = Start::new(answers, &mut Chance::from(5));
        start.settle(&mut book);
        start.finish(value, &mut book);
        book
    }

    fn cast(book: &Book) -> Vec<(&str, Owner)> {
        let cast = book.stage.cast.iter();
        cast.map(|card| (card.name.as_str(), card.owner)).collect()
    }

    #[test]
    fn the_answers_fill_the_cast() {
        let answers = ["Jem, a thief, 24", "Mara, the innkeeper", "an old inn"];
        let value = json!({
            "title": "\"The Cellar\"", "world": "A rainy land.", "place": "a castle",
            "name": "Seraphina", "who": "a queen", "stands": "Mara does not trust Jem at all.",
            "others": ["Tobin, a drunk soldier", "a thing", "Jem, a cook"],
        });
        let book = begun(answers, &value);
        assert_eq!(
            cast(&book),
            [
                ("Jem", Owner::Writer),
                ("Mara", Owner::Mate),
                ("Tobin", Owner::Shared)
            ]
        );
        assert_eq!(
            (book.title.as_str(), book.stage.place.as_str()),
            ("The Cellar", "an old inn")
        );
        let mara = book.stage.card("Mara").unwrap();
        assert_eq!(
            (mara.who.as_str(), mara.is_filled),
            ("the innkeeper", false)
        );
        assert!(mara.stands.contains("trust"));
        assert_eq!(book.stage.card("Jem").unwrap().age, Some(24));
    }

    #[test]
    fn one_free_text_is_enough() {
        for text in [
            "I play Jem, a thief; you play the crew of the ship",
            "I play Jem, a thief and you play the crew of the ship",
            "I play Jem, a thief. You play the crew of the ship",
        ] {
            let start = Start::new([text, "", ""], &mut Chance::from(1));
            assert_eq!(start.writer, "I play Jem, a thief", "{text}");
            assert_eq!(start.own.to_lowercase(), "you play the crew of the ship");
            assert!(start.asked().1.contains("crew of the ship"));
            let book = begun([text, "", ""], &Value::Null);
            assert_eq!(book.stage.cast[0].who, "a thief");
        }
    }

    #[test]
    fn everything_can_be_skipped_also_without_a_model() {
        let book = begun(["", "", ""], &Value::Null);
        let own = book.stage.own().unwrap();
        assert!(NAMES.contains(&own.name.as_str()) && !own.stands.contains('{'));
        assert!(!book.stage.place.is_empty());
        assert_eq!(book.stage.cast.len(), 1);
    }
}
