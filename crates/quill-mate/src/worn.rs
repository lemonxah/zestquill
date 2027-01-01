use super::moves::BODY;
use super::paragraphs::name_again;
use super::said;
use super::stale::Hit;
use quill_book::book::{Book, By};
use quill_book::words::{count, lines, plain, root, sentences, told};
use std::collections::{HashMap, HashSet};
use std::ops::Range;

const LOOKS_AT: usize = 6;
const RUN: usize = 4;
const RUN_LETTERS: usize = 14;
const LONG_WORD: usize = 5;
const LEAST: usize = 4;
const SHORTEST: usize = 3;
const NEAR: usize = 3;
const TAG: usize = 9;
const BARE: usize = 2;
const TAGS: [&str; 11] = [
    "jaw",
    "knuckles",
    "voice",
    "eyes",
    "gaze",
    "expression",
    "brow",
    "brows",
    "tone",
    "lips",
    "face",
];
const TONES: [&str; 8] = [
    "voice",
    "tone",
    "expression",
    "brow",
    "brows",
    "gaze",
    "jaw",
    "knuckles",
];
const SCENERY: usize = 3;
const PERSONS: [&str; 7] = ["she", "he", "they", "her", "his", "their", "i"];
const CLOSE: usize = 2;
const WAYS: [&str; 10] = [
    "back", "to", "at", "away", "on", "up", "down", "towards", "toward", "over",
];
const GESTURE: usize = 18;
const LIMBS: [(&str, &[&str]); 5] = [
    (
        "hand",
        &[
            "hand", "hands", "fingers", "grip", "fist", "fists", "palm", "arm", "knuckles",
        ],
    ),
    ("shoulder", &["shoulder", "shoulders"]),
    ("eyes", &["eyes", "gaze", "eye", "glance"]),
    ("brow", &["brow", "brows", "forehead"]),
    ("heart", &["heart", "pulse", "heartbeat", "breath", "chest"]),
];
const FAR: usize = 12;
const PARTS: [(usize, usize); 2] = [(8, 1), (5, 3)];
const MOST_AGAIN: usize = 6;
const MOST: usize = 6;
const LETTERS: usize = 4;
const OFTEN: usize = 3;
const MARKS: [char; 3] = ['"', '\u{201c}', '\u{201d}'];
const SMALL: [&str; 30] = [
    "with", "from", "that", "then", "into", "over", "back", "them", "than", "when", "where",
    "there", "what", "does", "this", "they", "have", "before", "after", "through", "behind",
    "again", "about", "against", "without", "their", "still", "only", "says", "said",
];

fn is_full(word: &str) -> bool {
    word.chars().count() >= LETTERS && !SMALL.contains(&word)
}

fn is_body(word: &str) -> bool {
    BODY.contains(&word)
}

pub fn worn(book: &Book) -> Vec<String> {
    let hers = book.pieces.iter().rev().filter(|own| own.by == By::Mate);
    let mut counts: HashMap<String, usize> = HashMap::new();
    for piece in hers.take(LOOKS_AT) {
        let mut own: HashSet<String> = HashSet::new();
        for sentence in sentences(&piece.text) {
            let words = plain(&told(&sentence));
            for pair in words.windows(2) {
                let is_named = pair.iter().any(|word| {
                    let word = word.strip_suffix("'s").unwrap_or(word).to_owned();
                    book.stage
                        .cast
                        .iter()
                        .any(|card| card.is_named(std::slice::from_ref(&word)))
                });
                if pair.iter().all(|word| is_full(word)) && !is_named {
                    own.insert(pair.join(" "));
                }
            }
        }
        for pair in own {
            *counts.entry(pair).or_default() += 1;
        }
    }
    let least = |pair: &str| OFTEN - usize::from(pair.split(' ').any(is_body));
    let mut found: Vec<(usize, String)> = counts
        .into_iter()
        .filter(|(pair, count)| *count >= least(pair))
        .map(|(pair, count)| (count, pair))
        .collect();
    found.sort_by(|one, two| two.0.cmp(&one.0).then_with(|| one.1.cmp(&two.1)));
    found.truncate(MOST);
    found.into_iter().map(|(_, pair)| pair).collect()
}

pub fn last_start(book: &Book) -> Option<String> {
    let last = book.last_by(By::Mate)?;
    let words: Vec<&str> = last.text.split_whitespace().take(3).collect();
    (words.len() == 3).then(|| words.join(" ").replace(['"', '\u{201c}', '\u{201d}'], ""))
}

fn runs(text: &str) -> Vec<Vec<String>> {
    let words = plain(text);
    let runs = words.windows(RUN).filter(|run| {
        let long: Vec<usize> = run.iter().map(|word| word.chars().count()).collect();
        long.iter().sum::<usize>() >= RUN_LETTERS && long.iter().any(|long| *long >= LONG_WORD)
    });
    runs.map(<[String]>::to_vec).collect()
}

fn tags(sentence: &str) -> Vec<(Range<usize>, String)> {
    let quotes = said::quotes(sentence);
    let is_told = |at: &usize| !quotes.iter().any(|quote| quote.place.contains(at));
    let ends: Vec<usize> = sentence
        .match_indices([',', ';', '.', '!', '?', '\u{2014}'])
        .map(|(at, _)| at)
        .filter(is_told)
        .collect();
    let pairs = ends.windows(2);
    let found = pairs.filter_map(|pair| {
        let part = &sentence[pair[0]..pair[1]];
        let words = plain(part);
        let [whose, what, ..] = &words[..] else {
            return None;
        };
        let rest = &sentence[pair[1]..];
        let next = plain(rest);
        let goes_on =
            matches!(&next[..], [then, way, ..] if then == "then" && WAYS.contains(&way.as_str()));
        let is_tag = part.starts_with(',')
            && ["his", "her", "their"].contains(&whose.as_str())
            && TAGS.contains(&what.as_str())
            && words.len() <= TAG
            && !goes_on;
        let lead = sentence[..pair[0]].rsplit(['.', '!', '?']).next();
        let is_bare = lead.is_some_and(|lead| count(lead) <= BARE && !lead.contains(MARKS));
        let is_inside = is_bare && rest.starts_with(',');
        let end = pair[1] + usize::from(is_inside);
        is_tag.then(|| (pair[0]..end, what.clone()))
    });
    found.collect()
}

fn untagged(sentence: &str, known: &HashSet<String>) -> String {
    let mut text = sentence.to_owned();
    for (place, what) in tags(sentence).into_iter().rev() {
        if known.contains(&what) {
            text.replace_range(place, "");
        }
    }
    text
}

fn tones(sentence: &str) -> impl Iterator<Item = String> {
    let tags = tags(sentence).into_iter().map(|tag| tag.1);
    tags.filter(|what| TONES.contains(&what.as_str()))
}

pub fn even(book: &Book, lines: &mut [Vec<String>]) {
    let hers = book.pieces.iter().rev().filter(|own| own.by == By::Mate);
    let near = hers.take(CLOSE).flat_map(|own| sentences(&own.text));
    let mut known: HashSet<String> = near
        .flat_map(|one| tones(&one).collect::<Vec<_>>())
        .collect();
    for one in lines.iter_mut().flatten() {
        let own: Vec<String> = tones(one).collect();
        *one = untagged(one, &known);
        known.extend(own);
    }
}

fn limb(word: &str) -> Option<&'static str> {
    LIMBS
        .iter()
        .find(|(_, all)| all.contains(&word))
        .map(|(name, _)| *name)
}

fn gesture(sentence: &str) -> Option<String> {
    let telling = told(sentence);
    let words = plain(&telling);
    let [whose, what, ..] = &words[..] else {
        return None;
    };
    let is_whose = ["his", "her", "their"].contains(&whose.as_str()) || whose.ends_with("'s");
    let first = limb(what).filter(|_| is_whose && words.len() <= GESTURE)?;
    if telling.contains('"') {
        return None;
    }
    let mut limbs: Vec<&str> = words.iter().filter_map(|word| limb(word)).collect();
    limbs.sort_unstable();
    limbs.dedup();
    if limbs.len() > 1 {
        return Some(limbs.join(" "));
    }
    let next = words[2..].iter().find(|word| !word.ends_with("ly"))?;
    Some(format!("{first} {}", root(next)))
}

pub fn still(book: &Book, lines: &mut [Vec<String>]) {
    let hers = book.pieces.iter().rev().filter(|own| own.by == By::Mate);
    let near = hers.take(NEAR).flat_map(|own| sentences(&own.text));
    let mut known: HashSet<String> = near.filter_map(|one| gesture(&one)).collect();
    for line in lines {
        let mut at = 0;
        while at < line.len() {
            let Some(own) = gesture(&line[at]) else {
                at += 1;
                continue;
            };
            let is_lead = at == 0 && line.get(1).is_none_or(|next| is_spoken(next));
            if known.insert(own) || is_lead {
                at += 1;
            } else {
                let old = line.remove(at);
                if at == 0 {
                    name_again(book, &old, line);
                }
            }
        }
    }
}

fn scenery(book: &Book, sentence: &str) -> Option<HashSet<String>> {
    let is_named = |word: &String| {
        let bare = word.strip_suffix("'s").unwrap_or(word).to_owned();
        let bare = std::slice::from_ref(&bare);
        book.stage.cast.iter().any(|card| card.is_named(bare))
    };
    if sentence.contains(MARKS) {
        return None;
    }
    let words = plain(sentence);
    let first = words.first()?;
    if PERSONS.contains(&first.as_str()) || is_named(first) {
        return None;
    }
    let full = words.iter().filter(|word| is_full(word) && !is_named(word));
    let full: HashSet<String> = full.map(|word| root(word).to_owned()).collect();
    (full.len() >= SCENERY).then_some(full)
}

pub fn without_old_scenery(book: &Book, lines: &mut [Vec<String>]) {
    let hers = book.pieces.iter().rev().filter(|own| own.by == By::Mate);
    let near = hers.take(NEAR).flat_map(|own| sentences(&own.text));
    let mut known: Vec<HashSet<String>> = near.filter_map(|one| scenery(book, &one)).collect();
    let mut is_start = true;
    for line in lines {
        line.retain(|sentence| {
            let is_first = std::mem::take(&mut is_start);
            let Some(own) = scenery(book, sentence) else {
                return true;
            };
            let is_old = known.iter().any(|known| {
                let same = known.intersection(&own).count();
                let least = if own.len() < SCENERY * 2 { 4 } else { 3 };
                same >= SCENERY && same * 6 >= own.len() * least
            });
            if !is_old || is_first {
                known.push(own);
            }
            !is_old || is_first
        });
    }
}

fn parts(words: &[String], names: &HashSet<String>) -> Vec<Vec<String>> {
    let is_own = |word: &String| {
        let bare = word.strip_suffix("'s").unwrap_or(word);
        is_full(word) && !names.contains(bare)
    };
    let parts = PARTS.iter().flat_map(|(long, least)| {
        let windows = words.windows(*long);
        windows.filter(|part| part.iter().filter(|word| is_own(word)).count() >= *least)
    });
    parts.map(<[String]>::to_vec).collect()
}

pub fn again(book: &Book, text: &str) -> Vec<Hit> {
    let names = book.stage.cast.iter().flat_map(|card| card.names());
    let names: HashSet<String> = names.flat_map(|name| plain(&name)).collect();
    let hers = book.pieces.iter().rev();
    let hers = hers.filter(|own| own.by == By::Mate && own.chapter == book.now);
    let before = hers.take(FAR).flat_map(|own| sentences(&own.text));
    let mut known: HashSet<Vec<String>> =
        before.flat_map(|one| parts(&plain(&one), &names)).collect();
    let mut hits = Vec::new();
    for (line, sentences) in lines(text).into_iter().enumerate() {
        for (place, sentence) in sentences.into_iter().enumerate() {
            let own = parts(&plain(&sentence), &names);
            if let Some(words) = own.iter().find(|part| known.contains(*part)) {
                let words = words.join(" ");
                hits.push(Hit {
                    line,
                    place,
                    sentence,
                    words,
                });
            }
            known.extend(own);
        }
    }
    hits.truncate(MOST_AGAIN);
    hits
}

fn is_spoken(text: &str) -> bool {
    text.starts_with(MARKS) && text.ends_with(MARKS) && count(text) > 0
}

fn short_ones(text: &str) -> Vec<Vec<String>> {
    let quotes = said::quotes(text);
    let spoken = quotes.iter().map(|quote| &text[quote.place.clone()]);
    let spoken = spoken.flat_map(|speech| sentences(speech.trim_matches(MARKS)));
    let words = spoken.map(|one| plain(&one));
    words.filter(|words| words.len() >= SHORTEST).collect()
}

pub struct Known {
    runs: HashSet<Vec<String>>,
    lines: HashSet<Vec<String>>,
    tags: HashSet<String>,
}

impl Known {
    pub fn of(book: &Book) -> Self {
        let hers = book.pieces.iter().rev().filter(|own| own.by == By::Mate);
        let hers: Vec<&str> = hers.map(|own| own.text.as_str()).take(LOOKS_AT).collect();
        let near = hers.iter().take(NEAR).flat_map(|text| sentences(text));
        Self {
            tags: near.flat_map(|one| tags(&one)).map(|tag| tag.1).collect(),
            runs: hers.iter().flat_map(|text| runs(text)).collect(),
            lines: hers.iter().flat_map(|text| short_ones(text)).collect(),
        }
    }

    fn has(&self, text: &str) -> bool {
        self.lines.contains(&plain(text)) || runs(text).iter().any(|run| self.runs.contains(run))
    }

    fn speech(&self, speech: &str) -> Option<String> {
        let parts = sentences(speech);
        let kept: Vec<&str> = parts
            .iter()
            .map(String::as_str)
            .filter(|part| !self.has(part))
            .collect();
        if kept.is_empty() || kept.len() == parts.len() {
            return None;
        }
        let mut text = kept.join(" ");
        if speech.trim_end().ends_with(',') && text.ends_with('.') {
            text.pop();
            text.push(',');
        }
        Some(text)
    }

    fn thinned(&self, sentence: &str) -> String {
        let sentence = &untagged(sentence, &self.tags);
        let quotes = said::quotes(sentence);
        if quotes.is_empty() {
            let is_old = self.has(sentence);
            return if is_old { "" } else { sentence }.to_owned();
        }
        let mut text = sentence.to_owned();
        for quote in quotes.iter().rev() {
            let whole = &sentence[quote.place.clone()];
            let inner = whole.trim_matches(MARKS);
            if let Some(new) = self.speech(inner) {
                text.replace_range(quote.place.clone(), &whole.replacen(inner, &new, 1));
            }
        }
        text
    }

    fn line(&self, line: &[String]) -> Vec<String> {
        let mut kept: Vec<String> = Vec::new();
        let mut has_gap = false;
        for one in line {
            let new = self.thinned(one);
            if new.is_empty() {
                has_gap = true;
                continue;
            }
            match kept.last_mut() {
                Some(last) if has_gap && is_spoken(last) && is_spoken(&new) => {
                    last.pop();
                    last.push(' ');
                    last.extend(new.chars().skip(1));
                }
                _ => kept.push(new),
            }
            has_gap = false;
        }
        kept
    }

    pub fn thin(&self, lines: &mut [Vec<String>]) {
        let thin: Vec<Vec<String>> = lines.iter().map(|line| self.line(line)).collect();
        let left: usize = thin.iter().flatten().map(|one| count(one)).sum();
        if left < LEAST {
            return;
        }
        for (line, thin) in lines.iter_mut().zip(thin) {
            *line = thin;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quill_book::samples::book;
    use quill_book::words::{joined, lines};

    #[test]
    fn a_gesture_is_not_told_in_every_answer() {
        let mut book = book();
        let before = "Tobin's hand tightened on Mara's shoulder. Mara's eyes widened at the words.";
        book.add(By::Mate, before, Vec::new());
        let text = "Tobin nods. His grip on her shoulder tightened, a silent reassurance. \"We go.\"\n\nTobin's fingers pressed into Mara's shoulder. \"We go now.\"\n\nMara's eyes flicked to the door. Her hand closes around the key.";
        let mut lines = lines(text);
        still(&book, &mut lines);
        assert_eq!(
            joined(&lines),
            "Tobin nods. \"We go.\"\n\nTobin's fingers pressed into Mara's shoulder. \"We go now.\"\n\nMara's eyes flicked to the door. Her hand closes around the key."
        );
    }

    #[test]
    fn the_same_scenery_is_not_told_twice() {
        let mut book = book();
        let before =
            "Mara nods. Water seeps through the cracks in the floor and runs to the hearth.";
        book.add(By::Mate, before, Vec::new());
        let text = "Water seeps through the cracks in the floor.\n\nMara sits down. Outside, water seeps in through the cracks of the floor. The wind takes two tiles from the roof.\n\nA gust of wind takes another tile from the roof. Mara seeps water through the cracks. \"Water seeps through the cracks in the floor.\" The candle dies.";
        let mut lines = lines(text);
        without_old_scenery(&book, &mut lines);
        assert_eq!(
            joined(&lines),
            "Water seeps through the cracks in the floor.\n\nMara sits down. The wind takes two tiles from the roof.\n\nMara seeps water through the cracks. \"Water seeps through the cracks in the floor.\" The candle dies."
        );
    }

    #[test]
    fn an_aside_goes_with_both_of_its_commas() {
        let known: HashSet<String> = ["expression", "voice", "gaze"].map(str::to_owned).into();
        for (text, wanted) in [
            ("Jem, her expression serious, nodded.", "Jem nodded."),
            (
                "\"No,\" she said, her voice low, and left.",
                "\"No,\" she said, and left.",
            ),
            (
                "Mara nods at him, her expression grave, then leaves.",
                "Mara nods at him, then leaves.",
            ),
            (
                "Mara stops, her gaze on the door, then back on Jem.",
                "Mara stops, her gaze on the door, then back on Jem.",
            ),
        ] {
            assert_eq!(untagged(text, &known), wanted);
        }
    }

    #[test]
    fn words_that_come_again_and_again_are_found() {
        let mut book = book();
        for text in [
            "Mara puts her bandaged hand on the wooden table.",
            "\"No,\" says Mara, her bandaged hand on the wooden table.",
            "Mara wipes the wooden table. \"The bandaged fool is gone.\"",
        ] {
            book.add(By::Writer, "Jem waits.", Vec::new());
            book.add(By::Mate, text, Vec::new());
        }
        assert_eq!(worn(&book), ["wooden table", "bandaged hand"]);
        assert_eq!(last_start(&book).unwrap(), "Mara wipes the");
    }

    fn thinned(before: &str, text: &str) -> String {
        let mut book = book();
        book.add(By::Mate, before, Vec::new());
        let mut lines = lines(text);
        Known::of(&book).thin(&mut lines);
        joined(&lines)
    }

    #[test]
    fn a_phrase_that_was_there_before_is_left_out() {
        let storm = "Mara stirs. \"Storm's not letting up. The soup is out.\"";
        for (text, wanted) in [
            (
                "\"Eat. Storm's not letting up. You need it.\" She sits down.",
                "\"Eat. You need it.\" She sits down.",
            ),
            (
                "\"Take the room. Storm's not letting up,\" she says at last.",
                "\"Take the room,\" she says at last.",
            ),
            (
                "Mara nods to the stairs. The storm's not letting up at all.",
                "Mara nods to the stairs.",
            ),
            ("\"Storm's not letting up.\"", "\"Storm's not letting up.\""),
            (
                "Mara nods to the stairs. \"The soup is out. Sam is a grown man.\"",
                "Mara nods to the stairs. \"Sam is a grown man.\"",
            ),
            (
                "\"The storm is over,\" says Mara. She opens the door.",
                "\"The storm is over,\" says Mara. She opens the door.",
            ),
        ] {
            assert_eq!(thinned(storm, text), wanted);
        }
    }

    #[test]
    fn how_a_voice_sounds_is_not_told_every_time() {
        let before = "\"No,\" says Mara, her voice firm. She sits down, her eyes on the door.";
        for (text, wanted) in [
            (
                "\"Go,\" she says, her voice low, and turns away.",
                "\"Go,\" she says, and turns away.",
            ),
            (
                "Mara nods, her eyes steady. \"Tea, her voice, all of it.\"",
                "Mara nods. \"Tea, her voice, all of it.\"",
            ),
            (
                "Mara nods, her hands full of bread.",
                "Mara nods, her hands full of bread.",
            ),
            (
                "\"Go now.\" She sits down, her eyes on the door. \"I mean it.\"",
                "\"Go now.\" She sits down. \"I mean it.\"",
            ),
        ] {
            assert_eq!(thinned(before, text), wanted);
        }
        let before = "Mara leans back in the chair. \"No.\"";
        let text = "\"Go now.\" She leans back in the chair. \"I mean it.\"";
        assert_eq!(thinned(before, text), "\"Go now. I mean it.\"");
    }

    #[test]
    fn a_new_story_has_no_worn_words() {
        let mut book = book();
        assert!(worn(&book).is_empty() && last_start(&book).is_none());
        book.add(By::Mate, "Mara puts her bandaged hand away.", Vec::new());
        assert!(worn(&book).is_empty());
    }

    #[test]
    fn a_tone_is_told_once_in_a_while_when_one_writer_tells_all() {
        let mut book = book();
        book.add(By::Mate, "\"No,\" says Mara, her voice firm.", Vec::new());
        let text = "\"Go,\" she says, her voice low, and sits down, her eyes on the door. Tobin nods, his tone flat. \"Go,\" he says, his tone flat, and stays.";
        let mut lines = lines(text);
        even(&book, &mut lines);
        let wanted = "\"Go,\" she says, and sits down, her eyes on the door. Tobin nods, his tone flat. \"Go,\" he says, and stays.";
        assert_eq!(joined(&lines), wanted);
    }

    #[test]
    fn sentences_that_say_what_was_said_before_are_found() {
        let mut book = book();
        book.add(
            By::Mate,
            "Mara looks around the crowded kitchen again.",
            Vec::new(),
        );
        let text = "Tobin looks around the crowded kitchen. He looks around.\n\nThe brown horse sleeps beside the table. The brown horse sleeps beside the bench.";
        let hits = again(&book, text);
        let found: Vec<(usize, usize)> = hits.iter().map(|hit| (hit.line, hit.place)).collect();
        assert_eq!(found, [(0, 0), (2, 1)]);
        assert_eq!(hits[0].words, "looks around the crowded kitchen");
        assert!(again(&book, "Mara gives the kettle to Tobin and Jem.").is_empty());
    }
}
