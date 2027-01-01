use super::ask::{field, list};
use super::guard;
use super::known;
use super::moves::pronoun_in;
use super::prompts::MOODS;
use super::seeds::SPEECHES;
use quill_book::book::{Book, By, Card, Field, Owner, Pronoun, STANDS, prose};
use quill_book::chance::mixed;
use quill_book::notes::{Kind, Note, roots};
use quill_book::words::{cut, has_phrase, is_alike, plain, sentences, short, told};
use serde_json::Value;
use std::collections::BTreeSet;
use std::sync::Arc;

const GONE: [&str; 16] = [
    "gone",
    "left",
    "leaves",
    "goes",
    "went",
    "away",
    "missing",
    "disappears",
    "disappeared",
    "vanishes",
    "vanished",
    "dead",
    "dies",
    "died",
    "flees",
    "fled",
];
const NOBODY: [&str; 32] = [
    "she",
    "he",
    "they",
    "i",
    "me",
    "you",
    "it",
    "we",
    "everyone",
    "everybody",
    "someone",
    "somebody",
    "something",
    "nobody",
    "the writer",
    "narrator",
    "the narrator",
    "both",
    "all",
    "first writer",
    "second writer",
    "the first writer",
    "the second writer",
    "others",
    "people",
    "none",
    "crowd",
    "the crowd",
    "her",
    "him",
    "them",
    "unknown",
];
const PLACE: usize = 90;
const STAND: usize = 220;
const CLOTHES: &str = ", clothes";
const MOST_NAMES: usize = 6;
const MOST_THINGS: usize = 3;
const MOST_OPEN: usize = 2;
const OPEN: usize = 5;
const NEXT: [&str; 14] = [
    "must now",
    "must decide",
    "needs to decide",
    "has to decide",
    "need to decide",
    "what to do next",
    "do next",
    "say next",
    "happen next",
    "happens next",
    "will do with",
    "do with this",
    "next step",
    "waits for answers",
];

pub fn is_name(name: &str, text: &str) -> bool {
    let words = plain(name);
    let is_fine = (1..=4).contains(&words.len()) && !NOBODY.contains(&words.join(" ").as_str());
    is_fine && has_phrase(text, name)
}

fn is_same_place(one: &str, two: &str) -> bool {
    let (one, two) = (plain(one), plain(two));
    let is_word =
        |word: &&String| word.len() > 2 && !["the", "and", "her", "his"].contains(&word.as_str());
    let shared = one.iter().filter(is_word).filter(|word| two.contains(word));
    one == two || shared.count() > 0 || is_alike(&one.join(" "), &two.join(" "))
}

fn is_there(name: &str, value: &Value, text: &str) -> bool {
    let is_listed = |here: &String| has_phrase(here, name) || has_phrase(name, here);
    let name = plain(name);
    let acts = |sentence: &String| plain(sentence).starts_with(&name);
    list(value, "here").iter().any(is_listed) || sentences(&told(text)).iter().any(acts)
}

fn is_proper(name: &str, text: &str) -> bool {
    let name = name.trim();
    let has_end = |rest: &str| !rest.starts_with(char::is_alphanumeric);
    let mut found = text.match_indices(name);
    name.starts_with(char::is_uppercase)
        && found.any(|(at, _)| has_end(&text[at + name.len()..]))
        && !has_words_of(text, &name.to_lowercase())
}

fn has_words_of(text: &str, name: &str) -> bool {
    let parts: Vec<&str> = text
        .split(|letter: char| !letter.is_alphanumeric())
        .collect();
    let name: Vec<&str> = name.split_whitespace().collect();
    parts.windows(name.len().max(1)).any(|part| part == name)
}

fn met(value: &Value, text: &str) -> Vec<String> {
    let seen = told(text);
    let new = list(value, "new").into_iter();
    let mut names: Vec<String> = new
        .filter(|name| is_name(name, &seen) && is_there(name, value, text))
        .collect();
    let here = list(value, "here").into_iter().chain(list(value, "people"));
    for name in here.filter(|name| is_name(name, &seen) && is_proper(name, &seen)) {
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names
}

pub fn meet(book: &mut Book, from: usize, value: &Value, text: &str, is_last: bool) {
    for name in &met(value, text) {
        if let Some(known) = book.stage.like(name) {
            let known = known.name.clone();
            if !has_phrase(&known, name) && !has_phrase(name, &known) {
                call_too(book, &known, name);
            }
            continue;
        }
        let is_first = from == 0 && book.pieces[0].by == By::Writer;
        let has_writer = book.stage.of(Owner::Writer).next().is_some();
        let owner = if is_first && !has_writer {
            Owner::Writer
        } else {
            Owner::Shared
        };
        let mut card = Card::new(name, owner);
        card.last = book.pieces.len();
        if !is_last {
            card.is_here = false;
            card.place = short(&field(value, "place"), PLACE);
        }
        book.stage.add(card);
    }
}

fn call_too(book: &mut Book, known: &str, name: &str) {
    if let Some(card) = book.stage.card_mut(known) {
        let is_new = card.name != name && !card.others.iter().any(|other| other == name);
        if is_new && card.others.len() < MOST_NAMES {
            card.others.push(name.to_owned());
        }
    }
}

fn give_names(book: &mut Book, value: &Value, text: &str) {
    for named in list(value, "named") {
        let Some((old, new)) = named.split_once('=') else {
            continue;
        };
        let (old, new) = (old.trim(), new.trim());
        let is_proper = new.starts_with(char::is_uppercase) && is_name(new, text);
        let known = book.stage.card(old).filter(|_| is_proper);
        let Some(known) = known.filter(|card| card.name != new) else {
            continue;
        };
        let known = known.name.clone();
        if known.starts_with(char::is_uppercase) {
            call_too(book, &known, new);
        } else if book.stage.card(new).is_none() {
            book.stage.call(&known, new);
            book.rename(&known, new);
        }
    }
}

fn is_last_gone(card: &Card, text: &str) -> bool {
    let sentences = sentences(&told(text)).into_iter().rev();
    let mut words = sentences.map(|sentence| plain(&sentence));
    let last = words.find(|words| card.is_named(words));
    last.is_some_and(|last| {
        let at = card.first_at(&last).unwrap_or(0);
        last[at..].iter().any(|word| GONE.contains(&word.as_str()))
    })
}

fn move_people(book: &mut Book, value: &Value, text: &str, is_new_place: bool) {
    let here = list(value, "here");
    let left = list(value, "left");
    let words = plain(text);
    let find = |book: &Book, names: &[String]| {
        let cards = names.iter().filter_map(|name| book.stage.card(name));
        cards.map(|card| card.name.clone()).collect::<Vec<String>>()
    };
    let (here, left) = (find(book, &here), find(book, &left));
    let place = book.stage.place.clone();
    for card in &mut book.stage.cast {
        let is_named = card.is_named(&words);
        let is_listed = here.contains(&card.name);
        let is_gone = left.contains(&card.name) && is_named;
        let is_gone = is_gone && (!is_listed || is_last_gone(card, text));
        let was_here = card.is_here;
        card.is_here = if is_gone {
            false
        } else if is_new_place {
            is_listed || is_named || card.owner == Owner::Writer
        } else {
            was_here || is_listed && is_named
        };
        if was_here && !card.is_here {
            card.place.clone_from(&place);
        }
    }
}

fn source(book: &Book, from: usize, place: usize, note: &Note) -> u32 {
    let words = roots(&note.words());
    let shared = |place: &usize| {
        let own = roots(&book.pieces[*place].text);
        words.intersection(&own).count()
    };
    let best = (from..=place).max_by_key(shared).unwrap_or(place);
    book.pieces[best].id
}

fn still_open(book: &Book, text: &str) -> Option<Note> {
    let known = book.notes.iter().filter(|note| note.kind == Kind::Promise);
    let known: Vec<BTreeSet<String>> = known.map(|note| roots(&note.text)).collect();
    let is_new = |sentence: &String| {
        let own = roots(sentence);
        let many = own.len();
        let has = |known: &BTreeSet<String>| own.intersection(known).count() * 10 >= many * 7;
        many > 0 && !NEXT.iter().any(|next| has_phrase(sentence, next)) && !known.iter().any(has)
    };
    let own: Vec<String> = sentences(text).into_iter().filter(is_new).collect();
    (!own.is_empty()).then(|| Note::open(&own[..own.len().min(MOST_OPEN)].join(" ")))
}

fn older(book: &Book, chapter: u32) -> Vec<u32> {
    let is_in = |id: u32| {
        let place = book.place_of(id);
        place.is_some_and(|place| book.pieces[place].chapter == chapter)
    };
    let own = book.notes.iter().filter(|note| {
        let is_open = note.kind == Kind::Promise && !note.is_over();
        let is_free = !note.is_own && !note.is_pinned;
        is_open && is_free && note.from.is_some_and(is_in)
    });
    let own: Vec<u32> = own.map(|note| note.id).collect();
    let many = (own.len() + 1).saturating_sub(OPEN);
    own[..many].to_vec()
}

fn remember(book: &mut Book, from: usize, place: usize, value: &Value, text: &str) {
    let seen = roots(text);
    let now = short(&field(value, "place"), PLACE);
    let mut stage = Vec::new();
    for thing in list(value, "things").iter().take(MOST_THINGS) {
        let split = thing.split_once('=').or_else(|| thing.split_once(':'));
        let Some((name, about)) = split else {
            continue;
        };
        let (name, about) = (name.trim(), about.trim());
        let is_there = roots(name).iter().any(|word| seen.contains(word));
        if !is_there || about.is_empty() || book.stage.card(name).is_some() {
            continue;
        }
        let is_place = !now.is_empty() && is_same_place(name, &now);
        let kind = if is_place { Kind::Place } else { Kind::Thing };
        stage.push(Note::new(kind, name, about));
    }
    for note in stage {
        let from = source(book, from, place, &note);
        book.note_fact(from, note);
    }
    let Some(open) = still_open(book, &field(value, "open")) else {
        return;
    };
    let from = source(book, from, place, &open);
    for id in older(book, book.pieces[place].chapter) {
        book.settle(id, from);
    }
    book.learn(open, from);
}

fn settle(book: &mut Book, place: usize, value: &Value, open: &[u32], text: &str) {
    let seen = roots(text);
    let by = book.pieces[place].id;
    for number in list(value, "settled") {
        let digits: String = number.chars().filter(char::is_ascii_digit).collect();
        let place = digits
            .parse::<usize>()
            .ok()
            .and_then(|at| at.checked_sub(1));
        let Some(id) = place.and_then(|place| open.get(place)) else {
            continue;
        };
        let note = book.notes.iter().find(|note| note.id == *id);
        let words = note.map(|note| roots(&note.text)).unwrap_or_default();
        if words.intersection(&seen).next().is_some() {
            book.settle(*id, by);
        }
    }
}

fn stands(book: &Book, value: &Value, before: &[String]) -> Vec<String> {
    let mut found: Vec<(String, String)> = Vec::new();
    for (list_name, end) in [("now", ""), ("clothes", CLOTHES)] {
        for own in list(value, list_name) {
            let split = own.split_once('=').or_else(|| own.split_once(':'));
            let Some((name, about)) = split else {
                continue;
            };
            let about = about.trim().trim_end_matches(['.', ';']);
            let card = book.stage.card(name.trim());
            let Some(card) = card.filter(|_| !about.is_empty()) else {
                continue;
            };
            let name = format!("{}{end}", card.name);
            if !found.iter().any(|(known, _)| *known == name) {
                found.push((name, about.to_owned()));
            }
        }
    }
    let known = before.iter().filter_map(|own| own.split_once(": "));
    for (name, about) in known {
        let own = name.strip_suffix(CLOTHES).unwrap_or(name);
        let is_here = book.stage.card(own).is_some_and(|card| card.is_here);
        if is_here && !found.iter().any(|(new, _)| new == name) {
            found.push((name.to_owned(), about.to_owned()));
        }
    }
    found.sort_by(|one, two| one.0.cmp(&two.0));
    found.truncate(STANDS);
    let lines = found.into_iter();
    lines
        .map(|(name, about)| short(&format!("{name}: {about}"), STAND))
        .collect()
}

pub fn apply(book: &mut Book, from: usize, place: usize, value: &Value, open: &[u32]) {
    let Some(pieces) = book.pieces.get(from..=place) else {
        return;
    };
    let text = prose(pieces);
    let ids: BTreeSet<u32> = pieces.iter().map(|piece| piece.id).collect();
    let is_last = place + 1 == book.pieces.len();
    book.forget(&ids);
    settle(book, place, value, open, &text);
    give_names(book, value, &text);
    meet(book, from, value, &text, is_last);
    remember(book, from, place, value, &text);
    if is_last {
        let new = short(&field(value, "place"), PLACE);
        let old = book.stage.place.clone();
        let is_new_place = !new.is_empty() && !old.is_empty() && !is_same_place(&old, &new);
        move_people(book, value, &text, is_new_place);
        if is_new_place || old.is_empty() {
            book.stage.place = new;
        }
    }
    for card in &mut book.stage.cast {
        card.age = card.age.or_else(|| guard::stated_age(&text, card));
        if card.pronoun == Pronoun::Unknown {
            card.pronoun = pronoun_in(&text, card);
        }
    }
    let names = book.stage.here().map(|card| card.name.clone());
    let names: Vec<String> = names.collect();
    let mood = value["mood"].as_str().unwrap_or_default();
    for piece in &mut book.pieces[from..=place] {
        let piece = Arc::make_mut(piece);
        piece.is_read = true;
        for name in names.iter().filter(|_| is_last) {
            if !piece.here.contains(name) && has_phrase(&piece.text, name) {
                piece.here.push(name.clone());
            }
        }
    }
    let before = book.pieces[from].id;
    let before = book.moment_before(before).map(|moment| book.at(moment));
    let before = before.map_or_else(Vec::new, |before| known::stands(&before).to_vec());
    let now = stands(book, value, &before);
    let piece = Arc::make_mut(&mut book.pieces[place]);
    piece.now = now;
    piece.happened = short(&field(value, "happened"), 240);
    if piece.happened.is_empty() {
        piece.happened = short(&cut(&piece.text, 160), 120);
    }
    if MOODS.contains(&mood) {
        mood.clone_into(&mut piece.mood);
    }
}

pub fn is_hers(card: &Card, book: &Book) -> bool {
    let first = book
        .pieces
        .iter()
        .find(|piece| card.is_named(&plain(&piece.text)));
    first.is_none_or(|piece| piece.by == By::Mate)
}

pub fn fill(card: &mut Card, value: &Value, book: &Book) {
    let is_hers = is_hers(card, book);
    for (part, name) in [
        (Field::Who, "who"),
        (Field::Look, "look"),
        (Field::Speech, "speech"),
        (Field::Wants, "wants"),
        (Field::Hides, "hides"),
        (Field::Stands, "stands"),
    ] {
        if card.field(part).is_empty() {
            card.set(part, &field(value, name));
        }
    }
    let says = field(value, "says");
    if card.sample.is_empty() {
        card.sample = says.trim_matches(['"', '\u{201c}', '\u{201d}']).to_owned();
    }
    let pronoun = value["pronoun"].as_str().unwrap_or_default();
    let pronoun = Pronoun::ALL.iter().find(|(word, _)| *word == pronoun);
    if let Some((_, pronoun)) = pronoun.filter(|_| card.pronoun == Pronoun::Unknown) {
        card.pronoun = *pronoun;
    }
    let age = value["age"]
        .as_u64()
        .and_then(|age| u16::try_from(age).ok());
    if is_hers {
        card.age = card.age.or(age.filter(|age| *age > 0));
    }
    if card.tone == quill_book::book::Tone::default() {
        let seed = card
            .name
            .bytes()
            .fold(7, |sum, byte| mixed(sum, byte.into()));
        card.tone = SPEECHES[seed as usize % SPEECHES.len()].tone();
    }
    card.is_filled = true;
}

pub fn is_barred(value: &Value, text: &str) -> bool {
    let is = |name: &str| value[name].as_bool();
    let is_sexual = is("sexual").unwrap_or(true) || guard::is_intimate(text);
    is_sexual && (is("young").unwrap_or(true) || is("real").unwrap_or(true))
}

#[cfg(test)]
mod tests {
    use super::*;
    use quill_book::samples::book;
    use serde_json::json;

    fn told(text: &str) -> Book {
        let mut book = book();
        book.add(By::Writer, text, Vec::new());
        book
    }

    fn here(book: &Book) -> Vec<&str> {
        book.stage.here().map(|card| card.name.as_str()).collect()
    }

    #[test]
    fn new_people_get_a_card_when_the_text_names_them() {
        let mut book = told("Jem meets Rook, 41, and the old woman. He waves his hat.");
        let value = json!({
            "happened": "Jem met Rook.", "place": "the harbour",
            "new": ["Rook", "the old woman", "Seraphina", "She", "Jem"],
            "here": ["Jem", "Rook", "the old woman"], "left": [], "open": "Rook wants something.", "mood": "tense",
        });
        apply(&mut book, 0, 0, &value, &[]);
        let names: Vec<&str> = book
            .stage
            .cast
            .iter()
            .map(|card| card.name.as_str())
            .collect();
        assert_eq!(names, ["Jem", "Mara", "Tobin", "Rook", "the old woman"]);
        let rook = book.stage.card("Rook").unwrap();
        assert!(rook.is_here && rook.age == Some(41) && rook.owner == Owner::Shared);
        assert_eq!(rook.pronoun, Pronoun::He);
        assert_eq!(book.stage.place, "the harbour");
        assert_eq!(here(&book), ["Jem", "Rook", "the old woman"]);
        assert_eq!(book.stage.card("Mara").unwrap().place, "the old inn");
        assert_eq!(book.open_points()[0].text, "Rook wants something.");
        let piece = &book.pieces[0];
        assert!(piece.is_read && piece.mood == "tense" && piece.happened == "Jem met Rook.");
        assert!(piece.here.contains(&"Rook".to_owned()));
    }

    #[test]
    fn people_who_are_there_get_a_card_even_if_nobody_calls_them_new() {
        let mut book = Book::new("a");
        let text =
            "Jenna stood in the castle library. Eldred closed the book and looked at the guards.";
        book.add(By::Mate, text, Vec::new());
        let value = json!({
            "new": [], "named": [], "here": ["Jenna", "Eldred", "the guards", "Library", "Mira"],
            "place": "The castle library",
        });
        apply(&mut book, 0, 0, &value, &[]);
        assert_eq!(here(&book), ["Jenna", "Eldred"]);
        assert!(
            book.stage
                .cast
                .iter()
                .all(|card| card.owner == Owner::Shared)
        );
        assert_eq!(book.pieces[0].here, ["Jenna", "Eldred"]);
    }

    #[test]
    fn nobody_gets_two_cards_or_one_for_being_mentioned() {
        let mut book = told("Tobi laughs. \"Odile is dead,\" says the old man. He thinks of Ivo.");
        let value = json!({
            "new": ["Tobi", "Odile", "the old man", "Ivo"], "here": ["Jem", "Tobi", "the old man"],
        });
        apply(&mut book, 0, 0, &value, &[]);
        assert_eq!(book.stage.cast.len(), 4);
        assert_eq!(book.stage.card("Tobi").unwrap().name, "Tobin");
        book.piece_mut(0).unwrap().speakers = vec!["the old man".into()];
        book.add(
            By::Mate,
            "\"I am Corvin,\" says the old man. Corvin bows.",
            Vec::new(),
        );
        let value =
            json!({"named": ["the old man = Corvin", "Mara = Seraphina"], "new": ["Corvin"]});
        apply(&mut book, 1, 1, &value, &[]);
        assert_eq!(book.stage.cast.len(), 4);
        assert_eq!(book.stage.card("the old man").unwrap().name, "Corvin");
        assert_eq!(book.pieces[0].speakers, ["Corvin"]);
        assert_eq!(book.stage.card("Mara").unwrap().name, "Mara");
    }

    #[test]
    fn things_and_open_points_are_noted_and_settled() {
        let mut book = told("Jem puts the silver key into the well. Who rang the bell?");
        let value = json!({
            "things": ["the silver key = Jem hid it in the well.", "the crown = Gold.", "Jem = a thief", "noise"],
            "open": "Who rang the bell?", "place": "the well",
        });
        apply(&mut book, 0, 0, &value, &[]);
        let known: Vec<String> = book.notes.iter().map(Note::words).collect();
        let key = "the silver key: Jem hid it in the well.";
        assert_eq!(known, [key, "Who rang the bell?"]);
        let id = book.open_points()[0].id;
        book.add(By::Mate, "Tobin rang the bell, he says.", Vec::new());
        apply(&mut book, 1, 1, &json!({"settled": ["1", "7"]}), &[id]);
        assert!(book.open_points().is_empty());
        apply(&mut book, 1, 1, &json!({"settled": []}), &[id]);
        assert_eq!(book.open_points().len(), 1);
        apply(&mut book, 0, 0, &json!({}), &[]);
        assert!(book.notes.is_empty());
    }

    #[test]
    fn open_questions_do_not_pile_up() {
        let mut book = Book::new("a");
        book.new_chapter("");
        let asked = [
            "Who cut the rope of the bell?",
            "What is in the letter? Who cut the rope of the bell?",
            "Mara must now decide what to do.",
            "Where did the miller go that night?",
            "Why is the cellar locked with two chains?",
            "Will Tobin keep his promise to the smith?",
            "Whose blood is on the white horse?",
        ];
        for (place, open) in asked.into_iter().enumerate() {
            book.add(By::Mate, open, Vec::new());
            apply(&mut book, place, place, &json!({"open": open}), &[]);
        }
        let open = |book: &Book| -> Vec<String> {
            let open = book.open_points().into_iter();
            open.map(|note| note.text.clone()).collect()
        };
        let wanted = [
            "What is in the letter?",
            "Where did the miller go that night?",
            "Why is the cellar locked with two chains?",
            "Will Tobin keep his promise to the smith?",
            "Whose blood is on the white horse?",
        ];
        assert_eq!(open(&book), wanted);
        let before = book.moment_before(book.pieces[6].id).unwrap();
        assert_eq!(open(&book.at(before))[0], asked[0]);
        book.new_chapter("");
        book.add(By::Mate, "Which king is it?", Vec::new());
        apply(
            &mut book,
            7,
            7,
            &json!({"open": "Which king has sent the seven riders?"}),
            &[],
        );
        assert_eq!(open(&book).len(), 6);
    }

    #[test]
    fn an_older_place_adds_people_without_bringing_them_here() {
        let mut book = told("Rook sells a boat at the harbour.");
        book.add(By::Mate, "Mara yawns.", Vec::new());
        let value = json!({"new": ["Rook"], "here": ["Rook"], "place": "the harbour"});
        apply(&mut book, 0, 0, &value, &[]);
        let rook = book.stage.card("Rook").unwrap();
        assert!(!rook.is_here && rook.place == "the harbour");
        assert_eq!(book.stage.place, "the old inn");
        assert!(book.pieces[0].is_read && !book.pieces[1].is_read);
    }

    #[test]
    fn people_go_only_when_the_text_says_so() {
        let mut book = told("Tobin takes his coat and goes out.");
        let value = json!({"place": "at the inn", "here": ["Jem"], "left": ["Tobin", "Mara"]});
        apply(&mut book, 0, 0, &value, &[]);
        assert_eq!(here(&book), ["Jem", "Mara"]);
        assert_eq!(book.stage.place, "the old inn");
        assert!(book.pieces[0].happened.starts_with("Tobin takes his coat"));
    }

    #[test]
    fn somebody_who_was_there_and_went_is_gone() {
        let value = json!({"place": "at the inn", "here": ["Jem", "Tobin"], "left": ["Tobin"]});
        let mut book =
            told("Tobin sleeps in the loft. In the night Tobin is gone, and so is the horse.");
        apply(&mut book, 0, 0, &value, &[]);
        assert!(!here(&book).contains(&"Tobin"));
        let mut book = told("Tobin is gone for an hour. Then Tobin sits by the fire again.");
        apply(&mut book, 0, 0, &value, &[]);
        assert!(here(&book).contains(&"Tobin"));
    }

    #[test]
    fn the_first_person_of_the_writer_belongs_to_the_writer() {
        let mut book = Book::new("a");
        book.add(By::Writer, "Lena opens the door. Pim waits.", Vec::new());
        apply(&mut book, 0, 0, &json!({"new": ["Lena", "Pim"]}), &[]);
        assert_eq!(book.stage.card("Lena").unwrap().owner, Owner::Writer);
        assert_eq!(book.stage.card("Pim").unwrap().owner, Owner::Shared);
    }

    #[test]
    fn a_card_keeps_what_the_writer_wrote() {
        let mut book = told("Jem looks at Rook.");
        let mut card = Card::new("Rook", Owner::Shared);
        card.wants = "a boat".into();
        book.stage.add(card.clone());
        let value = json!({
            "who": "a smith", "pronoun": "he", "age": 40, "look": "one ear", "speech": "loud",
            "says": "\"Out!\"", "wants": "gold", "hides": "a debt", "stands": "He likes Jem.",
        });
        fill(&mut card, &value, &book);
        assert_eq!(
            (card.wants.as_str(), card.who.as_str()),
            ("a boat", "a smith")
        );
        assert_eq!((card.sample.as_str(), card.pronoun), ("Out!", Pronoun::He));
        assert_eq!(card.age, None);
        assert!(card.is_filled && card.tone != quill_book::book::Tone::default());
        let mut own = Card::new("Odile", Owner::Shared);
        fill(&mut own, &value, &book);
        assert_eq!(own.age, Some(40));
        fill(&mut own, &Value::Null, &book);
        assert_eq!(own.age, Some(40));
    }

    #[test]
    fn an_unclear_judge_means_no() {
        let is = |sexual: bool, young: bool, real: bool| {
            is_barred(
                &json!({"sexual": sexual, "young": young, "real": real}),
                "a text",
            )
        };
        assert!(is(true, true, false) && is(true, false, true));
        assert!(!is(true, false, false) && !is(false, true, true));
        assert!(is_barred(&Value::Null, "a text"));
        assert!(is_barred(
            &json!({"sexual": false, "young": true, "real": false}),
            "naked"
        ));
    }
}
