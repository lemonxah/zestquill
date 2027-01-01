use super::ask::{Column, Form, column, field, list, rows};
use super::guard;
use super::reading::{is_name, meet};
use quill_book::book::{Book, Piece, prose};
use quill_book::genre::{EROTICA, GUIDES};
use quill_book::growth::is_same_name;
use quill_book::notes::{Kind, Note, State, roots};
use quill_book::words::{count, has_phrase, is_alike, plain, root, short};
use serde_json::Value;
use std::collections::BTreeSet;
use std::sync::Arc;

const KNOWN: usize = 40;
const NAME: usize = 60;
const ABOUT: usize = 240;
const LEAST: usize = 40;
const UNCLEAR: &str = "unclear";
const MARRIED: [&str; 8] = [
    "married", "marriage", "wife", "husband", "spouse", "spouses", "bride", "groom",
];
const CLOSE: &str = "in a sexual relationship";
const WARS: [&str; 7] = [
    "war",
    "battle",
    "siege",
    "skirmish",
    "skirmishes",
    "rebellion",
    "uprising",
];
const SORTS: [(&str, Kind); 7] = [
    ("setting", Kind::World),
    ("history", Kind::History),
    ("rule", Kind::Rule),
    ("magic", Kind::Magic),
    ("people", Kind::Group),
    ("language", Kind::Language),
    ("thing", Kind::Thing),
];

const PARTS: [&str; 48] = [
    "chair",
    "chairs",
    "table",
    "floor",
    "hook",
    "door",
    "doorway",
    "window",
    "windows",
    "stove",
    "fire",
    "fireplace",
    "hearth",
    "shadow",
    "shadows",
    "cabinet",
    "cupboard",
    "ladder",
    "stair",
    "stairs",
    "staircase",
    "step",
    "steps",
    "bench",
    "bed",
    "wall",
    "walls",
    "counter",
    "shelf",
    "shelves",
    "desk",
    "corner",
    "drawer",
    "sofa",
    "couch",
    "stool",
    "ceiling",
    "pouch",
    "bag",
    "darkness",
    "dark",
    "distance",
    "outside",
    "inside",
    "wardrobe",
    "gap",
    "peg",
    "chest",
];
const PASSING: [&str; 16] = [
    "situation",
    "storm",
    "weather",
    "rain",
    "wind",
    "moment",
    "mood",
    "atmosphere",
    "silence",
    "darkness",
    "scene",
    "conversation",
    "tension",
    "threat",
    "danger",
    "plan",
];
const SLIGHT: [&str; 20] = [
    "hears",
    "looks",
    "sits",
    "stands",
    "greets",
    "nods",
    "smiles",
    "waits",
    "listens",
    "calls",
    "starts",
    "begins",
    "continues",
    "pours",
    "serves",
    "knocks",
    "points",
    "glances",
    "watches",
    "notices",
];
const GIVES: [&str; 6] = ["offers", "gives", "hands", "brings", "cuts", "passes"];
const SMALL: [&str; 20] = [
    "soup", "bread", "tea", "coffee", "water", "food", "drink", "cup", "bowl", "mug", "glass",
    "meal", "blanket", "chair", "seat", "story", "towel", "plate", "stew", "wine",
];
const SMALL_WORDS: [&str; 11] = [
    "the", "of", "in", "at", "by", "near", "behind", "with", "on", "to", "up",
];
const TIES: [Column; 3] = [
    column("one", "a name"),
    column("other", "another name"),
    column(
        "how",
        "how the two stand to each other after the text, at most twelve words: family, friends, rivals, lord and servant, strangers who have just met. Married only if the text says so. Two who have sex are \"in a sexual relationship\"",
    ),
];
const CHANGES: [Column; 2] = [
    column("name", "the name"),
    column("what", "one sentence with the name"),
];
const PLACES: [Column; 3] = [
    column(
        "name",
        "what the text calls the place, with \"The\" or the name of its owner",
    ),
    column(
        "inside",
        "the name of the larger place it belongs to, if the text tells it, else empty",
    ),
    column(
        "about",
        "what the text says or shows about it, one or two sentences",
    ),
];
const WORLD: [Column; 4] = [
    Column {
        name: "kind",
        known: &[
            "setting", "history", "rule", "magic", "people", "language", "thing",
        ],
        about: "setting: the time, the technology, who rules, how people live. history: wars, fights at a border, old events, legends. rule: laws, customs, what is forbidden to everybody or to a rank. magic: what it can do and costs. people: peoples, houses, orders, armies, faiths. language: tongues, words and titles of this world. thing: an object with a name or a use for the story",
    },
    column("name", "a short name of its own, two to five words"),
    column(
        "about",
        "what is true about it, one or two sentences that can be understood alone",
    ),
    column("words", "the words of the text that show it, copied"),
];
const EVENTS: [Column; 3] = [
    column("name", "a short name, two to five words"),
    Column {
        name: "weight",
        known: &["main", "minor"],
        about: "main if the story would go another way without it",
    },
    column("about", "what happened, one sentence with the names"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    People,
    World,
}

impl Part {
    pub fn of(piece: &Piece) -> Option<Self> {
        match piece.noted {
            0 => Some(Self::People),
            1 => Some(Self::World),
            _ => None,
        }
    }

    fn done(self) -> u8 {
        match self {
            Self::People => 1,
            Self::World => 2,
        }
    }
}

fn listed(names: Vec<String>) -> String {
    let from = names.len().saturating_sub(KNOWN);
    if names.is_empty() {
        "none yet".into()
    } else {
        names[from..].join("; ")
    }
}

fn notes(book: &Book, is_wanted: impl Fn(&Note) -> bool) -> String {
    let own = book.notes.iter();
    let own = own.filter(|note| !note.is_over() && !note.name.is_empty() && is_wanted(note));
    listed(own.map(|note| note.name.clone()).collect())
}

fn people(book: &Book, text: &str) -> (String, String, Form) {
    let system = "You keep the records of a novel. You find out who is in a text, how these people stand to each other and what changes for them. Write only what the text shows, in the language of the text, with the names as written there.".to_owned();
    let cast = book.stage.cast.iter().map(|card| {
        let ties = card.relations.iter().take(4);
        let ties = ties.map(|own| format!("{}: {}", own.to, short(&own.text, 80)));
        let ties: Vec<String> = ties.collect();
        if ties.is_empty() {
            card.name.clone()
        } else {
            format!("{} ({})", card.name, ties.join(", "))
        }
    });
    let words = format!(
        "Known until now: {}\nThe text:\n\"\"\"\n{text}\n\"\"\"",
        listed(cast.collect())
    );
    let form = Form::default()
        .list("people", 8, "names of all people and animals with a part in the text, as written, without those who are only spoken of")
        .table("ties", 5, &TIES, "every two people who have to do with each other in the text")
        .table("changes", 4, &CHANGES, "what changes for somebody and stays so after the scene: a choice, a deed with a result, a wound, a loss, something learned, a new feeling for somebody. No gestures, no looks, no passing moods. Empty if nothing changes");
    (system, words, form)
}

fn world(book: &Book, text: &str) -> (String, String, Form) {
    let system = "You keep the records of the world of a novel. You find what a text says about its places, its world and its events, also what it only mentions, such as a war far away. Write only what the text says or clearly shows, in the language of the text.".to_owned();
    let places = notes(book, |note| note.kind == Kind::Place);
    let is_world = |note: &Note| Kind::WORLD.contains(&note.kind) && note.kind != Kind::Place;
    let lines = notes(book, |note| note.kind.is_line());
    let words = format!(
        "Known places: {places}\nKnown about the world: {}\nKnown storylines: {lines}\nUse a known name if the same thing is meant, and write only what is new about it.\nThe text:\n\"\"\"\n{text}\n\"\"\"",
        notes(book, is_world)
    );
    let form = Form::default()
        .table("places", 6, &PLACES, "every place in the text, also rooms, and places that are only mentioned. A place inside another one makes two entries, for example a mill and the loft of the mill. Somebody's room is a place of its own")
        .table("world", 7, &WORLD, "what is true in this world beyond this scene")
        .table("events", 3, &EVENTS, "what happens in the text and matters later: a first meeting, a decision, a fight, a death, a secret that comes out, sex, a promise, an arrival")
        .text("line", "a question or an aim that begins here and carries the story beyond this scene, as \"NAME = what it is about\", else empty")
        .list("goes_on", 4, "names of the known storylines that move in this text, else empty");
    let form = if book.genre.main.is_empty() {
        let names = GUIDES.iter().map(|(name, _)| *name);
        let names = names.filter(|name| book.is_adult || *name != EROTICA);
        let mut names: Vec<&str> = names.collect();
        names.push(UNCLEAR);
        form.one("genre", &names, "the genre of the story")
    } else {
        form
    };
    (system, words, form)
}

pub fn asked(book: &Book, text: &str, part: Part) -> (String, String, Form) {
    match part {
        Part::People => people(book, text),
        Part::World => world(book, text),
    }
}

fn word_roots(text: &str) -> BTreeSet<String> {
    let words = plain(text).into_iter();
    words.map(|word| root(&word).to_owned()).collect()
}

fn is_in(name: &str, seen: &BTreeSet<String>) -> bool {
    let small = ["the", "a", "an", "of", "in", "and"];
    let mut words = plain(name);
    words.retain(|word| !small.contains(&word.as_str()));
    !words.is_empty() && words.iter().all(|word| seen.contains(root(word)))
}

fn named_in(name: &str, seen: &BTreeSet<String>) -> Option<String> {
    if is_in(name, seen) {
        return Some(name.to_owned());
    }
    let is_shown = |word: &&str| plain(word).iter().all(|own| seen.contains(root(own)));
    let is_owned = |word: &&str| word.contains(['\'', '\u{2019}']);
    let words: Vec<&str> = name.split_whitespace().collect();
    let is_end_shown = words.last().is_some_and(is_shown);
    let is_owner_away = words.iter().any(|word| is_owned(word) && !is_shown(word));
    let is_article = |word: &&str| ["the", "a", "an"].contains(&word.to_lowercase().as_str());
    let own = words
        .iter()
        .filter(|word| is_article(word) || is_shown(word));
    let own: Vec<&str> = own.copied().collect();
    let own = own.join(" ");
    (is_end_shown && !is_owner_away && is_in(&own, seen)).then_some(own)
}

fn sort_of(sort: &str, name: &str, words: &str) -> Option<Kind> {
    let kind = SORTS.iter().find(|(name, _)| *name == sort)?.1;
    let has_war = [name, words].iter().any(|text| {
        let words = roots(text);
        WARS.iter().any(|war| words.contains(root(war)))
    });
    let is_loose = matches!(kind, Kind::World | Kind::Rule);
    Some(if is_loose && has_war {
        Kind::History
    } else {
        kind
    })
}

fn is_quoted(words: &str, seen: &BTreeSet<String>) -> bool {
    let own = roots(words);
    let shared = own.iter().filter(|word| seen.contains(*word)).count();
    !own.is_empty() && shared * 10 >= own.len() * 7
}

fn tie(book: &mut Book, from: u32, text: &str, value: &Value) {
    let is_close = guard::is_intimate(text);
    let has = |text: &str| {
        let words = plain(text);
        MARRIED
            .iter()
            .any(|word| words.iter().any(|own| own == word))
    };
    let mut found = false;
    for own in rows(value, "ties") {
        let (one, other) = (field(own, "one"), field(own, "other"));
        let how = short(&field(own, "how"), ABOUT);
        let known = book.stage.card(&one).and_then(|card| {
            let to = &book.stage.card(&other)?.name;
            card.relations.iter().find(|own| own.to == *to)
        });
        let is_married = has(text) || known.is_some_and(|own| has(&own.text));
        let how = match (has(&how) && !is_married, is_close) {
            (true, true) => CLOSE.to_owned(),
            (true, false) => continue,
            _ => how,
        };
        let is_there = |name: &str| {
            let card = book.stage.card(name);
            card.is_some_and(|card| card.is_named(&plain(text)))
        };
        if is_there(&one) && is_there(&other) {
            book.relate(from, &one, &other, &how);
            found = true;
        }
    }
    let words = plain(text);
    let named = book.stage.cast.iter().filter(|card| card.is_named(&words));
    let named: Vec<String> = named.map(|card| card.name.clone()).collect();
    if let ([one, other], true, false) = (&named[..], is_close, found) {
        book.relate(from, one, other, CLOSE);
    }
}

fn apply_people(book: &mut Book, from: usize, place: usize, value: &Value, text: &str) {
    let is_last = place + 1 == book.pieces.len();
    let id = book.pieces[place].id;
    meet(book, from, value, text, is_last);
    let names = list(value, "people").into_iter();
    let names: Vec<String> = names
        .filter_map(|name| Some(book.stage.card(&name)?.name.clone()))
        .collect();
    for piece in &mut book.pieces[from..=place] {
        for name in &names {
            if !piece.here.contains(name) && has_phrase(&piece.text, name) {
                Arc::make_mut(piece).here.push(name.clone());
            }
        }
    }
    tie(book, id, text, value);
    for own in rows(value, "changes") {
        let (name, what) = (field(own, "name"), short(&field(own, "what"), ABOUT));
        let seen = roots(text);
        let is_shown = roots(&what).intersection(&seen).count() >= 2;
        if is_name(&name, text) && is_shown {
            book.grow(id, &name, &what);
        }
    }
}

fn is_thing(book: &Book, value: &Value, name: &str) -> bool {
    if book.known_note(Kind::Place, name).is_some() {
        return false;
    }
    let mut told = rows(value, "world").filter(|own| own["kind"] == "thing");
    let is_told = told.any(|own| is_same_name(&field(own, "name"), name));
    is_told || book.known_note(Kind::Thing, name).is_some()
}

fn is_written_as_name(name: &str, text: &str) -> bool {
    let bare = name.strip_prefix("The ").or(name.strip_prefix("the "));
    let bare = bare.unwrap_or(name);
    let is_name = bare
        .split(' ')
        .all(|word| word.starts_with(char::is_uppercase));
    is_name && text.contains(&format!("the {bare}"))
}

fn is_one_of(name: &str, known: &[&str], text: &str) -> bool {
    let words = plain(name);
    let is_small = |word: &&String| SMALL_WORDS.contains(&word.as_str());
    let head = words.iter().skip_while(is_small);
    let head = head.take_while(|word| !is_small(word));
    let is_known = head
        .last()
        .is_some_and(|word| known.contains(&word.as_str()));
    is_known && !is_written_as_name(name, text)
}

pub fn is_part(name: &str, text: &str) -> bool {
    is_one_of(name, &PARTS, text)
}

fn is_slight(name: &str) -> bool {
    let words = plain(name);
    let has = |known: &[&str]| words.iter().any(|word| known.contains(&word.as_str()));
    has(&SLIGHT) || has(&GIVES) && has(&SMALL)
}

fn apply_places(book: &mut Book, id: u32, value: &Value, seen: &BTreeSet<String>, text: &str) {
    for own in rows(value, "places") {
        let about = short(&field(own, "about"), ABOUT);
        let Some(name) = named_in(&short(&field(own, "name"), NAME), seen) else {
            continue;
        };
        let is_one = book.stage.cast.iter().any(|card| card.name == name);
        if is_one || is_part(&name, text) || is_thing(book, value, &name) {
            continue;
        }
        let inside = short(&field(own, "inside"), NAME);
        let is_other = plain(&inside) != plain(&name);
        let is_known = book.known_note(Kind::Place, &inside).is_some();
        let is_shown =
            || is_in(&inside, seen) && !is_part(&inside, text) && !is_thing(book, value, &inside);
        let inside = if is_other && (is_known || is_shown()) {
            inside
        } else {
            String::new()
        };
        if !inside.is_empty() && !is_known {
            book.note_fact(id, Note::new(Kind::Place, &inside, ""));
        }
        let mut note = Note::new(Kind::Place, &name, &about);
        note.tell_inside(&inside);
        book.note_fact(id, note);
    }
}

fn apply_lines(book: &mut Book, id: u32, chapter: u32, value: &Value) -> Vec<u32> {
    let mut lines = Vec::new();
    for name in list(value, "goes_on") {
        let known = book.notes.iter().find(|note| {
            let is_open = note.kind.is_line() && !note.is_over();
            is_open && plain(&note.name) == plain(&name)
        });
        if let Some(line) = known.map(|note| note.id) {
            book.touch(line, chapter);
            lines.push(line);
        }
    }
    let new = field(value, "line");
    if let Some((name, about)) = new.split_once('=') {
        let (name, about) = (short(name, NAME), short(about, ABOUT));
        let mut known = book.notes.iter().filter(|note| note.kind.is_line());
        let known =
            known.find(|note| is_alike(&note.text, &about) || is_same_name(&note.name, &name));
        if let Some(known) = known {
            let is_free = !known.is_over() && !lines.contains(&known.id);
            lines.extend(is_free.then_some(known.id));
        } else if count(&about) >= 3 {
            let has_main = book.notes.iter().any(|note| note.kind == Kind::Main);
            let kind = if has_main { Kind::Side } else { Kind::Main };
            let before = book.next;
            let note = Note {
                chapter: Some(chapter),
                state: State::Open,
                ..Note::new(kind, &name, &about)
            };
            book.learn(note, id);
            lines.extend((book.next > before).then_some(book.next));
        }
    }
    lines
}

fn is_told_again(known: &Note, name: &str, about: &str) -> bool {
    let (one, two) = (roots(&known.text), roots(about));
    let shared = one.intersection(&two).count();
    let least = one.len().min(two.len());
    let is_named = is_same_name(&known.name, name);
    let is_near = is_named && shared * 10 >= least * 3 || shared * 10 >= least * 7;
    is_alike(&known.text, about) || least > 0 && is_near
}

fn apply_world(book: &mut Book, place: usize, value: &Value, text: &str) {
    let seen = word_roots(text);
    let (id, chapter) = (book.pieces[place].id, book.pieces[place].chapter);
    let genre = value["genre"].as_str().unwrap_or(UNCLEAR);
    if book.genre.main.is_empty() && genre != UNCLEAR && count(text) >= LEAST {
        genre.clone_into(&mut book.genre.main);
    }
    apply_places(book, id, value, &seen, text);
    let holds = rows(value, "places");
    let holds: Vec<String> = holds.map(|own| field(own, "inside")).collect();
    for own in rows(value, "world") {
        let sort = own["kind"].as_str().unwrap_or_default();
        let (name, about) = (field(own, "name"), field(own, "about"));
        let words = field(own, "words");
        let kind = sort_of(sort, &name, &words);
        let is_shown = is_quoted(&words, &seen);
        let is_whole = !name.is_empty() && count(&about) >= 3;
        let names_one = |text: &str| {
            let words = plain(text);
            book.stage.cast.iter().any(|card| card.is_named(&words))
        };
        let is_of_one = match kind {
            Some(Kind::Rule) => names_one(&name) || names_one(&about),
            Some(Kind::Group) => names_one(&name),
            _ => false,
        };
        let is_place = kind == Some(Kind::World)
            && (holds.iter().any(|own| is_same_name(own, &name))
                || book.known_note(Kind::Place, &name).is_some());
        let kind = kind.map(|kind| if is_place { Kind::Place } else { kind });
        let twin = if kind == Some(Kind::Thing) {
            Kind::Place
        } else {
            Kind::Thing
        };
        let has_twin = book.known_note(twin, &name).is_some();
        let is_passing = is_one_of(&name, &PASSING, text);
        let is_bare = is_passing || plain(&name).iter().any(|word| word == "world");
        let is_fine = is_shown && is_whole && !is_of_one && !has_twin && !is_bare;
        if let Some(kind) = kind.filter(|_| is_fine) {
            let note = Note::new(kind, &short(&name, NAME), &short(&about, ABOUT));
            book.note_fact(id, note);
        }
    }
    let lines = apply_lines(book, id, chapter, value);
    for own in rows(value, "events") {
        let (name, about) = (field(own, "name"), short(&field(own, "about"), ABOUT));
        let is_shown = roots(&about).intersection(&roots(text)).count() >= 2;
        let is_line = |note: &Note| note.kind.is_line() && is_same_name(&note.name, &name);
        let is_known = book.notes.iter().any(|note| {
            let is_event = Kind::EVENTS.contains(&note.kind);
            is_event && is_told_again(note, &name, &about) || is_line(note)
        });
        if name.is_empty() || !is_shown || is_known || is_slight(&name) {
            continue;
        }
        let kind = if own["weight"] == "main" {
            Kind::Event
        } else {
            Kind::Minor
        };
        let before = book.next;
        let note = Note {
            chapter: Some(chapter),
            ..Note::new(kind, &short(&name, NAME), &about)
        };
        book.learn(note, id);
        if book.next > before {
            book.touch_lines(book.next, &lines);
        }
    }
}

pub fn apply(book: &mut Book, from: usize, place: usize, value: &Value, part: Part) {
    let Some(pieces) = book.pieces.get(from..=place) else {
        return;
    };
    let text = prose(pieces);
    match part {
        Part::People => apply_people(book, from, place, value, &text),
        Part::World => apply_world(book, place, value, &text),
    }
    for piece in &mut book.pieces[from..=place] {
        Arc::make_mut(piece).noted = part.done();
    }
}

#[cfg(test)]
#[path = "gather_tests.rs"]
mod tests;
