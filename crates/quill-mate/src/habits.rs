use super::moves::{BODY, SAYS};
use super::said;
use super::stale::Hit;
use quill_book::book::{Book, By};
use quill_book::words::{count, lines, plain, root, sentences, told};
use std::collections::{HashMap, HashSet};
use std::ops::Range;

const RUN: usize = 3;
const LOOKS_AT: usize = 12;
const OFTEN: usize = 3;
const MOST: usize = 6;
const LETTERS: usize = 4;
const REFRAIN: [usize; 2] = [3, 10];
const MANNER: usize = 6;
const STOPS: [char; 4] = [',', '.', ';', ':'];
const SENSED: [&str; 8] = [
    "knew", "knows", "felt", "feels", "feel", "weight", "sense", "feeling",
];
const SMALL: [&str; 22] = [
    "with", "from", "that", "then", "into", "over", "them", "than", "when", "where", "there",
    "what", "this", "they", "have", "their", "upon", "onto", "said", "says", "which", "your",
];
const MARKS: [char; 3] = ['"', '\u{201c}', '\u{201d}'];

type Run = Vec<String>;

fn hers(book: &Book) -> impl Iterator<Item = &str> {
    let hers = book.pieces.iter().rev().filter(|own| own.by == By::Mate);
    hers.take(LOOKS_AT).map(|own| own.text.as_str())
}

fn names(book: &Book) -> HashSet<String> {
    let names = book.stage.cast.iter().flat_map(|card| card.names());
    names.flat_map(|name| plain(&name)).collect()
}

fn is_habit(words: &[String], names: &HashSet<String>) -> bool {
    let bare = |word: &String| word.strip_suffix("'s").unwrap_or(word).to_owned();
    if words.iter().any(|word| names.contains(&bare(word))) {
        return false;
    }
    let is_sensed = words.iter().any(|word| SENSED.contains(&word.as_str()));
    let is_body = |word: &String| BODY.contains(&word.as_str());
    let is_full = |word: &String| {
        word.chars().count() >= LETTERS && !SMALL.contains(&word.as_str()) && !is_body(word)
    };
    is_sensed || words.iter().any(is_body) && words.iter().any(is_full)
}

fn runs(sentence: &str, names: &HashSet<String>) -> Vec<(Run, String)> {
    let words = plain(&told(sentence));
    let found = words.windows(RUN).filter(|words| is_habit(words, names));
    let found = found.map(|words| {
        let roots = words.iter().map(|word| root(word).to_owned()).collect();
        (roots, words.join(" "))
    });
    found.collect()
}

pub fn hits(book: &Book, text: &str) -> Vec<Hit> {
    let names = names(book);
    let mut counts: HashMap<Run, usize> = HashMap::new();
    for text in hers(book) {
        let all = sentences(text);
        let own = all.iter().flat_map(|one| runs(one, &names));
        let own: HashSet<Run> = own.map(|(run, _)| run).collect();
        for run in own {
            *counts.entry(run).or_default() += 1;
        }
    }
    let mut hits = Vec::new();
    for (line, sentences) in lines(text).into_iter().enumerate() {
        for (place, sentence) in sentences.into_iter().enumerate() {
            let own = runs(&sentence, &names);
            let often = |run: &Run| counts.get(run).is_some_and(|many| *many >= OFTEN);
            if let Some((_, words)) = own.iter().find(|(run, _)| often(run)) {
                let words = words.clone();
                hits.push(Hit {
                    line,
                    place,
                    sentence,
                    words,
                });
            }
            for (run, _) in own {
                *counts.entry(run).or_default() += 1;
            }
        }
    }
    hits.truncate(MOST);
    hits
}

fn refrain(sentence: &str) -> Option<String> {
    let is_begun = sentence.chars().next().is_some_and(char::is_uppercase);
    let [least, most] = REFRAIN;
    let is_short = (least..=most).contains(&count(sentence));
    (is_begun && is_short && !sentence.contains(MARKS)).then(|| plain(sentence).join(" "))
}

pub fn without_refrains(book: &Book, lines: &mut [Vec<String>]) {
    let mut known: HashSet<String> = hers(book)
        .flat_map(sentences)
        .filter_map(|one| refrain(&one))
        .collect();
    let mut is_start = true;
    for line in lines {
        line.retain(|sentence| {
            let is_first = std::mem::take(&mut is_start);
            refrain(sentence).is_none_or(|own| known.insert(own)) || is_first
        });
    }
}

fn words_at(sentence: &str) -> Vec<(Range<usize>, &str)> {
    let mut words = Vec::new();
    let mut from = None;
    for (at, letter) in sentence.char_indices().chain([(sentence.len(), ' ')]) {
        match (letter.is_alphabetic(), from) {
            (true, None) => from = Some(at),
            (false, Some(start)) => {
                words.push((start..at, &sentence[start..at]));
                from = None;
            }
            _ => {}
        }
    }
    words
}

fn manners(sentence: &str) -> Vec<(Range<usize>, String)> {
    let quotes = said::quotes(sentence);
    let is_told = |at: usize| !quotes.iter().any(|quote| quote.place.contains(&at));
    let words = words_at(sentence);
    let found = words.iter().enumerate().filter_map(|(place, (own, word))| {
        let is_manner = word.len() >= MANNER && word.ends_with("ly") && is_told(own.start);
        let end = sentence[own.end..].chars().next();
        if !is_manner || end.is_some_and(|end| !STOPS.contains(&end)) {
            return None;
        }
        let (before, last) = words.get(place.checked_sub(1)?)?;
        let is_says = |word: &str| SAYS.contains(&word.to_lowercase().as_str());
        let is_name = last.starts_with(char::is_uppercase);
        let second = place.checked_sub(2).and_then(|place| words.get(place));
        let is_tag = is_says(last) || is_name && second.is_some_and(|(_, word)| is_says(word));
        let is_near = &sentence[before.end..own.start] == " " && is_told(before.start);
        (is_tag && is_near).then(|| (before.end..own.end, word.to_lowercase()))
    });
    found.collect()
}

pub fn without_old_manners(book: &Book, lines: &mut [Vec<String>]) {
    let before = hers(book).flat_map(sentences);
    let mut known: HashSet<String> = before
        .flat_map(|one| manners(&one))
        .map(|(_, word)| word)
        .collect();
    for sentence in lines.iter_mut().flatten() {
        let own = manners(sentence);
        let old = own
            .into_iter()
            .filter(|(_, word)| !known.insert(word.clone()));
        let old: Vec<Range<usize>> = old.map(|(place, _)| place).collect();
        for place in old.into_iter().rev() {
            sentence.replace_range(place, "");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quill_book::samples::book;
    use quill_book::words::joined;

    fn told_before(texts: &[&str]) -> Book {
        let mut book = book();
        for text in texts {
            book.add(By::Mate, text, Vec::new());
        }
        book
    }

    #[test]
    fn what_a_body_does_in_every_answer_is_found() {
        let book = told_before(&[
            "Mara turns, her eyes filled with worry. The rain stops.",
            "His eyes filled with smoke. He goes out.",
            "Tobin sits down. Her eyes fill with water from the onions.",
        ]);
        let text = "She waits. Her eyes filled with tears. \"My eyes filled with sand,\" he says.";
        let found = hits(&book, text);
        assert_eq!(found.len(), 1);
        assert_eq!((found[0].line, found[0].place), (0, 1));
        assert_eq!(found[0].words, "eyes filled with");
        assert!(hits(&book, "The jug is filled with milk. Her eyes are open.").is_empty());
    }

    #[test]
    fn what_comes_three_times_in_one_answer_is_found_from_the_fourth_on() {
        let text = "He knew that it was late. He knew that she was right. He knew that the \
                    road was wet. He knew that nobody came.";
        let found = hits(&told_before(&[]), text);
        assert_eq!(found.iter().map(|hit| hit.place).collect::<Vec<_>>(), [3]);
    }

    #[test]
    fn a_refrain_is_told_once() {
        let book = told_before(&["They row. For Anna's sake. They had to bring her home."]);
        let text = "The boat is full of water. For Anna's sake. \"They had to bring her home.\" \
                    They had to bring her home. She nods.\n\nThe oar breaks. The oar breaks.";
        let mut lines = lines(text);
        without_refrains(&book, &mut lines);
        assert_eq!(
            joined(&lines),
            "The boat is full of water. \"They had to bring her home.\" She nods.\n\nThe oar breaks."
        );
    }

    #[test]
    fn the_first_sentence_and_the_end_of_speech_stay() {
        let book = told_before(&["Mara shakes her head. \"No?\" she asks him softly."]);
        let text = "Mara shakes her head. \"Why?\" she asks him softly.";
        let mut lines = lines(text);
        without_refrains(&book, &mut lines);
        assert_eq!(joined(&lines), text);
    }

    #[test]
    fn how_something_is_said_is_told_once() {
        let book = told_before(&["\"Go,\" he said gruffly. She asked nothing."]);
        let text = "\"No,\" he said gruffly, and sat down. \"Why?\" she asked softly.\n\n\"I \
                    said softly,\" says Mara softly. \"Stop,\" she said softly. He walked \
                    softly. She said softly spoken words hurt most.";
        let mut lines = lines(text);
        without_old_manners(&book, &mut lines);
        assert_eq!(
            joined(&lines),
            "\"No,\" he said, and sat down. \"Why?\" she asked softly.\n\n\"I said softly,\" says \
             Mara. \"Stop,\" she said. He walked softly. She said softly spoken words hurt most."
        );
    }
}
