use super::facts::{Basis, Fact};
use super::plainly::spans;
use quill_book::Field;
use quill_book::notes::roots;
use quill_book::words::{count, root};
use std::collections::BTreeSet;
use std::ops::Range;

const MOST: usize = 6;
const OTHERS: usize = 2;
const LEAST: usize = 4;
const NAME: usize = 1;
const WORD: usize = 2;
const ENOUGH: usize = 5;
const ENOUGH_NOW: usize = 4;
const SMALL: [&str; 46] = [
    "about", "above", "after", "again", "always", "another", "away", "back", "because", "been",
    "before", "behind", "came", "come", "could", "down", "each", "first", "from", "have", "here",
    "into", "just", "like", "more", "much", "never", "nothing", "once", "only", "other", "over",
    "said", "some", "still", "that", "then", "there", "they", "this", "through", "under", "went",
    "were", "when", "with",
];

pub struct Near<'a> {
    facts: &'a [Fact],
    new: usize,
    roots: Vec<BTreeSet<String>>,
    small: BTreeSet<&'static str>,
    names: BTreeSet<String>,
}

pub struct Pair {
    pub at: Range<usize>,
    pub fact: usize,
}

fn known_roots(fact: &Fact) -> BTreeSet<String> {
    let is_age = matches!(fact.page, Basis::Card(_, Some(Field::Age)));
    if is_age {
        BTreeSet::new()
    } else {
        roots(&fact.text)
    }
}

impl<'a> Near<'a> {
    pub fn new(facts: &'a [Fact], new: usize, names: &str) -> Self {
        Self {
            facts,
            new,
            roots: facts.iter().map(known_roots).collect(),
            small: SMALL.into_iter().map(root).collect(),
            names: roots(names),
        }
    }

    fn score(&self, own: &BTreeSet<String>, fact: usize) -> usize {
        let shared = own.intersection(&self.roots[fact]);
        let shared = shared.filter(|root| !self.small.contains(root.as_str()));
        let weight = shared.map(|root| {
            if self.names.contains(root) {
                NAME
            } else {
                WORD
            }
        });
        weight.sum()
    }

    pub fn others(&self, text: &str, at: &Range<usize>, known: usize) -> Vec<usize> {
        let own = spans(text).into_iter();
        let own = own.filter(|own| own.start < at.end && own.end > at.start);
        let own: BTreeSet<String> = own.flat_map(|own| roots(&text[own])).collect();
        let all = (0..self.facts.len()).filter(|fact| *fact != known);
        let all = all.map(|fact| (self.score(&own, fact), fact));
        let mut all: Vec<(usize, usize)> = all.filter(|(score, _)| *score >= WORD).collect();
        all.sort_by_key(|(score, fact)| (std::cmp::Reverse(*score), *fact));
        all.into_iter().take(OTHERS).map(|(_, fact)| fact).collect()
    }

    pub fn pairs(&self, text: &str, is_known: impl Fn(&Range<usize>, usize) -> bool) -> Vec<Pair> {
        let mut all = Vec::new();
        for at in spans(text) {
            let sentence = &text[at.clone()];
            if count(sentence) < LEAST || sentence.trim_end().ends_with('?') {
                continue;
            }
            let own = roots(sentence);
            let best = (0..self.facts.len()).map(|fact| (self.score(&own, fact), fact));
            let best = best.filter(|(score, fact)| {
                let enough = if *fact < self.new { ENOUGH_NOW } else { ENOUGH };
                *score >= enough
            });
            let best = best.max_by_key(|(score, fact)| (*score, std::cmp::Reverse(*fact)));
            if let Some((score, fact)) = best.filter(|(_, fact)| !is_known(&at, *fact)) {
                all.push((score, Pair { at, fact }));
            }
        }
        all.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
        all.into_iter().take(MOST).map(|(_, pair)| pair).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts(all: &[&str]) -> Vec<Fact> {
        let fact = |text: &&str| Fact {
            text: (*text).into(),
            page: Basis::Chapter(1),
        };
        all.iter().map(fact).collect()
    }

    #[test]
    fn sentences_about_the_same_things_as_a_fact_are_paired() {
        let facts = facts(&[
            "Ines gives the key of the lamp room to Pell.",
            "The Marigold sinks at the north rocks.",
            "The Marigold: A blue boat with one mast.",
            "Ines has never left the island.",
        ]);
        let near = Near::new(&facts, 2, "Ines Pell");
        let text = "Ines took the key of the lamp room out. Ines went home then. At the jetty \
                    lay the Marigold with her one mast.";
        let all = near.pairs(text, |_, _| false);
        assert_eq!(all.len(), 1);
        assert_eq!((all[0].fact, &text[all[0].at.clone()]), (0, &text[..39]));
        assert!(near.pairs(text, |_, fact| fact == 0).is_empty());
        let at = text.find("lay the").unwrap();
        assert_eq!(near.others(text, &(at..at + 20), 2), [1]);
    }
}
