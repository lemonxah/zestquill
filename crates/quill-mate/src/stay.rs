use super::checks;
use super::guard;
use super::style::telling;
use quill_book::book::{Book, Owner};
use quill_book::notes::{Kind, roots};
use quill_book::words::{count, has_words, plain, sentences};
use std::collections::BTreeSet;

const LOOKS_BACK: usize = 4;
const LEAST: usize = 4;
const FEW: usize = 40;
const PART: usize = 120;
const STEP: usize = 40;
const NEWEST: usize = 250;
const SHARED: usize = 2;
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

const WISHES: [&str; 14] = [
    "smut",
    "smutty",
    "spicy",
    "steamy",
    "sexy",
    "horny",
    "fuck",
    "fucks",
    "fucking",
    "bang",
    "sex scene",
    "love scene",
    "in bed",
    "to bed",
];
const ROUNDS: [&str; 22] = [
    "afterglow",
    "catch their breath",
    "caught their breath",
    "catching their breath",
    "lay spent",
    "lie spent",
    "lies spent",
    "first light",
    "dawn breaks",
    "dawn broke",
    "sun rises",
    "sun rose",
    "sun came up",
    "hours pass",
    "hours passed",
    "hours went by",
    "drifting off",
    "falling asleep",
    "getting dressed",
    "pulls away to leave",
    "duty calls",
    "duty called",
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
    let least = if words.len() <= FEW { LEAST - 1 } else { LEAST };
    let is_warm = |words: &[String]| {
        let core = found(words, &CORE);
        core > 0 && core + found(words, &WARM) >= least
    };
    let starts = (0..words.len()).step_by(STEP);
    let mut near = starts.map(|at| &words[at..words.len().min(at + PART)]);
    guard::is_intimate(text) || near.any(is_warm)
}

fn newest(book: &Book) -> String {
    let mut kept: Vec<String> = Vec::new();
    let mut words = 0;
    for piece in book.pieces.iter().rev() {
        for sentence in sentences(&piece.text).into_iter().rev() {
            words += count(&sentence);
            if words > NEWEST && !kept.is_empty() || leaves(&sentence) {
                kept.reverse();
                return kept.join(" ");
            }
            kept.push(sentence);
        }
    }
    kept.reverse();
    kept.join(" ")
}

pub fn leaves(text: &str) -> bool {
    has_any(text, &LEAVES)
}

fn has_any(text: &str, known: &[&str]) -> bool {
    let words = plain(&telling(text));
    known.iter().any(|phrase| has_words(&words, &plain(phrase)))
}

pub struct Plot {
    lines: Vec<BTreeSet<String>>,
    before: Vec<String>,
}

impl Plot {
    pub fn of(book: &Book) -> Self {
        let names = book.stage.cast.iter();
        let names: BTreeSet<String> = names.flat_map(|card| roots(&card.name)).collect();
        let lines = book.notes.iter().filter(|note| {
            let is_line = matches!(note.kind, Kind::Main | Kind::Side | Kind::Promise);
            is_line && !is_close(&note.text) && !is_close(&note.name)
        });
        let lines = lines.map(|note| {
            let words = roots(&format!("{} {}", note.name, note.text));
            words.difference(&names).cloned().collect()
        });
        let last = book.pieces.iter().rev().take(LOOKS_BACK);
        let before = last.map(|piece| format!("{} ", piece.text));
        Self {
            lines: lines.collect(),
            before: plain(&before.collect::<String>()),
        }
    }

    pub fn ends(&self, sentence: &str) -> bool {
        let words = plain(&telling(sentence));
        let mut phrases = LEAVES.iter().chain(&ROUNDS).map(|phrase| plain(phrase));
        phrases.any(|phrase| has_words(&words, &phrase) && !has_words(&self.before, &phrase))
    }

    pub fn has(&self, sentence: &str) -> bool {
        let words = roots(sentence);
        let mut lines = self.lines.iter();
        !is_close(sentence) && lines.any(|line| line.intersection(&words).count() >= SHARED)
    }
}

pub fn strays(text: &str, book: &Book) -> bool {
    let plot = Plot::of(book);
    plot.ends(text) || sentences(text).iter().any(|sentence| plot.has(sentence))
}

pub fn is_plot(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::Main | Kind::Side | Kind::Promise | Kind::Event | Kind::Minor
    )
}

pub fn without_plot(book: &Book, wishes: &[String]) -> Book {
    let mut book = book.clone();
    let last = book.pieces.iter().rev().take(LOOKS_BACK);
    let last: Vec<String> = last.map(|piece| piece.text.clone()).collect();
    let asked = last
        .iter()
        .map(String::as_str)
        .chain(wishes.iter().map(String::as_str));
    let asked: Vec<Vec<String>> = asked.map(plain).collect();
    book.stage.cast.retain(|card| {
        let is_asked = || asked.iter().any(|words| card.is_named(words));
        card.is_here || card.owner != Owner::Shared || is_asked()
    });
    book.notes.retain(|note| !is_plot(note.kind));
    book.points.clear();
    let cards = book.stage.cast.iter_mut();
    cards.for_each(|card| card.arc.clear());
    book
}

pub fn is_on(book: &Book, wishes: &[String]) -> bool {
    book.is_adult && checks::bar(book, "").is_none() && goes_on(book, wishes)
}

pub fn goes_on(book: &Book, wishes: &[String]) -> bool {
    if wishes.iter().any(|wish| leaves(wish)) {
        return false;
    }
    if wishes
        .iter()
        .any(|wish| is_close(wish) || has_any(wish, &WISHES))
    {
        return true;
    }
    is_close(&newest(book))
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
    fn only_the_newest_text_and_words_that_stand_together_count() {
        let plain_words =
            "The road goes on past the mill and the river is loud under it. ".repeat(20);
        let far = format!(
            "He had no desire to go. {plain_words} The bread is warm. {plain_words} She touched the wall with one finger. {plain_words} His breath stood in the cold."
        );
        assert!(!is_close(&far));
        assert!(is_close(&format!("{plain_words} {CLOSE} {plain_words}")));
        assert!(is_close("She kisses her neck and pulls the sheet away."));
        let mut book = open_book();
        book.add(By::Mate, &format!("{CLOSE} {plain_words}"), Vec::new());
        assert!(!is_on(&book, &[]));
        book.add(By::Writer, CLOSE, Vec::new());
        book.add(By::Mate, "\"Do not stop,\" Mara says.", Vec::new());
        assert!(is_on(&book, &[]));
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
    fn a_scene_in_the_morning_is_not_ended_by_the_morning() {
        let mut book = open_book();
        let text = "The morning light lies on the bed. Mara shivers.";
        assert!(strays(text, &book));
        book.add(
            By::Writer,
            &format!("In the morning light, {CLOSE}"),
            Vec::new(),
        );
        assert!(!strays(text, &book));
        assert!(strays("Hours later they get up.", &book));
        assert!(strays("They lay spent on the sheets.", &book));
    }

    #[test]
    fn words_that_are_spoken_do_not_leave_the_scene() {
        assert!(leaves("Hours later the rain stops."));
        assert!(leaves("Mara falls asleep."));
        assert!(!leaves("\"You fell asleep the last time,\" she says."));
        assert!(!leaves("She closes the door."));
    }
}
