use super::facts::{Basis, of_card};
use super::plainly::{Word, words};
use super::scene::{Scene, name_at};
use super::{Doubt, Sure};
use quill_book::book::{Card, Field};
use std::ops::Range;

const SMALL: [&str; 20] = [
    "zero",
    "one",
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
];
const TENS: [&str; 8] = [
    "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
];
const DECADES: [&str; 8] = [
    "twenties",
    "thirties",
    "forties",
    "fifties",
    "sixties",
    "seventies",
    "eighties",
    "nineties",
];
const LOOSE: [&str; 32] = [
    "when", "ago", "since", "had", "until", "before", "after", "turned", "turns", "been",
    "younger", "older", "would", "if", "almost", "nearly", "not", "never", "looks", "looked",
    "seemed", "seems", "like", "for", "will", "about", "around", "maybe", "perhaps", "once",
    "than", "later",
];
const MANY: usize = 9;

fn number(words: &[Word]) -> Option<(u16, usize)> {
    let first = words.first()?.text.as_str();
    if let Ok(own) = first.parse() {
        return Some((own, 1));
    }
    let small = |word: &str| SMALL.iter().position(|own| *own == word);
    if let Some(own) = small(first) {
        return Some((own as u16, 1));
    }
    let tens = TENS.iter().position(|own| *own == first)?;
    let tens = (tens as u16 + 2) * 10;
    let one = words.get(1).and_then(|word| small(&word.text));
    Some(match one.filter(|one| (1..10).contains(one)) {
        Some(one) => (tens + one as u16, 2),
        None => (tens, 1),
    })
}

fn told(words: &[Word], text: &str) -> Option<(u16, usize)> {
    for at in 0..words.len().min(MANY) {
        let Some((age, long)) = number(&words[at..]) else {
            continue;
        };
        let next = |place: usize| words.get(at + long + place).map(|word| word.text.as_str());
        let has_years = next(0).is_some_and(|word| ["years", "year"].contains(&word));
        let is_old = next(1).is_some_and(|word| ["old", "of"].contains(&word));
        if has_years {
            return is_old.then_some((age, at + long + 2));
        }
        let before = at.checked_sub(1).map(|at| words[at].text.as_str());
        let is_said = before.is_some_and(|word| ["is", "was", "aged"].contains(&word));
        let end = words[at + long - 1].at.end;
        let rest = text[end..].trim_start();
        let is_end = rest.is_empty() || rest.starts_with(['.', ',', ';', '!', '?', ')']);
        let is_beside = at == 0;
        return ((is_said || is_beside) && is_end).then_some((age, at + long));
    }
    None
}

pub fn differs(sentence: &str, known: &str) -> Option<bool> {
    let age = |text: &str| {
        let words = words(text);
        let mut all = (0..words.len()).filter_map(|at| {
            let (age, long) = number(&words[at..])?;
            let next = |place: usize| words.get(at + long + place).map(|word| word.text.as_str());
            (next(0) == Some("years") && next(1) == Some("old")).then_some(age)
        });
        all.next()
    };
    Some(age(sentence)? != age(known)?)
}

fn decade(words: &[Word]) -> Option<(Range<u16>, usize)> {
    let place = words
        .iter()
        .position(|word| DECADES.contains(&word.text.as_str()))?;
    let own = DECADES.iter().position(|own| *own == words[place].text)? as u16;
    let mut before = words[..place].iter().rev().take(3);
    let is_age = before.any(|word| ["his", "her", "their"].contains(&word.text.as_str()));
    let from = (own + 2) * 10;
    is_age.then_some((from..from + 10, place + 1))
}

fn doubt(card: &Card, at: Range<usize>, is_near: bool, is_said: bool) -> Option<Doubt> {
    let fact = of_card(card, Field::Age)?;
    let sure = match (is_said, is_near) {
        (true, _) => Sure::Perhaps,
        (false, true) => Sure::Likely,
        (false, false) => Sure::Certain,
    };
    Some(Doubt {
        at,
        quote: String::new(),
        compared: fact.text.clone(),
        known: fact.text,
        why: "The age is another one.".into(),
        page: Basis::Card(card.name.clone(), Some(Field::Age)),
        sure,
    })
}

pub fn doubts(scene: &Scene) -> Vec<Doubt> {
    let mut all = Vec::new();
    for own in &scene.sentences {
        let words = &own.words;
        if words.iter().any(|word| LOOSE.contains(&word.text.as_str())) {
            continue;
        }
        let named = scene.named(words);
        for card in &named {
            let (Some(age), Some(name)) = (card.age, name_at(card, words)) else {
                continue;
            };
            let rest = &words[name.end..];
            let end = own.at.end;
            let is_said = scene.is_said(words[name.start].at.start);
            let mut put = |until: usize, is_near: bool| {
                let last = &words[(name.end + until - 1).min(words.len() - 1)];
                let at = words[name.start].at.start..last.at.end;
                all.extend(doubt(card, at, is_near, is_said));
            };
            if let Some((own, until)) = told(rest, &scene.text[..end]) {
                if own != age {
                    put(until, own.abs_diff(age) == 1);
                }
            } else if let Some((range, until)) = decade(rest).filter(|_| named.len() == 1)
                && !range.contains(&age)
            {
                put(until, true);
            }
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use quill_book::samples::book;

    #[test]
    fn another_age_is_seen_and_everything_else_is_left_alone() {
        let mut book = book();
        book.stage.card_mut("Mara").unwrap().age = Some(41);
        let found = |text: &str| {
            let scene = Scene::new(&book, text);
            let all = doubts(&scene).into_iter();
            all.map(|own| (text[own.at].to_owned(), own.sure))
                .collect::<Vec<_>>()
        };
        for (text, quote) in [
            (
                "Mara was fifty-two years old and tired.",
                "Mara was fifty-two years old",
            ),
            ("In the door stood Mara, 52, with a lamp.", "Mara, 52"),
            ("Mara is 30.", "Mara is 30"),
        ] {
            assert_eq!(found(text), [(quote.to_owned(), Sure::Certain)], "{text}");
        }
        let near = found("Mara, a woman in her late twenties, laughed.");
        assert_eq!(near[0].1, Sure::Likely);
        assert_eq!(
            found("\u{201c}Mara is 60 years old.\u{201d}")[0].1,
            Sure::Perhaps
        );
        for text in [
            "Mara was forty-one years old.",
            "Mara was 12 when the mill burned.",
            "Mara had seven coins.",
            "Mara is in her forties.",
            "Mara waited two years for a letter.",
            "Mara was one of them.",
            "Mara is 41, Jem is 30.",
            "Mara and Tobin counted 60 sacks.",
            "It was the twenties, and Mara danced.",
        ] {
            assert_eq!(found(text), [], "{text}");
        }
    }
}
