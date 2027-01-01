use super::names::bare;
use quill_book::Pronoun;
use quill_book::genre::GUIDES;
use quill_book::words::{has_words, plain, root};

const NEAR: usize = 3;
const EACH: usize = 6;
const SPARE: usize = 4;
const OLDEST: u16 = 9999;
const LIGHT: [&str; 74] = [
    "have",
    "has",
    "had",
    "having",
    "does",
    "done",
    "that",
    "with",
    "from",
    "their",
    "theirs",
    "they",
    "them",
    "this",
    "these",
    "those",
    "which",
    "when",
    "where",
    "there",
    "were",
    "been",
    "being",
    "will",
    "would",
    "shall",
    "should",
    "could",
    "than",
    "then",
    "also",
    "into",
    "onto",
    "about",
    "what",
    "whose",
    "whom",
    "while",
    "because",
    "very",
    "herself",
    "himself",
    "itself",
    "themselves",
    "somebody",
    "someone",
    "something",
    "called",
    "named",
    "person",
    "people",
    "eine",
    "einen",
    "einem",
    "einer",
    "eines",
    "sich",
    "nicht",
    "auch",
    "wird",
    "wurde",
    "werden",
    "sind",
    "sein",
    "seine",
    "seinen",
    "ihre",
    "ihren",
    "ihrem",
    "ihrer",
    "dass",
    "aber",
    "oder",
    "wenn",
];
const NOT: [&str; 14] = [
    "not", "no", "never", "nobody", "none", "neither", "cannot", "can't", "don't", "doesn't",
    "nicht", "nie", "kein", "keine",
];
const EMPTY: [&str; 12] = [
    "unknown",
    "none",
    "nothing",
    "not said",
    "not stated",
    "not mentioned",
    "n/a",
    "unclear",
    "a person",
    "a place",
    "a thing",
    "a group",
];
const SHE: [&str; 14] = [
    "she", "her", "hers", "herself", "sie", "ihr", "ihre", "ihrem", "ihren", "ihrer", "elle",
    "ella", "zij", "haar",
];
const HE: [&str; 14] = [
    "he", "him", "his", "himself", "er", "ihm", "ihn", "sein", "seine", "seinem", "seinen",
    "seiner", "hij", "hem",
];
const THEY: [&str; 4] = ["they", "them", "their", "themselves"];
const HER_TITLES: [&str; 14] = [
    "miss", "mrs", "ms", "lady", "queen", "princess", "mother", "sister", "aunt", "madam",
    "duchess", "countess", "frau", "königin",
];
const HIS_TITLES: [&str; 14] = [
    "mr", "lord", "sir", "king", "prince", "father", "brother", "uncle", "duke", "count", "baron",
    "master", "herr", "könig",
];
const ONES: [(&str, &str); 19] = [
    ("one", "ein"),
    ("two", "zwei"),
    ("three", "drei"),
    ("four", "vier"),
    ("five", "fünf"),
    ("six", "sechs"),
    ("seven", "sieben"),
    ("eight", "acht"),
    ("nine", "neun"),
    ("ten", "zehn"),
    ("eleven", "elf"),
    ("twelve", "zwölf"),
    ("thirteen", "dreizehn"),
    ("fourteen", "vierzehn"),
    ("fifteen", "fünfzehn"),
    ("sixteen", "sechzehn"),
    ("seventeen", "siebzehn"),
    ("eighteen", "achtzehn"),
    ("nineteen", "neunzehn"),
];
const TENS: [(&str, &str); 8] = [
    ("twenty", "zwanzig"),
    ("thirty", "dreißig"),
    ("forty", "vierzig"),
    ("fifty", "fünfzig"),
    ("sixty", "sechzig"),
    ("seventy", "siebzig"),
    ("eighty", "achtzig"),
    ("ninety", "neunzig"),
];
const GENRES: [&str; 14] = [
    "fantasy",
    "sci-fi",
    "detective story",
    "ghost story",
    "love story",
    "western",
    "satire",
    "steampunk",
    "space opera",
    "krimi",
    "liebesroman",
    "märchen",
    "noir",
    "tragedy",
];

fn is_light(word: &str) -> bool {
    word.chars().count() <= 3 && word.parse::<u32>().is_err() || LIGHT.contains(&word)
}

fn stem(word: &str) -> String {
    root(word).to_owned()
}

fn is_same_word(one: &str, two: &str) -> bool {
    let (one, two) = (stem(one), stem(two));
    let common = one
        .chars()
        .zip(two.chars())
        .take_while(|(one, two)| one == two)
        .count();
    let short = one.chars().count().min(two.chars().count());
    one == two || common >= SPARE && common + 2 >= short
}

fn is_denied(value: &[String], sentence: &[String]) -> bool {
    let is_not = |word: &String| NOT.contains(&word.as_str());
    if value.iter().any(is_not) {
        return false;
    }
    let Some(first) = value.iter().find(|word| !is_light(word)) else {
        return false;
    };
    let places = sentence.iter().enumerate();
    let mut places = places.filter(|(_, word)| is_same_word(word, first));
    places
        .next()
        .is_some_and(|(at, _)| sentence[at.saturating_sub(NEAR)..at].iter().any(is_not))
}

pub fn is_told(value: &str, sentence: &str, names: &[String]) -> bool {
    let (value, sentence) = (plain(value), plain(sentence));
    let heavy: Vec<&String> = value.iter().filter(|word| !is_light(word)).collect();
    let is_there = |word: &&&String| {
        sentence.iter().any(|own| is_same_word(own, word)) || names.contains(word)
    };
    let missing = heavy.len() - heavy.iter().filter(is_there).count();
    let has_words = !heavy.is_empty() || value.iter().any(|word| sentence.contains(word));
    let is_strange = |word: &&&String| {
        let is_number = word.parse::<u32>().is_ok() || number(word).is_some();
        is_number && !sentence.contains(word)
    };
    has_words
        && missing <= heavy.len() / EACH
        && !heavy.iter().any(|word| is_strange(&word))
        && !is_denied(&value, &sentence)
}

pub fn shared(value: &str, sentence: &str) -> (usize, usize) {
    let (value, sentence) = (plain(value), plain(sentence));
    let heavy: Vec<&String> = value.iter().filter(|word| !is_light(word)).collect();
    let is_there = |word: &&&String| sentence.iter().any(|own| is_same_word(own, word));
    (heavy.iter().filter(is_there).count(), heavy.len())
}

pub fn left(told: &str, sentence: &str, spare: usize) -> bool {
    let (known, all) = shared(sentence, told);
    all > 0 && (told.is_empty() || all - known >= spare && known * 2 < all)
}

pub fn is_denial(text: &str) -> bool {
    plain(text).iter().any(|word| NOT.contains(&word.as_str()))
}

pub fn is_filler(value: &str, name: &str) -> bool {
    let bare = value.trim().trim_end_matches('.').to_lowercase();
    let (words, name) = (plain(&bare), plain(name));
    let is_own = words
        .iter()
        .all(|word| name.contains(word) || is_light(word));
    bare.is_empty() || EMPTY.contains(&bare.as_str()) || is_own && number_in(&words).is_none()
}

fn number(word: &str) -> Option<u16> {
    if let Ok(number) = word.parse::<u16>() {
        return (number <= OLDEST).then_some(number);
    }
    let word = word.replace("dreissig", "dreißig");
    let at = |all: &[(&str, &str)], word: &str| {
        let place = all
            .iter()
            .position(|(one, two)| *one == word || *two == word);
        place.and_then(|place| u16::try_from(place).ok())
    };
    if let Some(one) = at(&ONES, &word) {
        return Some(one + 1);
    }
    if let Some(ten) = at(&TENS, &word) {
        return Some(ten * 10 + 20);
    }
    if word == "hundred" || word == "hundert" {
        return Some(100);
    }
    let (ones, tens) = word.split_once("und")?;
    Some(at(&ONES, ones)? + 1 + at(&TENS, tens)? * 10 + 20)
}

pub fn numbers(words: &[String]) -> Vec<u16> {
    let mut all: Vec<u16> = Vec::new();
    let mut before = 0;
    for word in words {
        let own = number(word);
        match (own, all.last_mut()) {
            (Some(100), Some(last)) if (1..10).contains(&before) => *last *= 100,
            (Some(own), Some(last))
                if own < 10 && before >= 20 && before % 10 == 0 && before < 100
                    || own < 100 && before == 100 =>
            {
                *last += own;
            }
            (Some(own), _) => all.push(own),
            (None, _) => {}
        }
        let is_joint = matches!(word.as_str(), "and" | "und") && before == 100;
        before = own.unwrap_or(if is_joint { before } else { 0 });
    }
    all
}

fn number_in(words: &[String]) -> Option<u16> {
    numbers(words).first().copied()
}

pub fn age(value: &str, sentence: &str) -> Option<u16> {
    let age = match numbers(&plain(value))[..] {
        [age] => age,
        _ => return None,
    };
    numbers(&plain(sentence)).contains(&age).then_some(age)
}

pub fn pronoun(sentences: &[String], name: &str) -> Option<(Pronoun, usize)> {
    let title = bare(name);
    let count = |known: &[&str]| {
        let has = |words: &Vec<String>| {
            let own = words.iter().position(|word| title.contains(word));
            let first = words.iter().position(|word| known.contains(&word.as_str()));
            first.is_some_and(|first| own.is_none_or(|own| own < first))
        };
        let words = sentences.iter().map(|sentence| plain(sentence));
        let places = words.enumerate().filter(|(_, words)| has(words));
        places.map(|(place, _)| place).collect::<Vec<_>>()
    };
    let (she, he, they) = (count(&SHE), count(&HE), count(&THEY));
    let is_clear = |own: &[usize], other: &[usize]| own.len() > other.len() * 2;
    let has = |titles: &[&str]| title.iter().any(|word| titles.contains(&word.as_str()));
    if is_clear(&she, &he) {
        Some((Pronoun::She, she[0]))
    } else if is_clear(&he, &she) {
        Some((Pronoun::He, he[0]))
    } else if has(&HER_TITLES) {
        Some((Pronoun::She, 0))
    } else if has(&HIS_TITLES) {
        Some((Pronoun::He, 0))
    } else if they.len() > 2 && she.is_empty() && he.is_empty() {
        Some((Pronoun::They, they[0]))
    } else {
        None
    }
}

pub fn genres(sentence: &str) -> Vec<String> {
    let words = plain(sentence);
    let guides = GUIDES.iter().map(|(name, _)| *name);
    let known = guides
        .chain(GENRES)
        .filter(|name| has_words(&words, &plain(name)));
    let known: Vec<&str> = known.collect();
    let is_part = |name: &&&str| {
        let is_longer = |other: &&str| other.len() > name.len() && other.contains(**name);
        !known.iter().any(is_longer)
    };
    let mut kept: Vec<&str> = known.iter().filter(is_part).copied().collect();
    let place = |name: &&str| {
        let first = plain(name).into_iter().next();
        first.and_then(|first| words.iter().position(|word| *word == first))
    };
    kept.sort_by_key(place);
    kept.into_iter().map(str::to_owned).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_has_to_stand_in_its_sentence() {
        let sentence = "She is thin and long-armed, and her fingers are always black with ink.";
        assert!(is_told("thin and long-armed", sentence, &[]));
        assert!(is_told("fingers always black with ink", sentence, &[]));
        assert!(!is_told("tall with red hair", sentence, &[]));
        assert!(!is_told("fingers black with blood", sentence, &[]));
        let sentence = "He does not trust her.";
        assert!(!is_told("trusts Ilse", sentence, &["ilse".into()]));
        assert!(is_told("does not trust Ilse", sentence, &["ilse".into()]));
        assert!(!is_told("does not trust Ilse", sentence, &[]));
        assert!(!is_told("12 of them", "Eleven of them wait.", &[]));
        assert!(is_told(
            "says little",
            "He says little and never shouts.",
            &[]
        ));
    }

    #[test]
    fn filler_is_known() {
        assert!(is_filler("Unknown.", "Ilse") && is_filler("a place", "Verrin"));
        assert!(is_filler("Ilse Marrow", "Ilse Marrow") && !is_filler("a mapmaker", "Ilse"));
        assert!(!is_filler("34", "Ilse"));
    }

    #[test]
    fn ages_are_read_from_words_and_numbers() {
        let of = |value: &str| age(value, value);
        assert_eq!(of("thirty-four"), Some(34));
        assert_eq!(of("34 years old"), Some(34));
        assert_eq!(of("vierunddreißig"), Some(34));
        assert_eq!(of("one hundred and twelve"), Some(112));
        assert_eq!(of("near sixty"), Some(60));
        assert_eq!(of("three hundred"), Some(300));
        assert_eq!(of("twenty or thirty"), None);
        assert_eq!(of("old"), None);
        assert_eq!(age("34", "She is thirty-four and tired."), Some(34));
        assert_eq!(age("35", "She is thirty-four and tired."), None);
    }

    #[test]
    fn a_pronoun_needs_a_clear_text() {
        let of = |texts: &[&str], name: &str| {
            let texts: Vec<String> = texts.iter().map(|text| (*text).to_owned()).collect();
            pronoun(&texts, name)
        };
        assert_eq!(
            of(&["Ilse draws.", "She limps."], "Ilse"),
            Some((Pronoun::She, 1))
        );
        assert_eq!(of(&["He limps.", "She waits."], "Corin"), None);
        assert_eq!(
            of(&["The teacher."], "Miss Ottoline"),
            Some((Pronoun::She, 0))
        );
        assert_eq!(of(&["A boat."], "Pim"), None);
        let guest = "He gets help: Mina Drew, eleven, who thinks that he is wrong.";
        assert_eq!(of(&[guest], "Mina Drew"), None);
        assert_eq!(
            of(&[guest, "She has two plaits."], "Mina Drew"),
            Some((Pronoun::She, 1))
        );
    }

    #[test]
    fn genres_are_known_words() {
        let sentence = "The book is a quiet fantasy with some mystery in it.";
        assert_eq!(genres(sentence), ["fantasy", "mystery"]);
        assert_eq!(genres("A dark fantasy."), ["dark fantasy"]);
        assert!(genres("It is wet.").is_empty());
    }
}
