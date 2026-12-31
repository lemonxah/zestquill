use quill_book::book::{Owner, Stage};
use quill_book::words::{is_ended, plain};

const LONGEST: usize = 2000;
const OPENING: [&str; 9] = [
    "i play ",
    "i am playing ",
    "i'm playing ",
    "you play ",
    "you are playing ",
    "you're playing ",
    "my character is ",
    "your character is ",
    "you are ",
];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Heard {
    pub text: String,
    pub wishes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Order {
    Answer(Vec<String>),
    Lend(String),
    Give(String, Owner),
}

struct Bracket {
    from: usize,
    to: usize,
    is_double: bool,
}

fn brackets(text: &str) -> Vec<Bracket> {
    let mut found = Vec::new();
    let mut start: Option<usize> = None;
    let mut depth = 0_usize;
    for (at, letter) in text.char_indices() {
        match letter {
            '(' => {
                start = start.or(Some(at));
                depth += 1;
            }
            ')' if depth > 0 => {
                depth -= 1;
                if depth == 0
                    && let Some(from) = start.take()
                {
                    let inside = &text[from + 1..at];
                    found.push(Bracket {
                        from,
                        to: at + 1,
                        is_double: inside.starts_with('(') && inside.ends_with(')'),
                    });
                }
            }
            _ => {}
        }
    }
    found
}

fn is_aside(text: &str, bracket: &Bracket) -> bool {
    let before = text[..bracket.from].rsplit('\n').next().unwrap_or_default();
    let after = text[bracket.to..].split('\n').next().unwrap_or_default();
    let (before, after) = (before.trim(), after.trim());
    let is_start = text[..bracket.from].trim().is_empty();
    let is_end = text[bracket.to..].trim().is_empty();
    let is_own_line = before.is_empty() && after.is_empty();
    bracket.is_double
        || bracket.to - bracket.from <= LONGEST
            && (is_own_line || is_start || is_end && (before.is_empty() || is_ended(before)))
}

pub fn split(words: &str) -> Heard {
    let mut heard = Heard::default();
    let mut rest = String::new();
    let mut from = 0;
    for bracket in brackets(words) {
        if !is_aside(words, &bracket) {
            continue;
        }
        rest.push_str(&words[from..bracket.from]);
        let next = words[bracket.to..].chars().next();
        let is_double = rest.is_empty() || rest.ends_with(char::is_whitespace);
        let gap = next.filter(|next| is_double && next.is_whitespace());
        from = bracket.to + gap.map_or(0, char::len_utf8);
        let wish = words[bracket.from..bracket.to].trim_matches(['(', ')', ' ', '\n']);
        if !wish.is_empty() {
            heard
                .wishes
                .push(wish.split_whitespace().collect::<Vec<_>>().join(" "));
        }
    }
    rest.push_str(&words[from..]);
    let lines: Vec<&str> = rest.lines().map(str::trim_end).collect();
    let mut text = String::new();
    for line in lines {
        let line = if line.trim().is_empty() { "" } else { line };
        if !(line.is_empty() && (text.is_empty() || text.ends_with("\n\n"))) {
            text.push_str(line);
            text.push('\n');
        }
    }
    text.trim().clone_into(&mut heard.text);
    heard
}

fn named(words: &[String], stage: &Stage) -> Vec<String> {
    let cast = stage.cast.iter();
    let mut found: Vec<(usize, String)> = cast
        .filter_map(|card| Some((card.first_at(words)?, card.name.clone())))
        .collect();
    found.sort();
    found.into_iter().map(|(_, name)| name).collect()
}

pub fn order(wish: &str, stage: &Stage) -> Option<Order> {
    let words = plain(wish);
    let names = named(&words, stage);
    let first = names.first()?.clone();
    let has = |known: &[&str]| words.iter().any(|word| known.contains(&word.as_str()));
    let starts = |known: &[&str]| {
        words.starts_with(
            &known
                .iter()
                .map(|one| (*one).to_owned())
                .collect::<Vec<_>>(),
        )
    };
    let is_short = words.len() <= 12;
    let decides = has(&["decide", "decides", "move", "moves", "choose"]);
    if decides && (starts(&["you"]) || starts(&["move"])) && is_short {
        return Some(Order::Lend(first));
    }
    if starts(&["you", "play"]) || starts(&["take", "over"]) || has(&["yours"]) {
        return Some(Order::Give(first, Owner::Mate));
    }
    if starts(&["i", "play"]) || has(&["mine"]) {
        return Some(Order::Give(first, Owner::Writer));
    }
    if has(&["share", "shared", "both"]) && has(&["play", "is", "share"]) {
        return Some(Order::Give(first, Owner::Shared));
    }
    let answers = [
        "answers", "answer", "reacts", "replies", "speaks", "next", "says",
    ];
    (has(&answers) && is_short).then_some(Order::Answer(names))
}

pub fn role(words: &str) -> Option<(String, String)> {
    let words = words.trim().trim_end_matches(['.', '!']);
    let low = words.to_lowercase();
    let start = OPENING.iter().find(|start| low.starts_with(**start));
    let words = start.map_or(words, |start| words.get(start.len()..).unwrap_or(words));
    let (name, who) = words.split_once(',').unwrap_or_else(|| {
        let who = [" who ", " the ", " - ", ": "]
            .iter()
            .find_map(|mark| words.split_once(mark));
        who.unwrap_or((words, ""))
    });
    let name = name.trim();
    let count = name.split_whitespace().count();
    let is_name = (1..=4).contains(&count) && name.starts_with(char::is_uppercase);
    is_name.then(|| (name.to_owned(), who.trim().to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use quill_book::samples::book;

    fn heard(words: &str) -> (String, Vec<String>) {
        let heard = split(words);
        (heard.text, heard.wishes)
    }

    #[test]
    fn brackets_beside_the_story_are_wishes() {
        for (words, text, wishes) in [
            (
                "Jem waits. (more scary please)",
                "Jem waits.",
                &["more scary please"][..],
            ),
            ("(Mara answers) Jem waits.", "Jem waits.", &["Mara answers"]),
            (
                "Jem waits.\n(slower)\nIt rains.",
                "Jem waits.\nIt rains.",
                &["slower"],
            ),
            (
                "Jem ((not too nice)) waits.",
                "Jem waits.",
                &["not too nice"],
            ),
            ("(go on)", "", &["go on"]),
        ] {
            let found = heard(words);
            assert_eq!(found.0, text);
            assert_eq!(found.1, wishes);
        }
    }

    #[test]
    fn brackets_inside_a_sentence_belong_to_the_story() {
        for words in [
            "Jem (who never liked doors) opens it.",
            "She takes the lamp (the old one)",
            "One. Jem waits (as always).",
            "Jem smiles :) and (waits",
        ] {
            assert_eq!(heard(words), (words.to_owned(), Vec::new()));
        }
    }

    #[test]
    fn paragraphs_stay_as_they_are() {
        let words = "One.\n\nTwo.\n\n\n\nThree.  \n(short)\n";
        assert_eq!(heard(words).0, "One.\n\nTwo.\n\nThree.");
    }

    #[test]
    fn the_writer_says_who_answers_and_who_plays_whom() {
        let stage = book().stage;
        let is = |wish: &str| order(wish, &stage);
        let names = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect();
        assert_eq!(is("Mara answers"), Some(Order::Answer(names(&["Mara"]))));
        assert_eq!(
            is("Tobin and Mara answer"),
            Some(Order::Answer(names(&["Tobin", "Mara"])))
        );
        assert_eq!(
            is("you decide what Jem does"),
            Some(Order::Lend("Jem".into()))
        );
        assert_eq!(
            is("you play Tobin"),
            Some(Order::Give("Tobin".into(), Owner::Mate))
        );
        assert_eq!(
            is("I play Mara now"),
            Some(Order::Give("Mara".into(), Owner::Writer))
        );
        assert_eq!(is("more scary please"), None);
        assert_eq!(is("Mara should be angry"), None);
        assert_eq!(is("you play the piano"), None);
    }

    #[test]
    fn a_role_is_a_name_and_who_it_is() {
        let is = |words: &str| role(words).unwrap_or_default();
        let wanted = ("Jem".to_owned(), "a thief".to_owned());
        assert_eq!(is("I play Jem, a thief."), wanted);
        assert_eq!(is("Jem, a thief"), wanted);
        assert_eq!(is("Captain Rook").0, "Captain Rook");
        assert_eq!(is("My character is Lena who hunts bears").1, "hunts bears");
        assert_eq!(role("a thief with a wooden leg"), None);
        assert_eq!(role(""), None);
    }
}
