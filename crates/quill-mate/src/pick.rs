use super::seeds::{NUDGES, draw};
use quill_book::book::{Book, By, Card, Owner};
use quill_book::chance::Chance;
use quill_book::words::{count, plain, told};

const MOST: usize = 3;
const SHORT: usize = 30;
const SILENT: usize = 8;
const NUDGE: f32 = 0.4;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    pub event: String,
    pub wishes: Vec<(String, String)>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Turn {
    pub speakers: Vec<String>,
    pub wishes: Vec<String>,
    pub lent: Vec<String>,
    pub nudge: String,
    pub plan: Plan,
}

fn is_free(card: &Card) -> bool {
    card.owner != Owner::Writer
}

fn named(book: &Book) -> Vec<String> {
    let Some(last) = book.pieces.last() else {
        return Vec::new();
    };
    let words = plain(&last.text);
    let cards = book.stage.cast.iter().filter(|card| is_free(card));
    let mut found: Vec<(usize, String)> = cards
        .filter_map(|card| Some((card.first_at(&words)?, card.name.clone())))
        .collect();
    found.sort();
    found.into_iter().map(|(_, name)| name).collect()
}

pub fn speakers(book: &Book, chance: &mut Chance) -> Vec<String> {
    let last = book.pieces.last();
    let is_short = last.is_none_or(|piece| count(&piece.text) <= SHORT);
    let most = if is_short { MOST - 1 } else { MOST };
    let mut found = named(book);
    found.truncate(most);
    let own = book.stage.own().filter(|card| card.is_here);
    let add = |found: &mut Vec<String>, card: Option<&Card>| {
        if let Some(card) = card.filter(|card| !found.contains(&card.name))
            && found.len() < most
        {
            found.push(card.name.clone());
        }
    };
    let is_called = !found.is_empty() && last.is_some_and(|piece| piece.by == By::Writer);
    if !is_called || chance.part() < 0.6 {
        add(&mut found, own);
    }
    let now = book.pieces.len();
    let others = book.stage.here().filter(|card| card.owner == Owner::Shared);
    let quiet = others.min_by_key(|card| card.last);
    let quiet = quiet.filter(|card| {
        now.saturating_sub(card.last) >= SILENT || found.is_empty() || chance.part() < 0.3
    });
    add(&mut found, quiet);
    found
}

pub fn nudge(book: &mut Book, speakers: &[String], chance: &mut Chance) -> String {
    if chance.part() > NUDGE || book.pieces.len() < 2 {
        return String::new();
    }
    let own = book.stage.of(Owner::Writer).next();
    let own = own.map_or("the other writer's character".into(), |card| {
        card.name.clone()
    });
    let is_other = |place: &usize| NUDGES[*place].needs > speakers.len();
    let others = (0..NUDGES.len()).filter(is_other);
    let others: Vec<usize> = others.collect();
    if book.used.len() + others.len() >= NUDGES.len() {
        let last = book.used.pop();
        book.used = last.into_iter().collect();
    }
    let used: Vec<usize> = book.used.iter().copied().chain(others).collect();
    let place = draw(chance, NUDGES.len(), &used);
    book.used.push(place);
    let name = |place: usize| speakers.get(place).map_or("", String::as_str);
    NUDGES[place]
        .text
        .replace("{a}", name(0))
        .replace("{b}", name(1))
        .replace("{w}", &own)
}

pub fn note_speakers(book: &mut Book) {
    let now = book.pieces.len();
    let Some(last) = book.pieces.last() else {
        return;
    };
    let words = plain(&told(&last.text));
    for card in &mut book.stage.cast {
        if card.is_named(&words) {
            card.last = now;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quill_book::samples::book;

    fn crowd() -> Book {
        let mut book = book();
        for name in ["Rook", "Odile", "Pim", "Ivo"] {
            book.stage.add(Card::new(name, Owner::Shared));
        }
        book
    }

    #[test]
    fn those_who_are_spoken_to_answer_first() {
        let mut book = crowd();
        book.add(
            By::Writer,
            "\"Where were you, Odile?\" Jem asks.",
            Vec::new(),
        );
        for seed in 0..40 {
            let found = speakers(&book, &mut Chance::from(seed));
            assert_eq!(found[0], "Odile");
            assert!(found.len() <= 2 && !found.contains(&"Jem".to_owned()));
        }
    }

    #[test]
    fn nobody_vanishes_and_never_do_all_speak() {
        let mut book = crowd();
        let mut chance = Chance::from(3);
        let mut heard: Vec<String> = Vec::new();
        for _ in 0..30 {
            book.add(
                By::Writer,
                "Jem waits and listens to the rain on the roof.",
                Vec::new(),
            );
            let found = speakers(&book, &mut chance);
            assert!((1..=MOST).contains(&found.len()), "{found:?}");
            book.add(
                By::Mate,
                &format!("{} nod.", found.join(" and ")),
                Vec::new(),
            );
            note_speakers(&mut book);
            heard.extend(found);
        }
        for name in ["Mara", "Tobin", "Rook", "Odile", "Pim", "Ivo"] {
            let count = heard.iter().filter(|known| *known == name).count();
            assert!(count >= 2, "{name} {count}");
        }
        let own = heard.iter().filter(|known| *known == "Mara").count();
        assert!(own >= 25, "{own}");
    }

    #[test]
    fn somebody_alone_has_nobody_who_answers() {
        let mut book = crowd();
        book.stage
            .cast
            .iter_mut()
            .skip(1)
            .for_each(|card| card.is_here = false);
        book.add(By::Writer, "Jem is alone.", Vec::new());
        assert!(speakers(&book, &mut Chance::from(1)).is_empty());
    }

    #[test]
    fn a_nudge_fits_to_the_people_who_act() {
        let mut book = crowd();
        for _ in 0..3 {
            book.add(By::Writer, "Jem waits.", Vec::new());
        }
        let mut chance = Chance::from(8);
        let names = ["Mara".to_owned()];
        let all: Vec<String> = (0..200)
            .map(|_| nudge(&mut book, &names, &mut chance))
            .filter(|text| !text.is_empty())
            .collect();
        assert!((50..110).contains(&all.len()));
        assert!(all.iter().all(|text| !text.contains(['{', '}'])));
        assert!(all.iter().any(|text| text.contains("Jem")));
        assert!(all.windows(2).all(|pair| pair[0] != pair[1]));
        for _ in 0..50 {
            let text = nudge(&mut book, &[], &mut chance);
            assert!(text.is_empty() || !text.starts_with(' '));
        }
    }
}
