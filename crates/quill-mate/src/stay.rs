use super::checks;
use super::guard;
use super::style::telling;
use quill_book::book::Book;
use quill_book::notes::Kind;
use quill_book::words::{has_words, plain, sentences};

const LOOKS_BACK: usize = 4;
const LEAST: usize = 4;
const CORE: [&str; 24] = [
    "moan",
    "thigh",
    "caress",
    "whimper",
    "straddle",
    "writhe",
    "grind",
    "climax",
    "desire",
    "lust",
    "pleasure",
    "arousal",
    "bra",
    "panties",
    "underwear",
    "naked",
    "waist",
    "hip",
    "lover",
    "undress",
    "kiss",
    "lick",
    "tongue",
    "intimate",
];
const WARM: [&str; 24] = [
    "lip", "neck", "skin", "bare", "gasp", "shiver", "stroke", "nibble", "chest", "breast", "bed",
    "sheet", "mattress", "unbutton", "pant", "tremble", "arch", "thrust", "embrace", "touch",
    "warm", "finger", "breath", "body",
];
const LEAVES: [&str; 40] = [
    "next morning",
    "next day",
    "morning after",
    "following morning",
    "following day",
    "following evening",
    "an hour later",
    "hours later",
    "days later",
    "later that night",
    "later that day",
    "later that evening",
    "by morning",
    "by the time morning",
    "when morning came",
    "when morning comes",
    "morning light",
    "falls asleep",
    "fell asleep",
    "fall asleep",
    "drifts off",
    "drifted off",
    "drifts to sleep",
    "drifted to sleep",
    "drift off to sleep",
    "gets dressed",
    "got dressed",
    "get dressed",
    "dressed again",
    "knock at the door",
    "knock on the door",
    "knocks on the door",
    "knocked on the door",
    "phone rings",
    "phone rang",
    "phone buzzes",
    "phone buzzed",
    "leaves the room",
    "left the room",
    "end the scene",
];

fn is_form_of(word: &str, root: &str) -> bool {
    let stem = root.strip_suffix('e').unwrap_or(root);
    let has_end = |root: &str, ends: &[&str]| {
        let end = word.strip_prefix(root);
        end.is_some_and(|end| ends.contains(&end))
    };
    has_end(root, &["", "s", "es", "ed", "ing"]) || has_end(stem, &["ed", "ing"])
}

fn found(words: &[String], known: &[&str]) -> usize {
    let is_there = |root: &&&str| words.iter().any(|word| is_form_of(word, root));
    known.iter().filter(is_there).count()
}

pub fn is_close(text: &str) -> bool {
    let words = plain(text);
    let core = found(&words, &CORE);
    guard::is_intimate(text) || core > 0 && core + found(&words, &WARM) >= LEAST
}

pub fn leaves(text: &str) -> bool {
    let words = plain(&telling(text));
    let mut phrases = LEAVES.iter();
    phrases.any(|phrase| has_words(&words, &plain(phrase)))
}

fn after_leaving(text: &str) -> Option<String> {
    let sentences = sentences(text);
    let place = sentences.iter().rposition(|sentence| leaves(sentence))?;
    Some(sentences[place + 1..].join(" "))
}

pub fn is_plot(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::Main | Kind::Side | Kind::Promise | Kind::Event | Kind::Minor
    )
}

pub fn without_plot(book: &Book) -> Book {
    let mut book = book.clone();
    book.notes.retain(|note| !is_plot(note.kind));
    book.points.clear();
    let cards = book.stage.cast.iter_mut();
    cards.for_each(|card| card.arc.clear());
    book
}

pub fn is_on(book: &Book, wishes: &[String]) -> bool {
    if !book.is_adult || checks::bar(book, "").is_some() {
        return false;
    }
    if wishes.iter().any(|wish| leaves(wish)) {
        return false;
    }
    if wishes.iter().any(|wish| is_close(wish)) {
        return true;
    }
    for piece in book.pieces.iter().rev().take(LOOKS_BACK) {
        if let Some(rest) = after_leaving(&piece.text) {
            return is_close(&rest);
        }
        if is_close(&piece.text) {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use quill_book::book::By;
    use quill_book::samples::book;

    const CLOSE: &str = "They kiss on the bed. Mara shivers, and her fingers are warm.";

    fn open_book() -> Book {
        let mut book = book();
        book.set_adult(true);
        book
    }

    #[test]
    fn a_close_scene_is_known_by_several_words() {
        assert!(is_close(CLOSE) && is_close("They make love."));
        for text in [
            "Mara kisses the letter and puts it on the shelf.",
            "The skin of his neck is bare, he gasps and shivers with cold on the bed.",
            "She licks the stamp.",
        ] {
            assert!(!is_close(text), "{text}");
        }
    }

    #[test]
    fn the_scene_lasts_until_somebody_leaves_it() {
        let mut book = open_book();
        assert!(!is_on(&book, &[]));
        book.add(By::Writer, CLOSE, Vec::new());
        assert!(is_on(&book, &[]));
        book.add(By::Mate, "\"Slower,\" she says.", Vec::new());
        assert!(is_on(&book, &[]));
        assert!(!is_on(&book, &["the next morning, at breakfast".into()]));
        book.add(By::Writer, "The next morning it rains.", Vec::new());
        assert!(!is_on(&book, &[]));
        assert!(is_on(&book, &["they make love again".into()]));
    }

    #[test]
    fn it_needs_a_book_for_adults_and_only_adults_in_the_scene() {
        let mut book = open_book();
        book.add(By::Writer, CLOSE, Vec::new());
        book.set_adult(false);
        assert!(!is_on(&book, &[]));
        book.set_adult(true);
        assert!(is_on(&book, &[]));
        book.stage.cast[1].age = None;
        assert!(!is_on(&book, &[]));
        book.stage.cast[1].age = Some(17);
        assert!(!is_on(&book, &["they make love".into()]));
    }

    #[test]
    fn words_that_are_spoken_do_not_leave_the_scene() {
        assert!(leaves("Hours later the rain stops."));
        assert!(leaves("Mara falls asleep."));
        assert!(!leaves("\"You fell asleep the last time,\" she says."));
        assert!(!leaves("She closes the door."));
    }
}
