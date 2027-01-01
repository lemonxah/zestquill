use crate::proof::plainly::{find, spans};
use quill_book::words::{plain, root};
use std::collections::BTreeSet;
use std::ops::Range;

const SHARED: usize = 3;
const SMALL: [&str; 52] = [
    "a", "an", "the", "is", "are", "was", "were", "be", "been", "it", "its", "they", "their",
    "them", "he", "she", "his", "her", "of", "in", "on", "at", "to", "by", "for", "from", "with",
    "as", "and", "or", "that", "this", "these", "do", "does", "did", "has", "have", "had", "there",
    "said", "when", "where", "who", "which", "what", "than", "so", "but", "if", "also", "more",
];

const SAME: [(&str, &str); 49] = [
    ("once", "twice"),
    ("thrice", "twice"),
    ("slept", "sleep"),
    ("asleep", "sleep"),
    ("feet", "foot"),
    ("teeth", "tooth"),
    ("geese", "goose"),
    ("mice", "mouse"),
    ("wolves", "wolf"),
    ("knives", "knife"),
    ("froze", "freeze"),
    ("frozen", "freeze"),
    ("sank", "sink"),
    ("sunk", "sink"),
    ("swam", "swim"),
    ("flew", "fly"),
    ("flown", "fly"),
    ("grew", "grow"),
    ("grown", "grow"),
    ("broke", "break"),
    ("broken", "break"),
    ("ate", "eat"),
    ("eaten", "eat"),
    ("drank", "drink"),
    ("drunk", "drink"),
    ("fought", "fight"),
    ("bled", "bleed"),
    ("bred", "breed"),
    ("fed", "feed"),
    ("fell", "fall"),
    ("fallen", "fall"),
    ("risen", "rise"),
    ("ran", "run"),
    ("bitten", "bite"),
    ("shone", "shine"),
    ("spun", "spin"),
    ("built", "build"),
    ("made", "make"),
    ("held", "hold"),
    ("kept", "keep"),
    ("wore", "wear"),
    ("worn", "wear"),
    ("wove", "weave"),
    ("woven", "weave"),
    ("stood", "stand"),
    ("came", "come"),
    ("went", "go"),
    ("died", "die"),
    ("burnt", "burn"),
];

fn first_form(word: &str) -> &str {
    let known = SAME.iter().find(|(own, _)| *own == word);
    known.map_or(word, |(_, first)| first)
}

pub fn telling(text: &str) -> BTreeSet<String> {
    let words = plain(text);
    let words = words.iter().filter(|word| !SMALL.contains(&word.as_str()));
    words
        .map(|word| root(first_form(word)).to_owned())
        .collect()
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
    fn past_and_present_are_the_same_word() {
        let (old, new) = (
            "The horses slept on their feet.",
            "A horse sleeps on one foot",
        );
        let shared = telling(old);
        assert!(
            ["hors", "sleep", "foot"]
                .iter()
                .all(|own| shared.contains(*own))
        );
        assert!(shared.is_subset(&telling(new)));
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
