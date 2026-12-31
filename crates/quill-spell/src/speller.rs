use crate::list::{self, Kind};
use crate::words::{Word, capital, plain, words};
use std::collections::HashSet;
use std::ops::Range;

const ENDS: [&str; 6] = ["'s", "'ll", "'d", "'ve", "'re", "'d've"];
const CLIPPED: [&str; 12] = [
    "em", "tis", "twas", "twere", "twill", "cause", "bout", "til", "ere", "n", "ave", "ello",
];
const PREFIXES: [&str; 22] = [
    "anti", "bi", "co", "de", "ex", "half", "inter", "mid", "multi", "neo", "non", "post", "pre",
    "pro", "pseudo", "re", "semi", "sub", "super", "tri", "ultra", "un",
];
const BUILT: [(&str, usize); 3] = [("ly", 6), ("less", 4), ("like", 3)];
const UN: &str = "un";
const LEAST_AFTER_UN: usize = 6;
const STAMMER: usize = 3;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Speller {
    pub(crate) kind: Kind,
    pub(crate) own: HashSet<String>,
    passed: HashSet<String>,
}

fn is_lower(text: &str) -> bool {
    !text.chars().any(char::is_uppercase)
}

fn squeezed(word: &str, most: usize) -> String {
    let mut own = String::with_capacity(word.len());
    let mut run = 0;
    let mut last = None;
    for letter in word.chars() {
        run = if last == Some(letter) { run + 1 } else { 1 };
        last = Some(letter);
        if run <= most {
            own.push(letter);
        }
    }
    own
}

fn is_stretched(word: &str) -> bool {
    squeezed(word, 2).len() < word.len()
}

pub fn trace(text: &str, range: &Range<usize>) -> String {
    let words = words(text);
    let place = words
        .iter()
        .position(|word| word.range.start <= range.start && range.end <= word.range.end);
    let Some(place) = place else {
        return String::new();
    };
    let near = |place: Option<usize>| {
        let word = place.and_then(|place| words.get(place));
        word.map_or("-", |word| word.text)
    };
    let own = text.get(range.clone()).unwrap_or_default();
    let (before, after) = (near(place.checked_sub(1)), near(Some(place + 1)));
    plain(&format!("{before} {own} {after}")).to_lowercase()
}

impl Speller {
    pub fn new(kind: Kind) -> Self {
        Self {
            kind,
            ..Self::default()
        }
    }

    pub fn learn(&mut self, text: &str) {
        for word in words(text) {
            self.own.insert(plain(word.text));
            for part in word.parts() {
                self.own.insert(plain(part.text));
            }
        }
    }

    pub fn pass(&mut self, trace: &str) {
        self.passed.insert(trace.to_owned());
    }

    fn is_own(&self, word: &str) -> bool {
        let is_family = |end: &str| {
            let name = word.strip_suffix(end);
            name.is_some_and(|name| !is_lower(name) && self.own.contains(name))
        };
        self.own.contains(word) || is_family("s") || is_family("es")
    }

    fn has(&self, word: &str) -> bool {
        self.is_own(word) || list::find(word, self.kind).is_some()
    }

    pub(crate) fn fits(&self, word: &str) -> bool {
        if self.has(word) {
            return true;
        }
        let rest = word.chars().skip(1).collect::<String>();
        let is_loud = !word.chars().any(char::is_lowercase);
        if is_lower(word) || !is_loud && !is_lower(&rest) {
            return false;
        }
        let low = word.to_lowercase();
        self.has(&low) || is_loud && self.has(&capital(&low))
    }

    fn is_built(&self, low: &str) -> bool {
        let ends = BUILT.iter().any(|(end, least)| {
            let start = low.strip_suffix(end);
            start.is_some_and(|start| start.len() >= *least && self.has(start))
        });
        let rest = low.strip_prefix(UN);
        ends || rest.is_some_and(|rest| rest.len() >= LEAST_AFTER_UN && self.has(rest))
    }

    fn is_known(&self, word: &Word) -> bool {
        let own = plain(word.text);
        let low = own.to_lowercase();
        let is_cut = ENDS.iter().any(|end| {
            let start = low.strip_suffix(end).map(str::len);
            start.is_some_and(|start| own.get(..start).is_some_and(|own| self.fits(own)))
        });
        own.chars().count() < 2
            || is_cut
            || self.fits(&own)
            || self.is_built(&low)
            || word.has_mark_after && low.ends_with("in") && self.fits(&format!("{low}g"))
            || word.has_mark_before && CLIPPED.contains(&low.as_str())
            || word.is_broken_off
            || is_stretched(&low) && [2, 1].iter().any(|most| self.fits(&squeezed(&low, *most)))
    }

    fn wrong_parts(&self, word: &Word) -> Vec<Range<usize>> {
        let parts = word.parts();
        let is_fine = |place: usize, part: &Word| {
            let low = part.text.to_lowercase();
            let next = parts.get(place + 1).map(|next| next.text.to_lowercase());
            let is_start = next.is_some_and(|next| next.starts_with(&low));
            let is_last = place + 1 == parts.len();
            !is_last && PREFIXES.contains(&low.as_str())
                || is_start && low.chars().count() <= STAMMER
                || self.is_known(part)
        };
        let wrong = parts.iter().enumerate();
        let wrong = wrong.filter(|(place, part)| !is_fine(*place, part));
        wrong.map(|(_, part)| part.range.clone()).collect()
    }

    pub fn wrong(&self, text: &str) -> Vec<Range<usize>> {
        let mut wrong = Vec::new();
        for word in words(text) {
            if !self.fits(&plain(word.text)) {
                wrong.extend(self.wrong_parts(&word));
            }
        }
        if !self.passed.is_empty() {
            wrong.retain(|range| !self.passed.contains(&trace(text, range)));
        }
        wrong
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wrong<'a>(speller: &Speller, text: &'a str) -> Vec<&'a str> {
        let wrong = speller.wrong(text).into_iter();
        wrong.map(|range| &text[range]).collect()
    }

    fn found(text: &str) -> Vec<&str> {
        wrong(&Speller::default(), text)
    }

    #[test]
    fn wrong_words_are_found_and_right_ones_are_left_alone() {
        let text = "She recieved teh letter on wednesday, and definately read it.";
        assert_eq!(found(text), ["recieved", "teh", "wednesday", "definately"]);
        let text = "\u{201c}I didn\u{2019}t know,\u{201d} she said. The woman\u{2019}s lamp \
                    wasn\u{2019}t lit; they\u{2019}d gone. A well-worn table, half past nine.";
        assert!(found(text).is_empty(), "{:?}", found(text));
    }

    #[test]
    fn speech_in_a_story_is_not_marked() {
        let text = "\u{201c}N-no! W-what? Nooo, wh-where\u{2019}s he goin\u{2019}?\u{201d} Tell \
                    \u{2019}em. \u{2019}Twas late. \u{201c}I didn\u{2019}t mea\u{2014}\u{201d} \
                    Hmmm. Ahhh. STOP! SHE SPOKE ENGLISH. O\u{2019}Brien\u{2019}s caf\u{e9}.";
        assert!(found(text).is_empty(), "{:?}", found(text));
        assert_eq!(
            found("tHe LAMMP and a goldn-red coat"),
            ["tHe", "LAMMP", "goldn"]
        );
    }

    #[test]
    fn names_of_the_book_are_known_in_all_their_forms() {
        let mut own = Speller::default();
        let text = "Tobin Vell\u{2019}s inn. The Vells left. TOBIN! Kharn-born men; vell.";
        assert_eq!(wrong(&own, text).len(), 6);
        own.learn("Old Tobin Vell");
        own.learn("Kharn");
        assert_eq!(wrong(&own, text), ["vell"]);
        own.learn("vell");
        assert!(wrong(&own, text).is_empty());
    }

    #[test]
    fn a_word_is_passed_only_where_it_stands() {
        let mut own = Speller::default();
        let text = "They rode to Aldmoor. Then to Aldmoor again.";
        let first = own.wrong(text).remove(0);
        own.pass(&trace(text, &first));
        assert_eq!(own.wrong(text), std::slice::from_ref(&(30..37)));
        assert_eq!(trace("Aldmoor", &(0..7)), "- aldmoor -");
        assert_eq!(trace("Aldmoor", &(3..90)), "");
        assert!(own.wrong("We rode to Aldmoor. Then we ate.").is_empty());
    }

    #[test]
    fn british_and_american_spelling_can_be_kept_apart() {
        let text = "The grey colour. The gray color.";
        assert!(found(text).is_empty());
        assert_eq!(wrong(&Speller::new(Kind::British), text), ["gray", "color"]);
        let american = Speller::new(Kind::American);
        assert_eq!(wrong(&american, text), ["grey", "colour"]);
    }
}
