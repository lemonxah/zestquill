use crate::proof::plainly::{find, roots, spans};
use quill_book::words::root;
use std::collections::BTreeSet;
use std::ops::Range;

const SHARED: usize = 3;
const SMALL: [&str; 52] = [
    "a", "an", "the", "is", "are", "was", "were", "be", "been", "it", "its", "they", "their",
    "them", "he", "she", "his", "her", "of", "in", "on", "at", "to", "by", "for", "from", "with",
    "as", "and", "or", "that", "this", "these", "do", "does", "did", "has", "have", "had", "there",
    "said", "when", "where", "who", "which", "what", "than", "so", "but", "if", "also", "more",
];

pub fn telling(text: &str) -> BTreeSet<String> {
    let small: BTreeSet<&str> = SMALL.into_iter().map(root).collect();
    let mut own = roots(text);
    own.retain(|word| !small.contains(word.as_str()));
    own
}

pub fn place(text: &str, words: &str) -> Option<Range<usize>> {
    find(text, words).or_else(|| closest(text, words))
}

fn closest(text: &str, words: &str) -> Option<Range<usize>> {
    let wanted = telling(words);
    let all = spans(text).into_iter();
    let all = all.map(|at| {
        let own = telling(&text[at.clone()]);
        (own.intersection(&wanted).count(), own.len(), at)
    });
    let like = all.filter(|(shared, ..)| *shared >= SHARED && shared * 5 >= wanted.len() * 3);
    let best = like.max_by_key(|(shared, long, _)| (*shared, std::cmp::Reverse(*long)));
    let (_, _, at) = best?;
    let own = text[at.clone()].trim();
    let start = at.start + text[at].find(own)?;
    Some(start..start + own.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "Salt is a mineral composed primarily of sodium chloride (NaCl). It melts \
                        at 801 degrees. People have used it for thousands of years.";

    fn told(words: &str) -> Option<&str> {
        place(TEXT, words).map(|at| &TEXT[at])
    }

    #[test]
    fn words_that_were_changed_lead_to_the_sentence_they_come_from() {
        assert_eq!(told("It melts at 801"), Some("It melts at 801"));
        let first = "Salt is a mineral composed primarily of sodium chloride (NaCl).";
        let changed = "Table salt is made primarily of sodium chloride (NaCl)";
        assert_eq!(told(changed), Some(first));
        for other in [
            "Salt is made of sodium and iron",
            "It is used in the north of the land",
            "",
        ] {
            assert_eq!(told(other), None, "{other}");
        }
    }
}
