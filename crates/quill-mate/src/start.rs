use super::asides::role;
use super::ask::{Form, field, list};
use super::guard::stated_age;
use super::opening::is_stock;
use super::prompts;
use super::seeds::{NAMES, RUBS, draw};
use quill_book::book::{Book, Card, Field, Owner};
use quill_book::chance::Chance;
use quill_book::notes::{Kind, Note};
use quill_book::words::{capital, count, short};
use serde_json::Value;

const MOST_OTHERS: usize = 8;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Start {
    writer: String,
    own: String,
    others: String,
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
    pub fn new([writer, own, others, place]: [&str; 4], usual: &str, chance: &mut Chance) -> Self {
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
            others: others.trim().to_owned(),
            place: clean(place),
            name: name.to_owned(),
            rub: RUBS[draw(chance, RUBS.len(), &[])].to_owned(),
            usual: usual.to_owned(),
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

    pub fn is_whole(&self) -> bool {
        let has_two_words = |text: &String| text.contains(char::is_whitespace);
        [&self.writer, &self.own, &self.place]
            .into_iter()
            .all(has_two_words)
    }

    pub fn settle(&self, book: &mut Book) {
        let writer = Self::card(&self.writer, Owner::Writer);
        let own = Self::card(&self.own, Owner::Mate);
        let others = self.others.split([';', '\n']).take(MOST_OTHERS);
        let others = others.filter_map(|other| Self::card(other, Owner::Shared));
        let cards: Vec<Card> = writer.into_iter().chain(own).chain(others).collect();
        for card in cards {
            let known = book.stage.card(&card.name).map(|known| known.name.clone());
            match known {
                Some(known) => book.stage.give(&known, card.owner),
                None => book.stage.add(card),
            }
        }
        if !self.place.is_empty() || book.pieces.is_empty() {
            book.stage.place = short(&self.place, 90);
        }
    }

    fn rub(&self, book: &Book) -> String {
        let writer = book.stage.of(Owner::Writer).next();
        let writer = writer.map_or("the other one", |card| &card.name);
        self.rub.replace("{w}", writer)
    }

    pub fn asked(&self) -> (String, String, Form) {
        let rub = self.rub.replace("{w}", "the character of the first writer");
        let answers = [&self.writer, &self.own, &self.others, &self.place];
        prompts::start(answers.map(String::as_str), &self.usual, &self.name, &rub)
    }

    pub fn finish(self, value: &Value, book: &mut Book) {
        let text = |name: &str| field(value, name);
        let title = text("title");
        if book.title.is_empty() {
            book.title = capital(short(&title, 60).trim_matches(['"', '.']));
        }
        let world = Note::new(Kind::World, "", &text("world"));
        if !world.is_empty() {
            let id = book.note(world);
            book.pin_note(id, true);
        }
        if book.stage.place.is_empty() {
            let place = text("place");
            let known = [&self.writer, &self.own, &self.others, &book.title];
            let known = known.map(String::as_str).join(" ");
            let place = if place.is_empty() || is_stock(&place, &known) {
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
        let most = if self.others.is_empty() {
            0
        } else {
            MOST_OTHERS
        };
        for other in list(value, "others").iter().take(most) {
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

    const FERRY: &str = "a ferry in the middle of a river";

    fn begun(answers: [&str; 4], value: &Value) -> Book {
        let mut book = Book::new("a");
        let start = Start::new(answers, FERRY, &mut Chance::from(5));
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
        let answers = [
            "Jem, a thief, 24",
            "Mara, the innkeeper",
            "Odile, a widow; the dog",
            "an old inn",
        ];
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
                ("Odile", Owner::Shared),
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
    fn a_book_keeps_its_title_and_its_cards() {
        let mut book = Book::new("a");
        book.title = "The Ford".into();
        let own = Card {
            age: Some(51),
            ..Card::new("Mara", Owner::Shared)
        };
        book.stage.add(own);
        let start = Start::new(["Jem", "Mara", "", ""], FERRY, &mut Chance::from(5));
        start.settle(&mut book);
        start.finish(&json!({"title": "The Cellar"}), &mut book);
        assert_eq!(book.title, "The Ford");
        let mara = book.stage.own().unwrap();
        assert_eq!((mara.name.as_str(), mara.age), ("Mara", Some(51)));
        assert_eq!(book.stage.cast.len(), 2);
    }

    #[test]
    fn one_free_text_is_enough() {
        for text in [
            "I play Jem, a thief; you play the crew of the ship",
            "I play Jem, a thief and you play the crew of the ship",
            "I play Jem, a thief. You play the crew of the ship",
        ] {
            let start = Start::new([text, "", "", ""], FERRY, &mut Chance::from(1));
            assert_eq!(start.writer, "I play Jem, a thief", "{text}");
            assert_eq!(start.own.to_lowercase(), "you play the crew of the ship");
            assert!(start.asked().1.contains("crew of the ship"));
            let book = begun([text, "", "", ""], &Value::Null);
            assert_eq!(book.stage.cast[0].who, "a thief");
        }
    }

    #[test]
    fn everything_can_be_skipped_also_without_a_model() {
        let book = begun([""; 4], &Value::Null);
        let own = book.stage.own().unwrap();
        assert!(NAMES.contains(&own.name.as_str()) && !own.stands.contains('{'));
        assert!(!book.stage.place.is_empty());
        assert_eq!(book.stage.cast.len(), 1);
    }

    #[test]
    fn a_story_without_a_place_does_not_begin_in_a_stock_place() {
        let place = |answers: [&str; 4], place: &str| {
            let book = begun(answers, &json!({ "place": place }));
            book.stage.place
        };
        let answers = ["Jem, a thief", "Mara", "", ""];
        assert!(
            Start::new(answers, FERRY, &mut Chance::from(5))
                .asked()
                .1
                .contains(FERRY)
        );
        for stock in ["the library of a castle", "a tavern", "an old inn", ""] {
            assert_eq!(place(answers, stock), FERRY, "{stock}");
        }
        assert_eq!(place(answers, "a raft on a lake"), "a raft on a lake");
        let reader = ["Jem, who works in the library", "Mara", "", ""];
        assert_eq!(place(reader, "the town library"), "the town library");
        let given = ["Jem", "Mara", "", "the castle library"];
        assert_eq!(place(given, "a raft"), "the castle library");
    }

    #[test]
    fn a_new_start_forgets_the_place_of_a_text_that_is_gone() {
        let mut book = Book::new("a");
        book.stage.place = "The castle library".into();
        let start = Start::new(["Jem", "Mara", "", ""], FERRY, &mut Chance::from(5));
        start.settle(&mut book);
        start.finish(&Value::Null, &mut book);
        assert_eq!(book.stage.place, FERRY);
    }
}
