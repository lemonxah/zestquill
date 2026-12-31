use crate::list::{self, COMMON, Kind, Signs};
use crate::speller::Speller;
use crate::words::{MARKS, capital, plain};

const MOST: usize = 5;
const CHANGE: u32 = 10;
const MISSED: u32 = 8;
const SOUND: u32 = 7;
const TURN: u32 = 6;
const OFTEN: u32 = 4;
const DOUBLE: u32 = 5;
const MARK: u32 = 3;
const SPLIT: u32 = 9;
const FAR: u32 = 1000;
const LONGEST: usize = 40;
const VOWELS: &str = "aeiouy";
const SHORT: [&str; 58] = [
    "a", "all", "am", "an", "and", "any", "are", "as", "at", "be", "but", "by", "can", "do", "for",
    "go", "had", "has", "he", "her", "him", "his", "how", "i", "if", "in", "is", "it", "lot",
    "may", "me", "my", "no", "not", "now", "of", "off", "on", "one", "or", "our", "out", "own",
    "she", "so", "the", "to", "too", "two", "up", "us", "was", "way", "we", "who", "why", "yet",
    "you",
];
const FREQUENT: [&str; 64] = [
    "about", "again", "against", "always", "another", "around", "because", "been", "before",
    "behind", "breath", "brought", "caught", "could", "does", "door", "down", "each", "enough",
    "even", "every", "friend", "from", "guard", "have", "into", "just", "knew", "know", "like",
    "looked", "made", "might", "more", "never", "night", "nothing", "only", "other", "piece",
    "quite", "right", "said", "should", "some", "still", "than", "that", "the", "their", "them",
    "then", "there", "they", "this", "thought", "through", "very", "were", "what", "which", "with",
    "would", "your",
];
const SOUNDS: [&str; 8] = ["ck", "cs", "sz", "fv", "gj", "mn", "dt", "bp"];

fn swap(one: char, two: char) -> u32 {
    let is_vowel = |letter: char| VOWELS.contains(letter);
    let is_pair = |pair: &&str| pair.contains(one) && pair.contains(two);
    if one == two {
        0
    } else if is_vowel(one) && is_vowel(two) || SOUNDS.iter().any(is_pair) {
        SOUND
    } else {
        CHANGE
    }
}

fn single(word: &[char], at: usize) -> u32 {
    if word[at] == '\'' {
        MARK
    } else if at > 0 && word[at - 1] == word[at] {
        DOUBLE
    } else {
        CHANGE
    }
}

fn missed(word: &[char], at: usize) -> u32 {
    single(word, at).min(MISSED)
}

fn cost(from: &[char], to: &[char], most: u32) -> Option<u32> {
    let mut older = vec![FAR; to.len() + 1];
    let mut old = vec![0; to.len() + 1];
    for at in 0..to.len() {
        old[at + 1] = old[at] + missed(to, at);
    }
    for (row, letter) in from.iter().enumerate() {
        let mut new = vec![old[0] + single(from, row); to.len() + 1];
        for (at, other) in to.iter().enumerate() {
            let mut best = old[at] + swap(*letter, *other);
            best = best.min(old[at + 1] + single(from, row));
            best = best.min(new[at] + missed(to, at));
            let is_turned = row > 0 && at > 0 && from[row - 1] == *other && to[at - 1] == *letter;
            if is_turned && letter != other {
                best = best.min(older[at - 1] + TURN);
            }
            new[at + 1] = best;
        }
        if new.iter().min().is_some_and(|best| *best > most) {
            return None;
        }
        (older, old) = (old, new);
    }
    old.last().copied().filter(|cost| *cost <= most)
}

fn mask(word: &str) -> u32 {
    word.bytes().fold(0, |mask, letter| {
        let letter = letter.to_ascii_lowercase();
        match letter {
            b'a'..=b'z' => mask | 1 << (letter - b'a'),
            _ => mask,
        }
    })
}

fn is_near(one: u32, two: u32) -> bool {
    (one & !two).count_ones() <= 2 && (two & !one).count_ones() <= 2
}

fn dressed(like: &str, word: &str) -> String {
    let is_loud = word.chars().count() > 1 && !word.chars().any(char::is_lowercase);
    if is_loud {
        like.to_uppercase()
    } else if word.starts_with(char::is_uppercase) {
        capital(like)
    } else {
        like.to_owned()
    }
}

struct Wanted {
    letters: Vec<char>,
    mask: u32,
    most: u32,
    is_of_other_side: bool,
}

impl Wanted {
    fn rank(&self, like: &str, signs: Signs) -> Option<u32> {
        let long = like.chars().count();
        if long.abs_diff(self.letters.len()) > 2 || !is_near(self.mask, mask(like)) {
            return None;
        }
        let own: Vec<char> = like.to_lowercase().chars().collect();
        let cost = cost(&self.letters, &own, self.most)?;
        let is_turned = own.len() > 1 && self.letters.starts_with(&[own[1], own[0]]);
        let other_start = own.first() != self.letters.first() && !is_turned;
        let odd = [
            (!signs.is_common, 4),
            (other_start, 6),
            (signs.is_rude, 12),
            (like.starts_with(char::is_uppercase), 2),
        ];
        let odd: u32 = odd.iter().filter(|own| own.0).map(|own| own.1).sum();
        if cost == 0 || self.is_of_other_side && signs.is_of_one_side() {
            return Some(cost / 2);
        }
        let often = if FREQUENT.contains(&like) { OFTEN } else { 0 };
        Some((cost + odd).saturating_sub(often))
    }
}

impl Speller {
    fn split(&self, low: &str) -> Vec<(u32, String)> {
        let is_part = |part: &str| match part.len() {
            0..=3 => SHORT.contains(&part),
            _ => list::find(part, self.kind).is_some_and(|own| own.is_common),
        };
        let ways = low.char_indices().skip(1).map(|(at, _)| low.split_at(at));
        let ways = ways.filter(|(first, second)| is_part(first) && is_part(second));
        let ways = ways.map(|(first, second)| {
            let cost = if first == "a" { MARK } else { SPLIT };
            (cost, format!("{first} {second}"))
        });
        ways.collect()
    }

    pub fn likes(&self, word: &str) -> Vec<String> {
        let own = plain(word);
        let (own, end) = match own.strip_suffix("'s") {
            Some(start) => (start.to_owned(), "'s"),
            None => (own, ""),
        };
        let low = own.to_lowercase();
        let letters: Vec<char> = low.chars().collect();
        if letters.len() > LONGEST {
            return Vec::new();
        }
        let wanted = Wanted {
            mask: mask(&low),
            most: match letters.len() {
                0..=3 => CHANGE,
                4..=5 => CHANGE + DOUBLE,
                _ => CHANGE * 2 + MARK,
            },
            letters,
            is_of_other_side: list::find(&low, Kind::Any).is_some(),
        };
        let rank =
            |(like, signs): (&str, Signs)| Some((wanted.rank(like, signs)?, like.to_owned()));
        let names = self.own.iter().map(|word| (word.as_str(), COMMON));
        let mut found: Vec<(u32, String)> = names.filter_map(rank).collect();
        found.extend(list::all(self.kind).filter_map(rank));
        found.extend(self.split(&low));
        if let Some(owner) = low.strip_suffix('s').filter(|own| self.fits(own)) {
            found.push((SPLIT, format!("{owner}'s")));
        }
        found.sort();
        let has_curl = word.contains(MARKS[1]);
        let mut likes: Vec<String> = Vec::new();
        for (_, like) in found {
            let like = format!("{}{end}", dressed(&like, &own));
            let like = if has_curl {
                like.replace(MARKS[0], "\u{2019}")
            } else {
                like
            };
            if !likes.iter().any(|own| own.eq_ignore_ascii_case(&like)) {
                likes.push(like);
            }
            if likes.len() == MOST {
                break;
            }
        }
        likes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn first(word: &str) -> String {
        let likes = Speller::default().likes(word);
        likes.first().cloned().unwrap_or_default()
    }

    #[test]
    fn the_word_that_was_meant_comes_first() {
        for (word, meant) in [
            ("recieve", "receive"),
            ("teh", "the"),
            ("definately", "definitely"),
            ("seperate", "separate"),
            ("accomodate", "accommodate"),
            ("Wendesday", "Wednesday"),
            ("wednesday", "Wednesday"),
            ("untill", "until"),
            ("tommorow", "tomorrow"),
            ("becuase", "because"),
            ("goverment", "government"),
            ("whispred", "whispered"),
            ("dont", "don't"),
            ("ive", "I've"),
            ("alot", "a lot"),
            ("infront", "in front"),
            ("thier", "their"),
            ("occured", "occurred"),
            ("neccessary", "necessary"),
            ("rythm", "rhythm"),
            ("embarassed", "embarrassed"),
            ("RECIEVED", "RECEIVED"),
            ("beleive", "believe"),
            ("freind", "friend"),
            ("suprised", "surprised"),
            ("wierd", "weird"),
            ("shoudl", "should"),
            ("hte", "the"),
            ("gaurd", "guard"),
            ("peice", "piece"),
            ("wich", "which"),
            ("woud", "would"),
            ("sowrd", "sword"),
        ] {
            let likes = Speller::default().likes(word);
            assert_eq!(first(word), meant, "{word}: {likes:?}");
        }
    }

    #[test]
    fn names_of_the_book_are_offered_and_marks_keep_their_look() {
        let mut own = Speller::new(Kind::British);
        own.learn("Tobin of Aldmoor");
        assert_eq!(own.likes("Aldmor\u{2019}s")[0], "Aldmoor\u{2019}s");
        assert_eq!(own.likes("tobin")[0], "Tobin");
        assert_eq!(own.likes("color")[0], "colour");
        assert_eq!(own.likes("traveler")[0], "traveller");
        assert!(!own.likes("colar").contains(&"color".to_owned()));
        assert!(own.likes("womans").contains(&"woman's".to_owned()));
        assert!(own.likes("xqzzkwv").is_empty());
        assert!(own.likes(&"a".repeat(5000)).is_empty());
        assert!(own.likes("").len() <= MOST);
    }
}
