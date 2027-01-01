use super::heads;
use super::letter;
use quill_book::words::{count, plain};
use serde::{Deserialize, Serialize};
use std::ops::Range;

const PART: usize = 420;
const LONG: usize = 90;
const HEAD: usize = 8;
const WRAPPED: usize = 60;
const WIDEST: usize = 100;
const DEEP: usize = 6;
const TITLES: [&str; 14] = [
    "mr", "mrs", "ms", "dr", "st", "prof", "sgt", "capt", "ca", "bzw", "z.b", "d.h", "e.g", "i.e",
];
const ENDS: [char; 6] = ['.', '!', '?', '\u{2026}', '\u{3002}', '\u{ff1f}'];
const CLOSERS: [char; 9] = [
    '"', '\'', '\u{201d}', '\u{201c}', '\u{2019}', '\u{bb}', '\u{ab}', '*', ')',
];
const BULLETS: [&str; 5] = ["- ", "* ", "+ ", "\u{2022} ", "\u{2013} "];

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Source {
    pub name: String,
    pub text: String,
}

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[serde(default)]
pub struct Spot {
    pub source: usize,
    pub from: usize,
    pub until: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub at: Range<usize>,
    pub is_head: bool,
    pub is_item: bool,
    pub is_titled: bool,
    pub heads: Vec<String>,
    pub sentences: Vec<Range<usize>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    pub source: usize,
    pub rows: Vec<Row>,
}

pub fn told(text: &str) -> String {
    let text = text.replace("**", "");
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn spoken(spot: Spot, sources: &[Source]) -> String {
    let text = sources.get(spot.source).map(|source| &source.text);
    told(
        text.and_then(|text| text.get(spot.from..spot.until))
            .unwrap_or_default(),
    )
}

fn trimmed(text: &str, at: Range<usize>) -> Range<usize> {
    let part = &text[at.clone()];
    let from = at.start + part.len() - part.trim_start().len();
    from..(from + part.trim().len())
}

fn marked(line: &str) -> Option<(usize, usize)> {
    let deep = line.len() - line.trim_start_matches('#').len();
    let rest = line.get(deep..)?;
    let is_head = (1..=DEEP).contains(&deep) && rest.starts_with(' ') && !rest.trim().is_empty();
    is_head.then(|| (deep, line.len() - rest.trim_start().len()))
}

fn bullet(line: &str) -> usize {
    let number = line.trim_start_matches(|letter: char| letter.is_ascii_digit());
    if number.len() < line.len() && (number.starts_with(". ") || number.starts_with(") ")) {
        return line.len() - number.len() + 2;
    }
    let mut bullets = BULLETS.iter();
    let own = bullets.find(|bullet| line.starts_with(**bullet));
    own.map_or(0, |bullet| bullet.len())
}

fn is_bullet(line: &str) -> bool {
    bullet(line.trim_start()) > 0
}

fn is_labelled(line: &str) -> bool {
    line.split_once(": ").is_some_and(|(label, _)| {
        count(label) <= 4 && label.starts_with(char::is_uppercase) && !label.contains(ENDS)
    })
}

fn is_plain_head(line: &str) -> bool {
    let bare = line.trim_end_matches(':');
    let words = count(bare);
    let is_open = !bare.ends_with(|letter: char| {
        letter.is_ascii_punctuation() && !matches!(letter, ')' | '"' | '\'')
    });
    (1..=HEAD).contains(&words)
        && is_open
        && !bare.contains(ENDS)
        && !is_bullet(line)
        && !letter::is_frame(line)
        && bare.starts_with(|letter: char| letter.is_uppercase() || letter.is_ascii_digit())
}

fn blocks(text: &str) -> Vec<Range<usize>> {
    let mut blocks: Vec<Range<usize>> = Vec::new();
    let (mut at, mut is_open) = (0, false);
    let is_narrow = text.lines().all(|line| line.chars().count() <= WIDEST);
    for line in text.split_inclusive('\n') {
        let own = trimmed(text, at..at + line.len());
        at += line.len();
        if own.is_empty() {
            is_open = false;
            continue;
        }
        let bare = &text[own.clone()];
        let last = blocks.last_mut().filter(|_| is_open);
        let is_next = |last: &Range<usize>| {
            let before = text[last.clone()].lines().last().unwrap_or_default();
            let is_long = before.chars().count() >= WRAPPED && marked(before).is_none();
            is_narrow && is_long && marked(bare).is_none() && !is_bullet(bare) && !is_labelled(bare)
        };
        match last {
            Some(last) if is_next(last) => last.end = own.end,
            _ => blocks.push(own),
        }
        is_open = true;
    }
    blocks
}

fn is_name_end(text: &str) -> bool {
    let last = text.rsplit(char::is_whitespace).next().unwrap_or_default();
    let last = last.trim_start_matches(|letter: char| !letter.is_alphanumeric());
    let Some(bare) = last.strip_suffix('.') else {
        return false;
    };
    let is_number =
        (1..=2).contains(&bare.len()) && bare.chars().all(|letter| letter.is_ascii_digit());
    let is_initial = bare.chars().count() == 1 && bare.starts_with(char::is_uppercase);
    is_initial && bare != "I" || is_number || TITLES.contains(&bare.to_lowercase().as_str())
}

fn split_long(text: &str, at: Range<usize>, all: &mut Vec<Range<usize>>) {
    let (mut from, mut words, mut end) = (at.start, 0, at.start);
    for word in text[at.clone()].split_inclusive(char::is_whitespace) {
        end += word.len();
        words += 1;
        if words >= LONG && word.trim_end().ends_with([',', ';', ':']) || words >= LONG * 2 {
            all.push(trimmed(text, from..end));
            (from, words) = (end, 0);
        }
    }
    all.push(trimmed(text, from..at.end));
}

pub fn sentences(text: &str, at: &Range<usize>) -> Vec<Range<usize>> {
    let mut all = Vec::new();
    let mut from = at.start;
    let mut letters = text[at.clone()].char_indices().peekable();
    while let Some((place, letter)) = letters.next() {
        let end = at.start + place + letter.len_utf8();
        let is_last = letters.peek().is_none_or(|(_, next)| next.is_whitespace());
        let part = &text[from..end];
        let bare = part.trim_end_matches(CLOSERS);
        let is_wide = matches!(letter, '\u{3002}' | '\u{ff1f}');
        if (is_last || is_wide) && bare.ends_with(ENDS) && !is_name_end(bare) {
            split_long(text, trimmed(text, from..end), &mut all);
            from = end;
        }
    }
    split_long(text, trimmed(text, from..at.end), &mut all);
    all.retain(|range| text[range.clone()].contains(char::is_alphanumeric));
    all
}

pub fn rows(text: &str) -> Vec<Row> {
    let blocks = blocks(text);
    let has_marks = blocks
        .iter()
        .any(|block| marked(&text[block.clone()]).is_some());
    let mut heads: Vec<(usize, String)> = Vec::new();
    let mut rows = Vec::new();
    for (place, block) in blocks.iter().enumerate() {
        let line = &text[block.clone()];
        let is_followed = place + 1 < blocks.len();
        let head = marked(line).or_else(|| {
            let is_head = !has_marks && is_followed && is_plain_head(line);
            is_head.then_some((1, 0))
        });
        let Some((deep, skip)) = head else {
            let own = trimmed(text, block.start + bullet(line)..block.end);
            rows.push(Row {
                sentences: sentences(text, &own),
                at: own,
                is_head: false,
                is_item: bullet(line) > 0,
                is_titled: false,
                heads: heads.iter().map(|(_, head)| head.clone()).collect(),
            });
            continue;
        };
        let own = trimmed(text, block.start + skip..block.end);
        heads.retain(|(above, _)| *above < deep);
        rows.push(Row {
            at: block.clone(),
            is_head: true,
            is_item: false,
            is_titled: false,
            heads: heads.iter().map(|(_, head)| head.clone()).collect(),
            sentences: vec![own.clone()],
        });
        let name = told(&text[own]);
        heads.push((deep, name.trim_end_matches(':').to_owned()));
    }
    rows.retain(|row| !row.sentences.is_empty());
    let all: Vec<&Row> = rows.iter().collect();
    let is_titled = heads::has_title(&all, &|head| heads::sort_of(head).is_some());
    for row in &mut rows {
        row.is_titled = is_titled && !row.heads.is_empty();
    }
    letter::without_frame(text, rows)
}

fn split_row(text: &str, row: Row) -> Vec<Row> {
    let words = |range: &Range<usize>| count(&text[range.clone()]);
    if words(&row.at) <= PART {
        return vec![row];
    }
    let mut all: Vec<Row> = Vec::new();
    let mut now = 0;
    for sentence in &row.sentences {
        let own = words(sentence);
        match all.last_mut() {
            Some(last) if now + own <= PART => {
                last.at.end = sentence.end;
                last.sentences.push(sentence.clone());
                now += own;
            }
            _ => {
                all.push(Row {
                    at: sentence.clone(),
                    sentences: vec![sentence.clone()],
                    ..row.clone()
                });
                now = own;
            }
        }
    }
    all
}

fn without_bare_heads(rows: Vec<Row>) -> Vec<Row> {
    let mut kept: Vec<Row> = Vec::new();
    for row in rows.into_iter().rev() {
        let last = kept.last();
        let is_deeper = |below: &Row| below.heads.len() > row.heads.len();
        if !row.is_head || last.is_some_and(is_deeper) {
            kept.push(row);
        }
    }
    kept.reverse();
    kept
}

pub fn parts(place: usize, text: &str, is_asked: &dyn Fn(&Row) -> bool) -> Vec<Part> {
    let rows = rows(text).into_iter().filter(is_asked).collect();
    let rows = without_bare_heads(rows).into_iter();
    let rows: Vec<Row> = rows.flat_map(|row| split_row(text, row)).collect();
    let words =
        |rows: &[Row]| -> usize { rows.iter().map(|row| count(&text[row.at.clone()])).sum() };
    let mut groups: Vec<Vec<Row>> = Vec::new();
    for row in rows {
        match groups.last_mut() {
            Some(last) if !row.is_head || last.iter().all(|row| row.is_head) => last.push(row),
            _ => groups.push(vec![row]),
        }
    }
    let mut all: Vec<Vec<Row>> = Vec::new();
    for group in groups {
        let is_fresh = all
            .last()
            .is_none_or(|last| words(last) + words(&group) > PART);
        if is_fresh {
            all.push(Vec::new());
        }
        for row in group {
            let now = all.last().map_or(0, |last| words(last));
            if now + words(std::slice::from_ref(&row)) > PART && now > PART / 3 {
                all.push(Vec::new());
            }
            if let Some(last) = all.last_mut() {
                last.push(row);
            }
        }
    }
    all.retain(|rows| !rows.is_empty());
    let part = |rows| Part {
        source: place,
        rows,
    };
    all.into_iter().map(part).collect()
}

impl Part {
    pub fn heads(&self) -> &[String] {
        self.rows.first().map_or(&[], |row| &row.heads)
    }

    pub fn sentences(&self) -> impl Iterator<Item = &Range<usize>> {
        self.rows.iter().flat_map(|row| &row.sentences)
    }

    pub fn spot(&self, number: usize) -> Option<Spot> {
        let range = self.sentences().nth(number.checked_sub(1)?)?;
        Some(Spot {
            source: self.source,
            from: range.start,
            until: range.end,
        })
    }

    pub fn row_of(&self, spot: Spot) -> Option<&Row> {
        self.rows
            .iter()
            .find(|row| row.at.start <= spot.from && spot.until <= row.at.end)
    }

    pub fn words(&self, text: &str) -> Vec<String> {
        let all = self.sentences().flat_map(|own| plain(&text[own.clone()]));
        all.collect()
    }

    pub fn shown(&self, text: &str) -> String {
        let mut shown = String::new();
        let mut number = 0;
        for row in &self.rows {
            shown.push('\n');
            for sentence in &row.sentences {
                number += 1;
                let sign = if row.is_head { "## " } else { "" };
                let words = told(&text[sentence.clone()]);
                shown.push_str(&format!("{sign}[{number}] {words}\n"));
            }
        }
        shown.trim().to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(text: &str) -> Vec<Vec<String>> {
        let own = |row: Row| {
            let sentences = row.sentences.into_iter();
            sentences.map(|at| told(&text[at])).collect()
        };
        rows(text).into_iter().map(own).collect()
    }

    #[test]
    fn headings_stand_above_their_paragraphs() {
        let text = "# The Marsh\n\nIt is wet.\n\n## People\n### Ilse\nShe draws. She limps.\n## Places\nVerrin is far.";
        let rows = rows(text);
        let heads: Vec<_> = rows.iter().map(|row| row.heads.join("/")).collect();
        let known = [
            "",
            "The Marsh",
            "The Marsh",
            "The Marsh/People",
            "The Marsh/People/Ilse",
            "The Marsh",
            "The Marsh/Places",
        ];
        assert_eq!(heads, known);
        assert_eq!(texts(text)[4], ["She draws.", "She limps."]);
    }

    #[test]
    fn a_text_without_marks_has_headings_too() {
        let text = "PEOPLE\n\nIlse Marrow:\nShe draws maps for whoever pays.\n\nPlaces\n\nVerrin is the capital.\nThe end";
        let rows = rows(text);
        let is_head: Vec<bool> = rows.iter().map(|row| row.is_head).collect();
        assert_eq!(is_head, [true, true, false, true, false, false]);
        assert_eq!(rows[2].heads, ["Ilse Marrow"]);
    }

    #[test]
    fn wrapped_lines_are_one_paragraph_and_lists_are_not() {
        let text = "The river runs through the whole of the valley from the north to\nthe south and nobody has seen its spring.\n- Ilse: draws\n- Corin: limps\nAge: 34";
        assert_eq!(texts(text).len(), 4);
        assert!(texts(text)[0][0].ends_with("spring."));
    }

    #[test]
    fn sentences_end_where_they_end() {
        let text = "Mr. Asante waits... He says: \"Go home. Now.\" J. Crane left on the 3. of May 1961. Is it so?";
        let known = [
            "Mr. Asante waits...",
            "He says: \"Go home.",
            "Now.\"",
            "J. Crane left on the 3. of May 1961.",
            "Is it so?",
        ];
        assert_eq!(texts(text)[0], known);
    }

    #[test]
    fn parts_have_a_size_and_lose_nothing() {
        let line = "The tide comes in twice a day and takes a little of the land. ";
        let whole = format!(
            "# One\n\n{}\n\n# Two\n\n{}",
            line.repeat(100),
            line.repeat(5)
        );
        let parts = parts(0, &whole, &|_| true);
        assert!(parts.len() >= 3);
        for part in &parts {
            let words = part.sentences().map(|at| count(&whole[at.clone()]));
            assert!(words.sum::<usize>() <= PART + 10);
        }
        let all: usize = parts.iter().map(|part| part.sentences().count()).sum();
        assert_eq!(all, 107);
        assert_eq!(parts[1].heads(), ["One"]);
        let endless = "word ".repeat(3000);
        assert!(super::parts(0, &endless, &|_| true).len() >= 6);
        assert!(super::parts(0, "\n \n", &|_| true).is_empty());
    }

    #[test]
    fn a_part_is_shown_with_numbers_and_finds_them_again() {
        let text = "# Ilse\n\nShe draws. She limps.\n\nShe left.";
        let part = &parts(0, text, &|_| true)[0];
        let shown = part.shown(text);
        assert_eq!(
            shown,
            "## [1] Ilse\n\n[2] She draws.\n[3] She limps.\n\n[4] She left."
        );
        let spot = part.spot(3).unwrap();
        let sources = [Source {
            name: String::new(),
            text: text.into(),
        }];
        assert_eq!(spoken(spot, &sources), "She limps.");
        assert!(part.spot(0).is_none() && part.spot(5).is_none());
        assert_eq!(part.row_of(spot).unwrap().sentences.len(), 2);
    }
}
