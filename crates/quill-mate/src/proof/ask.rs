use super::facts::{Fact, says, sentence};
use super::near::Near;
use super::plainly::{find, roots, spans};
use super::{Doubt, Sure, ages};
use crate::ask::{Column, Form, column, field, rows};
use crate::known::ended;
use quill_book::notes::roots as weighty;
use quill_book::words::{capital, count, short};
use serde_json::Value;
use std::ops::Range;

pub const MOST: usize = 16;
const ABOUT: usize = 120;
const ROUND: usize = 60;
const SHORT: usize = 5;
const FITS: &str = "fits";
const WRONG: &str = "contradiction";
const OTHER: &str = "different";
const NOT: [&str; 12] = [
    "not", "no", "never", "nobody", "nothing", "none", "without", "cannot", "can't", "isn't",
    "doesn't", "didn't",
];
const FOUND: [Column; 3] = [
    column(
        "quote",
        "the words of the passage, copied exactly, three to fifteen words",
    ),
    column(
        "says",
        "the known line about the same thing, copied exactly",
    ),
    Column {
        name: "result",
        known: &["same", OTHER],
        about: "same if both can be true together, different if not",
    },
];
const NOW: &str = "Known lines, what counts now, the newest first:\n";
const OLDER: &str =
    "\nKnown lines from before, no longer true where they differ from a line above:\n";
const KNOWN: &str = "The known lines:\n";
const SYSTEM: &str = "You are the proofreader of a novel. You get the known lines of the book and the next passage. You go through the passage from the first sentence to the last. Wherever it speaks about the same thing as a known line, you write down both and say if they are the same or different.";
const JUDGE: &str = "You compare two lines of one novel. The known line was written earlier. You say if the new line fits to it or contradicts it. Most lines fit: they say the same in other words, or they speak about different things. A contradiction is only there if both lines speak about the same thing and say it differently, or if somebody does what the known line makes impossible.";
const SHOWN: [(&str, &str, &str, &str); 6] = [
    (
        "The inn has a green door and five rooms.",
        "The door of the inn stood open, and all five rooms were empty.",
        "five rooms in both, only the new line says that the door is open",
        FITS,
    ),
    (
        "The inn has a green door and five rooms.",
        "She pushed the red door of the inn open.",
        "the door is green, the door is red",
        WRONG,
    ),
    (
        "Anna to Tom: learned to ride from him.",
        "\u{201c}You never let me fall,\u{201d} Anna said to Tom.",
        "nothing that is different",
        FITS,
    ),
    (
        "Nobody may enter the tower after dark.",
        "At midnight Anna sat in the tower and read.",
        "nobody may be there at night, Anna is there at night",
        WRONG,
    ),
    (
        "Tom breaks his leg on the stairs.",
        "Tom, thirty years old, leaned on his crutch.",
        "a crutch goes with a broken leg",
        FITS,
    ),
    (
        "Tom is the cook of the ship.",
        "Tom looked at the clouds.",
        "two different things",
        FITS,
    ),
];

pub type Asked = (String, String, Form);

fn lines(facts: &[Fact], new: usize) -> String {
    let mut text = String::new();
    for (place, fact) in facts.iter().enumerate() {
        if place == 0 && new > 0 {
            text.push_str(NOW);
        } else if place == new {
            text.push_str(if new > 0 { OLDER } else { KNOWN });
        }
        text.push_str(&format!("[{}] {}\n", place + 1, fact.text));
    }
    text
}

pub fn look(facts: &[Fact], new: usize, text: &str) -> Asked {
    let lines = lines(facts, new);
    let words = format!("{lines}\nThe passage:\n\"\"\"\n{text}\n\"\"\"");
    let about = "every place of the passage that speaks about the same thing as a known line: an age, a look, a colour, a side, a place, a distance, a day, a number, a family tie, a rule, an ability, something that is gone or broken";
    let form = Form::default().table("found", MOST, &FOUND, about);
    (SYSTEM.into(), words, form)
}

fn source(facts: &[Fact], words: &str) -> Option<usize> {
    let own = weighty(words);
    let like = (0..facts.len()).rev();
    let like = like.filter(|place| says(&facts[*place].text, words));
    like.max_by_key(|place| weighty(&facts[*place].text).intersection(&own).count())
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

fn doubt(fact: &Fact, at: Range<usize>, words: &str) -> Doubt {
    Doubt {
        at,
        quote: String::new(),
        known: fact.text.clone(),
        compared: sentence(&fact.text, words),
        why: String::new(),
        page: fact.page.clone(),
        sure: Sure::Likely,
    }
}

pub fn found(facts: &[Fact], near: &Near, text: &str, value: &Value) -> (Vec<Doubt>, Vec<Doubt>) {
    let (mut sure, mut all) = (Vec::new(), Vec::<Doubt>::new());
    let mut agreed: Vec<(Range<usize>, usize)> = Vec::new();
    for own in rows(value, "found") {
        let (quote, words) = (field(own, "quote"), field(own, "says"));
        let (Some(at), Some(fact)) = (find(text, &quote), source(facts, &words)) else {
            continue;
        };
        if own["result"] != OTHER || is_same(&quote, &words) {
            agreed.push((at, fact));
            continue;
        }
        let own = doubt(&facts[fact], at.clone(), &words);
        match ages::differs(&around(text, &at), &own.known) {
            Some(true) => {
                let why = "The age is another one.".into();
                sure.push(Doubt { why, ..own });
                continue;
            }
            Some(false) => continue,
            None => all.push(own),
        }
        for other in near.others(text, &at, fact) {
            all.push(doubt(&facts[other], at.clone(), &quote));
        }
    }
    let is_known = |at: &Range<usize>, fact: usize| {
        let is_near = |own: &Range<usize>| own.start < at.end && at.start < own.end;
        let is_agreed = |(own, known): &(Range<usize>, usize)| *known == fact && is_near(own);
        let is_asked = |own: &Doubt| own.known == facts[fact].text && is_near(&own.at);
        agreed.iter().any(is_agreed) || all.iter().any(is_asked)
    };
    let more = near.pairs(text, is_known).into_iter();
    let more = more.map(|own| {
        let words = text[own.at.clone()].to_owned();
        doubt(&facts[own.fact], own.at, &words)
    });
    let more: Vec<Doubt> = more.collect();
    all.extend(more);
    (sure, all)
}

fn around(text: &str, at: &Range<usize>) -> String {
    let all = spans(text);
    let is_own = |own: &Range<usize>| own.start < at.end && own.end > at.start;
    let Some(first) = all.iter().position(is_own) else {
        return text[at.clone()].to_owned();
    };
    let last = all.iter().rposition(is_own).unwrap_or(first);
    let cut = |from: usize, until: usize| text[all[from].start..all[until].end].trim();
    let own = cut(first, last);
    let is_short = count(&text[at.clone()]) < SHORT && last + 1 < all.len();
    let more = is_short.then(|| cut(first, last + 1));
    let more = more.filter(|own| count(own) <= ROUND && !own.contains('\n'));
    let whole = more.unwrap_or(own);
    if count(whole) > ROUND {
        text[at.clone()].to_owned()
    } else {
        whole.replace('\n', " ")
    }
}

pub fn weigh(text: &str, doubt: &Doubt) -> Asked {
    let mut words = String::from("Examples:\n");
    for (known, new, about, answer) in SHOWN {
        words.push_str(&format!(
            "Known line: {known}\nNew line: {new}\nabout: {about}\nanswer: {answer}\n\n"
        ));
    }
    words.push_str(&format!(
        "The pair to compare:\nKnown line: {}\nNew line: {}",
        doubt.known,
        around(text, &doubt.at)
    ));
    let form = Form::default()
        .text(
            "about",
            "in a few words: what the two lines say about the same thing",
        )
        .one("answer", &[FITS, WRONG], "the result");
    (JUDGE.into(), words, form)
}

pub fn weighed(doubt: Doubt, value: Option<&Value>) -> Option<Doubt> {
    let about = value.map_or(String::new(), |value| field(value, "about"));
    let why = capital(&ended(&short(&about, ABOUT)));
    match value.and_then(|value| value["answer"].as_str()) {
        Some(FITS) => None,
        Some(WRONG) => Some(Doubt { why, ..doubt }),
        _ => Some(Doubt {
            sure: Sure::Perhaps,
            ..doubt
        }),
    }
}
