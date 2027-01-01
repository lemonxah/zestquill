use super::article::{LINES, SHARED, lines};
use super::close::{place, telling};
use super::world::World;
use super::{Claim, MOST, Verdict};
use crate::ask::{Column, Form, column, field, rows};
use crate::known::brief;
use crate::proof::plainly::{roots, spans};
use quill_book::words::{count, short};
use serde_json::Value;

const SPARE: usize = 3;
const LONG: usize = 160;
const TOPIC: usize = 60;
const WORDS: usize = 6;
const SENTENCE: usize = 45;
const REAL: &str = "the real world";
const OWN: &str = "this story";
const SAME: &str = "the same";
const OTHER: &str = "something else";
const SILENT: &str = "nothing about it";
const FACTS: [Column; 4] = [
    column(
        "quote",
        "the words of the passage that state it, copied exactly, three to twenty words",
    ),
    column(
        "claim",
        "the same statement as one short sentence, with the words and numbers of the passage, also if it is wrong",
    ),
    Column {
        name: "holds in",
        known: &[REAL, OWN],
        about: "where it can be true or wrong",
    },
    column(
        "topic",
        "the title of the article in an encyclopedia that speaks about it, one to four words, never a name of the story",
    ),
];
const SYSTEM: &str = "You look for facts in a passage of a novel that can be looked up in an encyclopedia: nature, animals, plants, food, the body, illness, tools, ships, weapons, materials, history, dates, real places, law and customs. Many of them are wrong, and that is what somebody else looks for. You never correct them: you write down what the passage says, not what you know.";
const RULES: &str = "Leave out: what the people of the story do, feel, own or say to each other; everything that is made up for this story, its people, places, groups, rules, magic and events; comparisons and pictures of speech. If there is nothing to look up, the list stays empty.";
const JUDGE: &str = "You compare the words of a novel with lines of an encyclopedia. The novel can be wrong. You take its words as they stand and correct nothing. You only use what the lines say, never what you know yourself. First you find the line that says something about the same question as the novel: the same number, time, place, cause, material, kind or custom. Another number, time, place, cause, kind or material is something else. What a line says in addition does not matter.";
const NONE: &str = "none";
const NUMBERS: [&str; LINES + 1] = [NONE, "1", "2", "3", "4", "5", "6"];
const SHOWN: [(&str, &str, &str, &str, &str); 6] = [
    (
        "[1] Bees live in hives. [2] Bees have six legs and four wings.",
        "The bee beat its four wings.",
        "2",
        "four wings in both",
        SAME,
    ),
    (
        "[1] Iron melts at 1,538 degrees. [2] Iron rusts in wet air.",
        "\u{201c}Iron melts at six hundred degrees,\u{201d} said Tom.",
        "1",
        "the line says 1,538 degrees, the novel says six hundred",
        OTHER,
    ),
    (
        "[1] Cork is the bark of an oak. [2] Most cork comes from Portugal.",
        "Cork floats because it is full of air.",
        NONE,
        "no line says why it floats",
        SILENT,
    ),
    (
        "[1] That owls bring bad luck is an old tale without any truth. [2] Owls eat mice.",
        "Owls bring bad luck, that is known.",
        "1",
        "the line says that it is not true, the novel says that it is",
        OTHER,
    ),
    (
        "[1] Glass breaks easily. [2] Glass is made by melting sand, soda and lime in an oven.",
        "They melted sand, and it became glass.",
        "2",
        "melted sand in both",
        SAME,
    ),
    (
        "[1] Whales are hunted for their oil. [2] Some whales are thirty metres long.",
        "The whale sleeps with one eye open.",
        NONE,
        "no line speaks about sleep",
        SILENT,
    ),
];

pub type Asked = (String, String, Form);

pub fn name(world: &World, text: &str, most: usize) -> Asked {
    let words = format!(
        "{}\nThe passage:\n\"\"\"\n{text}\n\"\"\"\n\n{RULES}",
        world.text
    );
    let about = "the facts of the passage that can be looked up, the ones most likely to be wrong first, else empty";
    let form = Form::default().table("facts", (most + SPARE).min(MOST + SPARE), &FACTS, about);
    (SYSTEM.into(), words.trim_start().to_owned(), form)
}

fn topic(text: &str) -> Option<String> {
    let own = text.trim_matches(|letter: char| !letter.is_alphanumeric() && letter != ')');
    let is_fine = (1..=WORDS).contains(&count(own))
        && own.chars().count() <= TOPIC
        && !text.contains(['?', '!'])
        && !own.contains(['.', ';', '"', '\u{201c}', '\u{201d}']);
    is_fine.then(|| own.to_owned())
}

fn has_own_words(claim: &str, known: &str) -> bool {
    !telling(claim).is_subset(&telling(known))
}

fn around(text: &str, at: &std::ops::Range<usize>) -> String {
    let own = spans(text).into_iter();
    let own = own.filter(|own| own.start < at.end && own.end > at.start);
    let own: Vec<&str> = own.map(|own| text[own].trim()).collect();
    brief(&own.join(" "), SENTENCE)
}

pub fn named(world: &World, text: &str, value: &Value) -> Vec<Claim> {
    let own = rows(value, "facts").filter_map(|own| {
        if field(own, "holds in") == OWN {
            return None;
        }
        let topic = topic(&field(own, "topic")).filter(|topic| !world.is_own(topic))?;
        let claim = short(&field(own, "claim"), LONG);
        let quote = field(own, "quote");
        let at = place(text, &quote)?;
        if world.is_told(&format!("{quote}. {claim}")) {
            return None;
        }
        let sentence = around(text, &at);
        let is_from = roots(&claim)
            .intersection(&roots(&sentence))
            .next()
            .is_some();
        let claim = if has_own_words(&claim, &format!("{sentence} {topic}")) {
            sentence.clone()
        } else {
            claim
        };
        is_from.then(|| Claim {
            at,
            claim,
            topic,
            sentence,
            is_on: true,
            ..Claim::default()
        })
    });
    own.collect()
}

pub fn read(own: &Claim, text: &str) -> Vec<String> {
    lines(text, &format!("{} {}", own.quote, own.topic))
}

pub fn compare(own: &Claim) -> Asked {
    let mut words = String::from("Examples:\n");
    for (lines, novel, line, why, answer) in SHOWN {
        words.push_str(&format!(
            "Lines: {lines}\nNovel: {novel}\nline: {line}\nwhy: {why}\nanswer: {answer}\n\n"
        ));
    }
    let title = own.page.as_ref().map_or("", |page| page.title.as_str());
    words.push_str(&format!("The lines of the article \"{title}\":\n"));
    for (place, line) in own.lines.iter().enumerate() {
        words.push_str(&format!("[{}] {line}\n", place + 1));
    }
    words.push_str(&format!("\nNovel: {}", own.sentence));
    if count(&own.sentence) > count(&own.quote) + 2 {
        words.push_str(&format!("\nOnly these words of it count: {}", own.quote));
    }
    let form = Form::default()
        .one(
            "line",
            &NUMBERS[..=own.lines.len()],
            "the number of the line that says something about the same question, or none",
        )
        .text(
            "why",
            "in a few words: what this line says and what the novel says",
        )
        .one("answer", &[SAME, OTHER, SILENT], "the result");
    (JUDGE.into(), words, form)
}

fn meant(lines: &[String], why: &str) -> Option<usize> {
    let why = telling(why);
    let shared = |place: &usize| telling(&lines[*place]).intersection(&why).count();
    let best = (0..lines.len()).rev().max_by_key(shared)?;
    (shared(&best) >= SHARED).then_some(best)
}

pub fn compared(own: &mut Claim, value: &Value) {
    let why = field(value, "why");
    let place = field(value, "line").parse::<usize>().ok();
    let place = place.and_then(|place| place.checked_sub(1));
    let place = place.or_else(|| meant(&own.lines, &why));
    let says = place.and_then(|place| own.lines.get(place)).cloned();
    own.verdict = match (value["answer"].as_str(), &says) {
        (Some(SAME), Some(_)) => Verdict::Agrees,
        (Some(OTHER), Some(_)) => Verdict::Differs,
        _ => Verdict::Silent,
    };
    if own.verdict != Verdict::Silent {
        own.says = says.unwrap_or_default();
        own.why = short(&why, LONG);
    }
}
