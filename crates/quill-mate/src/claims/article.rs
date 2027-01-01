use super::Page;
use super::close::telling;
use quill_book::words::{count, plain, sentences};
use std::collections::{BTreeMap, BTreeSet};

pub const LINES: usize = 6;
pub const SHARED: usize = 2;
const ENOUGH: usize = 3;
const PART: usize = 3;
const LEAST: usize = 4;
const LONGEST: usize = 90;
const CHANGES: &str = "melts boils freezes burns sleeps";
const NUMBERS: [&str; 34] = [
    "once",
    "twice",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
    "eleven",
    "twelve",
    "thirteen",
    "fourteen",
    "fifteen",
    "sixteen",
    "seventeen",
    "eighteen",
    "nineteen",
    "twenty",
    "thirty",
    "forty",
    "fifty",
    "sixty",
    "seventy",
    "eighty",
    "ninety",
    "hundred",
    "thousand",
    "million",
    "dozen",
    "half",
    "percent",
];

pub fn has_number(text: &str) -> bool {
    let is_number = |word: &String| {
        word.contains(|letter: char| letter.is_ascii_digit()) || NUMBERS.contains(&word.as_str())
    };
    plain(text).iter().any(is_number)
}

fn is_sentence(text: &str) -> bool {
    (LEAST..=LONGEST).contains(&count(text))
}

fn needed(topic: &str, title: &str) -> BTreeSet<String> {
    let title = telling(title);
    match topic.rsplit_once(" of ") {
        Some((_, end)) if title.is_disjoint(&telling(end)) => telling(end),
        _ => BTreeSet::new(),
    }
}

pub fn lines_of(page: &Page, claim: &str, topic: &str) -> Vec<String> {
    let needed = needed(topic, &page.title);
    let mut lines = lines(&page.text, &format!("{claim} {topic}"));
    lines.retain(|line| needed.is_empty() || !telling(line).is_disjoint(&needed));
    lines
}

fn lines(article: &str, claim: &str) -> Vec<String> {
    let all: Vec<String> = article
        .lines()
        .flat_map(sentences)
        .filter(|own| is_sentence(own))
        .collect();
    let all_roots: Vec<BTreeSet<String>> = all.iter().map(|own| telling(own)).collect();
    let mut known: BTreeMap<&str, usize> = BTreeMap::new();
    for root in all_roots.iter().flatten() {
        *known.entry(root).or_default() += 1;
    }
    let wanted = telling(claim);
    let many = all.len() as f32;
    let needs_number = has_number(claim);
    let changes = telling(CHANGES);
    let changes: BTreeSet<&String> = wanted.intersection(&changes).collect();
    let weight = |place: usize| {
        let shared = all_roots[place].intersection(&wanted);
        let shared: Vec<&str> = shared.map(String::as_str).collect();
        let many_shared = shared.len();
        let has_change = changes.iter().any(|own| all_roots[place].contains(*own));
        let is_near = has_change || many_shared >= ENOUGH || many_shared * PART >= wanted.len();
        let is_near = is_near && (changes.is_empty() || has_change);
        let is_near = is_near && many_shared >= SHARED;
        let is_near = is_near && (!needs_number || has_number(&all[place]));
        let rare = |root: &&str| (1.0 + many / known[*root] as f32).ln();
        is_near.then(|| shared.iter().map(rare).sum::<f32>())
    };
    let own = (0..all.len()).filter_map(|place| Some((weight(place)?, place)));
    let mut own: Vec<(f32, usize)> = own.collect();
    own.sort_by(|one, two| two.0.total_cmp(&one.0).then(one.1.cmp(&two.1)));
    let own = own.into_iter().take(LINES);
    own.map(|(_, place)| all[place].trim().to_owned()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_article_about_the_matter_has_to_name_the_thing() {
        let text =
            "The melting point of mercury is 234 kelvins. The melting point of salt is high.";
        let page = |title: &str| Page {
            title: title.into(),
            text: text.into(),
            link: String::new(),
        };
        let own = lines_of(
            &page("Melting point"),
            "Salt melts at 800",
            "Melting point of salt",
        );
        assert!(own.is_empty(), "{own:?}");
        let own = lines_of(
            &page("Salt"),
            "The melting point is high",
            "Melting point of salt",
        );
        assert_eq!(own.len(), 2);
    }

    #[test]
    fn what_melts_is_not_compared_with_what_boils() {
        let salt = "Salted water boils at 108 degrees and freezes at minus 21 degrees.";
        let own = lines(salt, "Salt melts at eight hundred degrees in water.");
        assert!(own.is_empty(), "{own:?}");
        let wax = "Beeswax has a low melting point of 62 to 64 degrees.";
        let long = "Beeswax melts at sixty-three and smells of honey and of summer flowers.";
        assert_eq!(lines(wax, long), [wax]);
    }

    #[test]
    fn what_speaks_about_the_claim_is_taken_from_a_long_article() {
        let mut article = String::from(
            "Salt is a mineral. It is mostly sodium chloride.\n\nHistory\nPeople have used it for long.\n",
        );
        for count in 0..200 {
            article.push_str(&format!(
                "The town number {count} sold many kinds of goods. "
            ));
        }
        article
            .push_str("\nMelting\nSalt melts at 801 degrees. That is hot enough for iron to glow.");
        let own = lines(&article, "Salt melts at five hundred degrees.");
        assert_eq!(own, ["Salt melts at 801 degrees."]);
        let own = lines(&article, "Salt is a mineral.");
        assert_eq!(own[0], "Salt is a mineral.");
        assert!(lines("", "Salt").is_empty());
    }
}
