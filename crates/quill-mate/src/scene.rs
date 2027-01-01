use super::ask::{Form, field};
use super::dead;
use super::gather::is_part;
use super::prompts::head;
use super::style::{is_first, telling};
use quill_book::book::{Book, By, Card, Owner};
use quill_book::notes::{Kind, roots};
use quill_book::words::{is_english, plain, root, short};
use serde_json::Value;
use std::collections::BTreeSet;

const BEFORE: usize = 90;
const LOOKS_BACK: usize = 3;
const REACH: usize = 3;
const OUT: &str = "outside";
const SEEN: [&str; 4] = ["somebody is ", "someone is ", "somebody's ", "someone's "];
const NAME: usize = 60;
const PLACE: usize = 80;
const PEOPLE: [&str; 62] = [
    "man",
    "woman",
    "men",
    "women",
    "boy",
    "girl",
    "child",
    "kid",
    "stranger",
    "strangers",
    "somebody",
    "someone",
    "anybody",
    "anyone",
    "guard",
    "guards",
    "soldier",
    "soldiers",
    "voice",
    "voices",
    "figure",
    "figures",
    "rider",
    "riders",
    "captain",
    "priest",
    "merchant",
    "driver",
    "clerk",
    "servant",
    "maid",
    "king",
    "queen",
    "lady",
    "lord",
    "officer",
    "doctor",
    "nurse",
    "waiter",
    "waitress",
    "bartender",
    "cop",
    "crowd",
    "people",
    "sailor",
    "thief",
    "beggar",
    "monk",
    "witch",
    "wizard",
    "farmer",
    "hunter",
    "teacher",
    "boss",
    "neighbour",
    "neighbor",
    "visitor",
    "messenger",
    "passenger",
    "creature",
    "knight",
    "innkeeper",
];
const PARTS: [&str; 7] = ["man", "woman", "men", "women", "keeper", "master", "smith"];
const MOVES: [&str; 48] = [
    "outside",
    "inside",
    "upstairs",
    "downstairs",
    "goes",
    "went",
    "go",
    "walks",
    "walked",
    "leaves",
    "left",
    "runs",
    "ran",
    "climbs",
    "climbed",
    "enters",
    "entered",
    "rides",
    "rode",
    "follows",
    "followed",
    "returns",
    "returned",
    "drives",
    "drove",
    "arrives",
    "arrived",
    "reaches",
    "reached",
    "crosses",
    "crossed",
    "flees",
    "fled",
    "sneaks",
    "sneaked",
    "hurries",
    "hurried",
    "street",
    "road",
    "yard",
    "garden",
    "forest",
    "woods",
    "morning",
    "later",
    "next",
    "steps",
    "stepped",
];
const NOBODY: [&str; 12] = [
    "nobody",
    "none",
    "no",
    "empty",
    "everybody",
    "everyone",
    "all",
    "herself",
    "himself",
    "themselves",
    "myself",
    "themself",
];
const LEADS: [&str; 8] = ["the", "a", "an", "this", "that", "another", "one", "some"];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cue {
    pub to: String,
    pub is_new: bool,
    pub place: String,
}

fn is_person(word: &str) -> bool {
    let has_part = |part: &&str| word.len() > part.len() + 2 && word.ends_with(*part);
    PEOPLE.contains(&word) || PARTS.iter().any(has_part)
}

fn last(book: &Book) -> Option<&str> {
    let last = book.pieces.last()?;
    (last.by == By::Writer && !last.text.is_empty()).then_some(last.text.as_str())
}

pub fn is_to_ask(book: &Book, faced: &str) -> bool {
    let Some(text) = last(book) else {
        return false;
    };
    let words = plain(text);
    let is_hint = |word: &String| is_person(word) || MOVES.contains(&word.as_str());
    !faced.is_empty() || !is_english(text) || words.iter().any(is_hint)
}

fn own(book: &Book) -> String {
    let own = book.stage.of(Owner::Writer).next();
    own.map_or("the writer's character".into(), |card| card.name.clone())
}

fn told_before(book: &Book) -> String {
    let mut before = book.pieces.iter().rev().skip(1);
    let before = before.find(|own| !own.text.is_empty());
    let before = before.map_or("", |piece| piece.text.as_str());
    let words: Vec<&str> = before.split_whitespace().collect();
    words[words.len().saturating_sub(BEFORE)..].join(" ")
}

pub fn asked(book: &Book, faced: &str) -> (String, String, Form) {
    let system = "You read one turn of a role play and say where it ends and who is spoken to. You write only what stands in the text.".to_owned();
    let own = own(book);
    let text = last(book).unwrap_or_default();
    let cast: Vec<String> = book.stage.cast.iter().map(head).collect();
    let here = book.stage.here().map(|card| card.name.as_str());
    let here = here.chain((!faced.is_empty()).then_some(faced));
    let here: Vec<&str> = here.collect();
    let who = if is_first(text) {
        format!("{own}, who is \"I\"")
    } else {
        own.clone()
    };
    let place = match book.stage.place.as_str() {
        "" => "not known",
        place => place,
    };
    let words = format!(
        "Known people: {}\nPlace before: {place}\nThere before: {}\nBefore the turn:\n\"\"\"{}\"\"\"\nThe turn of {who}:\n\"\"\"{text}\"\"\"",
        cast.join("; "),
        here.join(", "),
        told_before(book),
    );
    let form = Form::default()
        .text("where", &format!("where {own} is at the end of the turn, two to eight words"))
        .one("moved", &["yes", "no"], &format!("yes if {own} has gone to another room, another building or outside in this turn, else no"))
        .text("to", &format!("the one person whom {own} speaks to, calls, gives something to or faces at the end of the turn. A known name, or the words of the turn for somebody without a name, as \"the guard\" or \"somebody at the door\". Empty if it is nobody or all who are there"))
        .one("is", &["a person", "an animal", "a thing", "nobody"], "what \"to\" is");
    (system, words, form)
}

fn unnamed(text: &str) -> Option<String> {
    let words = plain(&telling(text));
    let at = words.iter().position(|word| is_person(word))?;
    let near = (at.saturating_sub(REACH)..at).rev();
    let mut near = near.filter(|at| LEADS.contains(&words[*at].as_str()));
    let name = words[near.next().unwrap_or(at)..=at].join(" ");
    let mut bare = ["a ", "an ", "another ", "one "].into_iter();
    let bare = bare.find_map(|lead| name.strip_prefix(lead));
    Some(bare.map_or(name.clone(), |bare| format!("the {bare}")))
}

fn is_nobody(words: &[String]) -> bool {
    let first = words.first().map(String::as_str);
    first.is_none_or(|first| NOBODY.contains(&first))
}

fn is_shown(book: &Book, name: &str, faced: &str) -> bool {
    let near = book.pieces.iter().rev().take(LOOKS_BACK);
    let mut seen = roots(faced);
    seen.extend(near.flat_map(|piece| roots(&piece.text)));
    let own = roots(name);
    !own.is_empty() && own.iter().all(|word| seen.contains(word))
}

fn known(book: &Book, words: &[String]) -> Option<Cue> {
    let card = book.stage.cast.iter().find(|card| card.is_named(words))?;
    let is_fine = card.owner != Owner::Writer && !dead::dead(book).contains(&card.name);
    let mut cue = Cue::default();
    if is_fine {
        cue.to.clone_from(&card.name);
    }
    Some(cue)
}

fn stranger(name: &str) -> Cue {
    Cue {
        to: name.to_owned(),
        is_new: !name.is_empty(),
        place: String::new(),
    }
}

fn spoken_to(book: &Book, value: &Value, faced: &str) -> Cue {
    let text = last(book).unwrap_or_default();
    let name = short(field(value, "to").trim_end_matches('.'), NAME);
    let words = plain(&name);
    let is_named = |card: &Card| card.owner != Owner::Writer && card.is_named(&plain(text));
    let is_any_named = book.stage.cast.iter().any(is_named);
    let other = unnamed(text).filter(|_| !is_any_named);
    if let Some(cue) = known(book, &words) {
        return other.map_or(cue, |other| stranger(&other));
    }
    let is_thing = [Kind::Thing, Kind::Place]
        .into_iter()
        .any(|kind| book.known_note(kind, &name).is_some());
    if is_thing {
        return Cue::default();
    }
    let is_other = ["an animal", "a thing"].contains(&field(value, "is").as_str());
    let is_one = !is_other && !is_nobody(&words);
    if is_one && is_shown(book, &name, faced) {
        return stranger(&name);
    }
    let is_still_there = !is_any_named && is_one;
    stranger(&other.unwrap_or(if is_still_there {
        faced.to_owned()
    } else {
        String::new()
    }))
}

fn moved_to(book: &Book, value: &Value) -> String {
    let place = short(field(value, "where").trim_end_matches('.'), PLACE);
    let roots = |text: &str| -> BTreeSet<String> {
        let words = plain(text).into_iter();
        let words = words.filter(|word| word.len() > 3);
        words.map(|word| root(&word).to_owned()).collect()
    };
    let told = telling(last(book).unwrap_or_default());
    let is_told = !roots(&place).is_disjoint(&roots(&told)) && !is_part(&place, &told);
    let is_out = plain(&told).iter().any(|word| word == OUT);
    let was_out = plain(&book.stage.place).iter().any(|word| word == OUT);
    let place = match (is_told, is_out && !was_out) {
        (true, _) => place,
        (false, true) => OUT.to_owned(),
        (false, false) => String::new(),
    };
    let is_other = plain(&place) != plain(&book.stage.place);
    let has_moved = field(value, "moved") == "yes" && is_other;
    if has_moved { place } else { String::new() }
}

pub fn noticed(book: &Book) -> Option<String> {
    let text = last(book)?;
    let low = text.to_ascii_lowercase();
    let (at, lead) = SEEN.iter().find_map(|lead| Some((low.find(lead)?, lead)))?;
    let mut rest = text[at + lead.len()..].split(['.', ',', '!', '?', '"', '\u{201d}', '\n']);
    let rest = short(rest.next()?, NAME);
    (!rest.is_empty()).then(|| format!("the one who is {rest}"))
}

pub fn heard(book: &Book, value: &Value, faced: &str) -> Cue {
    Cue {
        place: moved_to(book, value),
        ..spoken_to(book, value, faced)
    }
}

impl Cue {
    pub fn lines(&self, book: &Book) -> Vec<String> {
        let own = own(book);
        let mut lines = Vec::new();
        if !self.place.is_empty() {
            lines.push(format!(
                "{own} is somewhere else now: {}. Go on there. Whoever stayed behind takes no part.",
                self.place
            ));
        }
        if self.is_new {
            lines.push(format!(
                "{own} deals with somebody who has no card yet: {0}. You play {0} as well. {0} acts and speaks first, as a person with an own aim, who wants something, knows something or refuses something.",
                self.to
            ));
        }
        lines
    }

    pub fn lead(&self) -> Option<&str> {
        (!self.to.is_empty()).then_some(self.to.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quill_book::notes::Note;
    use quill_book::samples::book;
    use serde_json::json;

    fn turn(text: &str) -> Book {
        let mut book = book();
        book.add(By::Writer, text, Vec::new());
        book
    }

    fn told(text: &str, to: &str, is: &str, faced: &str) -> (String, bool) {
        let value = json!({"where": "the old inn", "moved": "no", "to": to, "is": is});
        let cue = heard(&turn(text), &value, faced);
        (cue.to, cue.is_new)
    }

    fn known(name: &str) -> (String, bool) {
        (name.into(), false)
    }

    fn new(name: &str) -> (String, bool) {
        (name.into(), true)
    }

    #[test]
    fn a_short_question_is_asked_only_where_it_can_matter() {
        for (text, faced, is_asked) in [
            ("\"I can pay,\" says Jem.", "", false),
            ("\"I can pay,\" says Jem.", "the guard", true),
            ("Jem goes up to the loft.", "", true),
            ("A guard lowers the spear.", "", true),
            ("Jem gives the fishmonger a coin.", "", false),
            ("Jem nods to the blacksmith.", "", true),
            ("Jem nods to the tall grey woman.", "", true),
        ] {
            assert_eq!(is_to_ask(&turn(text), faced), is_asked, "{text}");
        }
        let mut book = turn("Jem goes out.");
        book.add(By::Mate, "Mara follows.", Vec::new());
        assert!(!is_to_ask(&book, ""));
    }

    #[test]
    fn known_people_and_strangers_are_told_apart() {
        let person = "a person";
        for (text, to, is, faced, wanted) in [
            (
                "\"Go to bed, Tobin,\" says Jem.",
                "Tobin",
                person,
                "",
                known("Tobin"),
            ),
            (
                "Jem asks Mara about a man.",
                "Mara",
                person,
                "",
                known("Mara"),
            ),
            (
                "\"Was there a guard?\" Jem asks.",
                "Mara",
                person,
                "",
                known("Mara"),
            ),
            ("Jem sits down.", "Jem", person, "", known("")),
            ("Jem sits down.", "nobody", "nobody", "", known("")),
            (
                "Jem strokes the dog.",
                "the dog",
                "an animal",
                "",
                known(""),
            ),
            (
                "A guard lowers the spear.",
                "the guard",
                person,
                "",
                new("the guard"),
            ),
            (
                "Jem gives the man a letter.",
                "Mara",
                person,
                "",
                new("the man"),
            ),
            (
                "Jem gives an old man a letter.",
                "Mara",
                person,
                "",
                new("the old man"),
            ),
            (
                "\"Who is asking?\" Jem calls.",
                "the guard",
                person,
                "",
                known(""),
            ),
            (
                "\"Who is asking?\" Jem calls.",
                "the guard",
                person,
                "somebody on the bridge",
                new("somebody on the bridge"),
            ),
            (
                "\"Mara, run!\" Jem shouts.",
                "Mara",
                person,
                "somebody on the bridge",
                known("Mara"),
            ),
        ] {
            assert_eq!(told(text, to, is, faced), wanted, "{text} {to}");
        }
    }

    #[test]
    fn a_thing_of_the_book_does_not_speak() {
        let mut book = turn("Jem talks to the Grey Lady.");
        let value = json!({"where": "", "moved": "no", "to": "the Grey Lady", "is": "a person"});
        assert_eq!(heard(&book, &value, "").to, "the Grey Lady");
        book.note(Note::new(Kind::Thing, "The Grey Lady", "a ship"));
        assert!(heard(&book, &value, "").to.is_empty());
    }

    #[test]
    fn somebody_who_was_noticed_is_kept_in_mind() {
        let book = turn("Jem stops. \"Somebody is on the bridge,\" she whispers.");
        assert_eq!(noticed(&book).unwrap(), "the one who is on the bridge");
        assert!(noticed(&turn("Jem stops.")).is_none());
        let (to, is_new) = told(
            "\"Who is asking?\" Jem calls.",
            "a person on the bridge",
            "nobody",
            "the one who is on the bridge",
        );
        assert_eq!(
            (to.as_str(), is_new),
            ("the one who is on the bridge", true)
        );
    }

    #[test]
    fn a_new_place_stands_in_the_turn() {
        let mut book = turn("Jem goes out into the yard.");
        let place = |book: &Book, place: &str, moved: &str| {
            heard(
                book,
                &json!({"where": place, "moved": moved, "to": "", "is": "nobody"}),
                "",
            )
            .place
        };
        assert_eq!(
            place(&book, "the yard of the inn", "yes"),
            "the yard of the inn"
        );
        assert_eq!(place(&book, "the yard of the inn", "no"), "");
        assert_eq!(place(&book, "the cellar", "yes"), "");
        book.stage.place = "the yard".into();
        assert_eq!(place(&book, "The yard", "yes"), "");
        let book = turn("Outside Jem stops at the wheel. \"Somebody is on the bridge.\"");
        assert_eq!(place(&book, "On the bridge", "yes"), "outside");
        let book = turn("Jem gets up and goes to the ladder.");
        assert_eq!(place(&book, "at the ladder", "yes"), "");
    }
}
