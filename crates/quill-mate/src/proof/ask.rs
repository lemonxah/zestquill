use super::facts::{Fact, says};
use super::plainly::{find, roots, spans};
use super::{Doubt, Sure};
use crate::ask::{Column, Form, column, field, rows};
use quill_book::words::{count, short};
use serde_json::Value;

pub const MOST: usize = 8;
const WHY: usize = 160;
const ROUND: usize = 60;
const BOTH: &str = "both can be true";
const ONE: &str = "only one can be true";
const UNCLEAR: &str = "unclear";
const NOT: [&str; 12] = [
    "not", "no", "never", "nobody", "nothing", "none", "without", "cannot", "can't", "isn't",
    "doesn't", "didn't",
];
const AGREES: [&str; 11] = [
    "no contradiction",
    "not a contradiction",
    "not contradict",
    "n't contradict",
    "is consistent",
    "are consistent",
    "consistent with",
    "matches the",
    "agrees with",
    "in line with",
    "possible that both",
];
const FOUND: [Column; 5] = [
    column(
        "quote",
        "the words of the passage that can not be true, copied exactly, three to fifteen words",
    ),
    column("line", "the number of the known line, for example 4"),
    column("says", "the words of that line, copied exactly"),
    column("why", "one short sentence: what is different"),
    Column {
        name: "sure",
        known: &["certain", "likely", "perhaps"],
        about: "how sure it is that both can not be true",
    },
];
const SYSTEM: &str = "You check the facts of a novel. You get the known lines of the book and the next passage. You look for places where the passage says something else than a known line: another age, another colour, another name for the same thing, another family tie, another place, a rule of the world that is broken, a thing that is lost or destroyed and is used again, clothes or a wound that change without a reason. You do not judge the style and you do not guess.";
const RULES: &str = "What is no contradiction: something new that no known line speaks about; a change that the passage itself tells, such as going away, changing clothes, getting hurt; what somebody says, lies about, believes, dreams or remembers; the same thing in other words.";
const JUDGE: &str = "You compare lines of a novel. For each pair you decide if the known line and the new words can both be true in the same story at the same time. The known line was written earlier. Other words for the same thing are both true. Something that the known line does not speak about is true as well.";

pub type Asked = (String, String, Form);

pub fn look(facts: &[Fact], text: &str) -> Asked {
    let lines = facts.iter().enumerate();
    let lines: String = lines
        .map(|(place, fact)| format!("[{}] {}\n", place + 1, fact.text))
        .collect();
    let words =
        format!("The known lines:\n{lines}\nThe passage:\n\"\"\"\n{text}\n\"\"\"\n\n{RULES}");
    let about = "every place where the passage contradicts a known line, else empty";
    let form = Form::default().table("found", MOST, &FOUND, about);
    (SYSTEM.into(), words, form)
}

fn sure(value: &Value) -> Sure {
    match value["sure"].as_str() {
        Some("certain") => Sure::Certain,
        Some("likely") => Sure::Likely,
        _ => Sure::Perhaps,
    }
}

fn source<'a>(facts: &'a [Fact], line: &str, words: &str) -> Option<&'a Fact> {
    let digits: String = line
        .chars()
        .skip_while(|letter| !letter.is_ascii_digit())
        .take_while(char::is_ascii_digit)
        .collect();
    let place = digits
        .parse::<usize>()
        .ok()
        .and_then(|at| at.checked_sub(1));
    let own = place.and_then(|place| facts.get(place));
    if let Some(own) = own.filter(|own| says(&own.text, words)) {
        return Some(own);
    }
    let mut like = facts.iter().filter(|own| says(&own.text, words));
    like.next()
        .filter(|_| like.next().is_none() && count(words) >= 3)
}

fn is_same(quote: &str, words: &str) -> bool {
    let has_not = |text: &str| {
        let words = quill_book::words::plain(text);
        words.iter().any(|word| NOT.contains(&word.as_str()))
    };
    let (own, known) = (roots(quote), roots(words));
    let is_inside = known.is_subset(&own) || own.is_subset(&known);
    is_inside && has_not(quote) == has_not(words)
}

pub fn found(facts: &[Fact], text: &str, value: &Value) -> Vec<Doubt> {
    let mut all: Vec<Doubt> = Vec::new();
    for own in rows(value, "found") {
        let (quote, words) = (field(own, "quote"), field(own, "says"));
        let why = field(own, "why");
        let lower = why.to_lowercase();
        if AGREES.iter().any(|agrees| lower.contains(agrees)) || is_same(&quote, &words) {
            continue;
        }
        let (Some(at), Some(fact)) = (
            find(text, &quote),
            source(facts, &field(own, "line"), &words),
        ) else {
            continue;
        };
        let is_known =
            |known: &Doubt| known.at == at || known.known == fact.text && known.is_near(&at);
        if all.iter().any(is_known) {
            continue;
        }
        all.push(Doubt {
            at,
            quote: String::new(),
            known: fact.text.clone(),
            why: short(&why, WHY),
            page: fact.page.clone(),
            sure: sure(own),
        });
    }
    all
}

fn around(text: &str, doubt: &Doubt) -> String {
    let own = spans(text).into_iter();
    let own = own.filter(|own| own.start < doubt.at.end && own.end > doubt.at.start);
    let own: Vec<&str> = own.map(|own| &text[own]).collect();
    let whole = own.join(" ");
    if count(&whole) > ROUND {
        text[doubt.at.clone()].to_owned()
    } else {
        whole
    }
}

pub fn weigh(text: &str, doubts: &[Doubt]) -> Asked {
    let mut words = String::new();
    let mut form = Form::default();
    for (place, doubt) in doubts.iter().enumerate() {
        let number = place + 1;
        words.push_str(&format!(
            "Pair {number}\nKnown: {}\nNew: {}\n\n",
            doubt.known,
            around(text, doubt)
        ));
        form = form
            .text(
                &format!("why {number}"),
                "in a few words: what the two say about the same thing",
            )
            .one(
                &number.to_string(),
                &[BOTH, ONE, UNCLEAR],
                "the answer for this pair",
            );
    }
    (JUDGE.into(), words.trim_end().to_owned(), form)
}

pub fn weighed(doubts: Vec<Doubt>, value: &Value) -> Vec<Doubt> {
    let own = doubts.into_iter().enumerate().filter_map(|(place, doubt)| {
        match value[(place + 1).to_string()].as_str() {
            Some(BOTH) => None,
            Some(ONE) => Some(doubt),
            _ => Some(Doubt {
                sure: Sure::Perhaps,
                ..doubt
            }),
        }
    });
    own.collect()
}
