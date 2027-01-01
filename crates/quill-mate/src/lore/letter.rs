use super::text::Row;
use quill_book::words::{count, plain};

const FIRST: usize = 3;
const LAST: usize = 5;
const NAMES: usize = 5;
const SIGNED: usize = 3;
const GREETINGS: [&str; 16] = [
    "dear",
    "hello",
    "hi",
    "hey",
    "good morning",
    "good evening",
    "hallo",
    "liebe",
    "lieber",
    "liebes",
    "sehr geehrte",
    "sehr geehrter",
    "guten tag",
    "liewe",
    "beste",
    "geagte",
];
const CLOSINGS: [&str; 34] = [
    "yours",
    "yours sincerely",
    "yours truly",
    "yours faithfully",
    "sincerely",
    "best",
    "best wishes",
    "best regards",
    "kind regards",
    "warm regards",
    "regards",
    "warmly",
    "love",
    "with love",
    "all the best",
    "cheers",
    "thanks",
    "many thanks",
    "thank you",
    "take care",
    "see you soon",
    "greetings",
    "dein",
    "deine",
    "liebe grüße",
    "viele grüße",
    "herzliche grüße",
    "beste grüße",
    "mit freundlichen grüßen",
    "alles liebe",
    "groete",
    "vriendelike groete",
    "beste groete",
    "liefde",
];

fn after<'a>(text: &'a str, known: &[&str]) -> Option<&'a str> {
    let fits = known.iter().filter_map(|own| {
        let start = text.get(..own.len())?;
        let rest = &text[own.len()..];
        let is_own = start.to_lowercase() == *own && !rest.starts_with(char::is_alphanumeric);
        is_own.then_some(rest)
    });
    fits.min_by_key(|rest| rest.len())
}

fn is_names(text: &str) -> bool {
    let is_big = |word: &str| word.starts_with(char::is_uppercase);
    (1..=NAMES).contains(&count(text)) && text.split_whitespace().any(is_big)
}

fn greeting(text: &str) -> Option<usize> {
    let rest = after(text, &GREETINGS)?;
    let end = rest.find([',', '!', ':', '\n', '.']);
    let named = rest.get(..end.unwrap_or(rest.len()))?;
    let skip = text.len() - rest.len() + end.map_or(rest.len(), |end| end + 1);
    is_names(named).then_some(skip)
}

pub fn is_frame(line: &str) -> bool {
    let is_greeting = greeting(line).is_some_and(|end| end == line.len());
    is_greeting || count(line) > 1 && is_closing(line)
}

fn is_closing(text: &str) -> bool {
    let Some(rest) = after(text, &CLOSINGS) else {
        return false;
    };
    let named = rest.trim_matches([',', '!', '.', ' ', '\n']);
    let is_apart = rest.is_empty() || rest.starts_with([',', '!', '.', '\n']);
    named.is_empty() || is_names(named) && (is_apart || count(named) < SIGNED)
}

fn is_signature(text: &str) -> bool {
    let mut words = text.split_whitespace();
    let is_short = (1..=SIGNED).contains(&plain(text).len());
    is_short && words.all(|word| word.starts_with(char::is_uppercase))
}

fn cut_greeting(text: &str, rows: &mut [Row]) -> bool {
    for row in rows.iter_mut().filter(|row| !row.is_head).take(FIRST) {
        let Some(first) = row.sentences.first().cloned() else {
            continue;
        };
        let Some(end) = greeting(&text[first.clone()]) else {
            continue;
        };
        let rest = &text[first.start + end..first.end];
        let start = first.end - rest.trim_start().len();
        if start < first.end {
            row.sentences[0].start = start;
        } else {
            row.sentences.remove(0);
        }
        row.at.start = row.sentences.first().map_or(row.at.end, |at| at.start);
        return true;
    }
    false
}

fn cut_closing(text: &str, rows: &mut [Row], is_letter: bool) {
    let from = rows.len().saturating_sub(LAST);
    let mut is_signed = false;
    for row in &mut rows[from..] {
        if row.is_head {
            is_signed = false;
            continue;
        }
        if is_signed && is_signature(&text[row.at.clone()]) {
            row.sentences.clear();
        }
        let all = row.sentences.len();
        let is_bare = |own: &str| own.chars().all(char::is_alphanumeric);
        let is_open = |own: &str| row.is_item || !is_letter && is_bare(own);
        row.sentences.retain(|at| {
            let own = &text[at.clone()];
            is_open(own) || !is_closing(own)
        });
        is_signed = row.sentences.len() < all && row.sentences.is_empty();
    }
    let last = rows.last_mut().filter(|row| is_letter && !row.is_head);
    if let Some(row) = last.filter(|row| is_signature(&text[row.at.clone()])) {
        row.sentences.clear();
    }
}

pub fn without_frame(text: &str, mut rows: Vec<Row>) -> Vec<Row> {
    let is_letter = cut_greeting(text, &mut rows);
    cut_closing(text, &mut rows, is_letter);
    rows.retain(|row| !row.sentences.is_empty());
    rows
}

#[cfg(test)]
mod tests {
    use super::super::text::{rows, told};

    fn left(text: &str) -> Vec<String> {
        let rows = rows(text).into_iter();
        let all = rows.flat_map(|row| row.sentences);
        all.map(|at| told(&text[at])).collect()
    }

    #[test]
    fn greeting_and_signature_are_cut_off() {
        let text = "Dear Marta,\n\nGreta mends nets. She is forty.\n\nYours, Emil";
        let known = ["Greta mends nets.", "She is forty."];
        assert_eq!(left(text), known);
        let text = "Hi Marta!\nGreta mends nets. She is forty.\n\nBest wishes\n\nEmil Brandt";
        assert_eq!(left(text), known);
        let text = "Dear Marta, here is all of it. Greta mends nets. All the best, Emil";
        assert_eq!(left(text), ["here is all of it.", "Greta mends nets."]);
        let text = "Liebe Marta\n\nGreta mends nets.\n\nEmil";
        assert_eq!(left(text), ["Greta mends nets."]);
    }

    #[test]
    fn words_that_only_look_like_a_letter_stay() {
        for text in [
            "Love is the theme of the whole book.",
            "Best friends since school: Greta and Emil.",
            "Dear as the harbour is to her, Greta leaves.",
            "Greta\n\nEmil",
            "The themes:\n\nHonour\n\nLove",
        ] {
            assert_eq!(left(text).concat().len(), text.replace("\n\n", "").len());
        }
    }
}
