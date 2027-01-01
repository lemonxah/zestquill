use super::check::numbers;
use quill_book::words::{capital, plain};

const CLOSED: [&str; 6] = [" and ", " but ", " und ", " aber ", " en ", " maar "];
const IS: [&str; 2] = ["is", "ist"];
const OLD: [[&str; 2]; 5] = [
    ["years", "old"],
    ["year", "old"],
    ["jahre", "alt"],
    ["jaar", "oud"],
    ["jaar", "oue"],
];
const PERSONS: [&str; 14] = [
    "man", "woman", "boy", "girl", "child", "mann", "frau", "junge", "mädchen", "kind", "vrou",
    "seun", "meisie", "person",
];
const AGO: [[&str; 2]; 6] = [
    ["years", "ago"],
    ["year", "ago"],
    ["winters", "ago"],
    ["summers", "ago"],
    ["centuries", "ago"],
    ["jaar", "gelede"],
];
const YEAR: [[&str; 3]; 4] = [
    ["in", "the", "year"],
    ["in", "die", "jaar"],
    ["", "im", "jahr"],
    ["", "im", "jahre"],
];

fn is_number(word: &str) -> bool {
    !numbers(&plain(word)).is_empty()
}

fn runs(words: &[String]) -> Vec<(usize, usize)> {
    let mut runs = Vec::new();
    let mut at = 0;
    while at < words.len() {
        if !is_number(&words[at]) {
            at += 1;
            continue;
        }
        let from = at;
        at += 1;
        while at < words.len() {
            let is_joint = ["and", "und", "en"].contains(&words[at].as_str());
            let step = usize::from(is_joint);
            if !words.get(at + step).is_some_and(|word| is_number(word)) {
                break;
            }
            at += step + 1;
        }
        runs.push((from, at));
    }
    runs
}

fn value(words: &[String]) -> Option<u16> {
    match numbers(words)[..] {
        [one] => Some(one),
        _ => None,
    }
}

pub fn age_in(sentence: &str) -> Option<u16> {
    let words = plain(sentence);
    let after = |at: usize| words.get(at..at + 2);
    let own = runs(&words).into_iter().find(|(from, until)| {
        let is_old = after(*until).is_some_and(|two| OLD.iter().any(|own| two == own));
        let before = from.checked_sub(2).map(|from| &words[from..from + 2]);
        let is_of = before.is_some_and(|two| two[1] == "of" && PERSONS.contains(&two[0].as_str()));
        let is_aged = from.checked_sub(1).is_some_and(|at| words[at] == "aged");
        is_old || is_of || is_aged
    });
    if let Some((from, until)) = own {
        return value(&words[from..until]);
    }
    let text = CLOSED.iter().fold(sentence.to_owned(), |text, joint| {
        let parts = text.split(joint);
        let parts = parts.enumerate().map(|(place, part)| {
            let is_told_on = part.split(' ').next().is_some_and(is_number);
            let link = if is_told_on { *joint } else { "," };
            let link = if place == 0 { "" } else { link };
            format!("{link}{part}")
        });
        parts.collect()
    });
    let parts = text.split([',', ';', '.', '(', ')', '\u{2014}', '\u{2013}']);
    let mut ages = parts.enumerate().filter_map(|(place, part)| {
        let own = plain(part);
        let (from, until) = runs(&own).pop()?;
        let is_said = from.checked_sub(1).is_some_and(|at| {
            let word = own[at].as_str();
            IS.contains(&word)
        });
        let is_said = is_said || place == 0 && from == 0;
        let age = value(&own[from..until]).filter(|_| is_said && until == own.len())?;
        numbers(&words).contains(&age).then_some(age)
    });
    ages.next()
}

pub fn is_time(label: &str) -> bool {
    let words = plain(label);
    let is_year = words.len() <= 2 && words.iter().any(|word| word.parse::<u16>().is_ok());
    is_year || time_in(label).is_some()
}

pub fn time_in(sentence: &str) -> Option<String> {
    let said: Vec<&str> = sentence.split_whitespace().collect();
    let bare = |word: &&str| {
        let word = word.trim_matches(|own: char| !own.is_alphanumeric());
        word.to_lowercase()
    };
    let words: Vec<String> = said.iter().map(bare).collect();
    let phrase = |from: usize, until: usize| {
        let text = said[from..until].join(" ");
        let text = text.trim_matches(|own: char| !own.is_alphanumeric());
        capital(text)
    };
    runs(&words).into_iter().find_map(|(from, until)| {
        let after = words.get(until..until + 2);
        if after.is_some_and(|two| AGO.iter().any(|own| two == own)) {
            let is_a = from.checked_sub(1).is_some_and(|at| words[at] == "a");
            return Some(phrase(from - usize::from(is_a), until + 2));
        }
        let before = from.checked_sub(1).map(|at| words[at].as_str());
        let is_before = words.get(until).is_some_and(|word| word == "jahren");
        if before == Some("vor") && is_before {
            return Some(phrase(from - 1, until + 1));
        }
        let year = YEAR.iter().find_map(|own| {
            let own: Vec<&str> = own
                .iter()
                .copied()
                .filter(|word| !word.is_empty())
                .collect();
            let start = from.checked_sub(own.len())?;
            (words[start..from] == own[..]).then_some((start, from + 1))
        });
        year.map(|(start, until)| phrase(start, until))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_age_is_known_by_the_words_around_it() {
        for (text, age) in [
            ("Ilse Marrow is thirty-four and draws maps.", Some(34)),
            ("He is seventy, blind in one eye.", Some(70)),
            (
                "He is a young man of twenty-seven with a soft voice.",
                Some(27),
            ),
            ("Pim is twelve years old.", Some(12)),
            ("Sie ist vierunddreißig und zeichnet Karten.", Some(34)),
            ("Sy is ses-en-dertig jaar oud.", None),
            ("Sixty-four, a widower, stubborn.", Some(64)),
            ("It is twelve miles long.", None),
            ("She has worked for nine years.", None),
            ("There is one goat.", None),
            ("He is one hundred and twelve.", Some(112)),
        ] {
            assert_eq!(age_in(text), age, "{text}");
        }
    }

    #[test]
    fn a_time_is_taken_in_the_words_of_the_text() {
        for (text, time) in [
            (
                "Eighty years ago the village went under.",
                "Eighty years ago",
            ),
            ("In the year 212 two brothers fought.", "In the year 212"),
            (
                "There was a station, a hundred and forty years ago.",
                "A hundred and forty years ago",
            ),
            ("Vor achtzig Jahren versank das Dorf.", "Vor achtzig Jahren"),
            ("Tachtig jaar gelede.", ""),
            ("80 jaar gelede het die dorp gesink.", "80 jaar gelede"),
            ("The war lasted six years.", ""),
        ] {
            assert_eq!(time_in(text).unwrap_or_default(), time, "{text}");
        }
        assert!(is_time("190 years ago") && is_time("Year 212") && is_time("1204"));
        assert!(!is_time("The war"));
    }
}
