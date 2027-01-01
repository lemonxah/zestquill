use super::moves::{SAYS, is_speech, is_verb};
use super::said::{is_called, is_like};
use quill_book::book::{Book, Card, Owner};
use quill_book::words::{count, plain, told};

const LONG: usize = 40;
const TAG: usize = 4;
const NEAR: usize = 2;
const STARTS: [(&str, &str, &str); 4] = [
    ("She", "she", ""),
    ("He", "he", ""),
    ("Her", "she", "'s"),
    ("His", "he", "'s"),
];

#[derive(Clone, Copy)]
enum Who<'a> {
    Named(&'a Card),
    Another,
    Open,
}

struct Unit<'a> {
    who: Who<'a>,
    has_speech: bool,
    is_told: bool,
    is_tag: bool,
}

fn first_card<'a>(book: &'a Book, words: &[String]) -> Option<&'a Card> {
    let first = words.first()?;
    let first = first.strip_suffix("'s").unwrap_or(first).to_owned();
    let first = std::slice::from_ref(&first);
    book.stage.cast.iter().find(|card| card.is_named(first))
}

fn who<'a>(book: &'a Book, words: &[String], has_speech: bool, last: Option<&'a Card>) -> Who<'a> {
    let other = |word: &String| {
        let is_other = |card: &Card| {
            let is_one = matches!(word.as_str(), "she" | "he");
            is_one && !is_like(card, word) && ["she", "he"].iter().any(|one| is_like(card, one))
        };
        last.is_some_and(is_other)
    };
    let says = words.iter().take(TAG);
    let mut says = says.filter(|word| SAYS.contains(&word.as_str()));
    if has_speech && says.next().is_some() {
        let near = &words[..words.len().min(TAG)];
        let named = (0..near.len()).find_map(|at| first_card(book, &near[at..]));
        return match named {
            Some(card) => Who::Named(card),
            None if near.iter().any(other) => Who::Another,
            None => Who::Open,
        };
    }
    match first_card(book, words) {
        Some(card) => Who::Named(card),
        None if words.first().is_some_and(other) => {
            let acts = words.get(1).is_some_and(|next| is_verb(next));
            if acts { Who::Another } else { Who::Open }
        }
        None => Who::Open,
    }
}

pub fn is_tag(before: &str, text: &str) -> bool {
    let words = plain(text);
    let mut near = words.iter().take(NEAR);
    let is_low = text.starts_with(char::is_lowercase);
    is_speech(before) && (is_low || near.any(|word| SAYS.contains(&word.as_str())))
}

fn units<'a>(book: &'a Book, line: &[String]) -> Vec<Unit<'a>> {
    let mut last = None;
    let mut units: Vec<Unit> = Vec::new();
    for (at, whole) in line.iter().enumerate() {
        let telling = told(whole);
        let words = plain(&telling);
        let has_speech = telling != *whole;
        let is_tag = at > 0 && !has_speech && is_tag(&line[at - 1], whole);
        let who = who(book, &words, has_speech || is_tag, last);
        match who {
            Who::Named(card) => last = Some(card),
            Who::Another => last = None,
            Who::Open => {}
        }
        units.push(Unit {
            who,
            has_speech,
            is_told: !words.is_empty(),
            is_tag,
        });
        if is_tag && matches!(units[at - 1].who, Who::Open) {
            units[at - 1].who = who;
            units[at].who = Who::Open;
        }
    }
    units
}

fn starts(book: &Book, line: &[String]) -> Vec<usize> {
    let units = units(book, line);
    let mut starts = vec![0];
    let mut last: Option<&Card> = None;
    for (at, unit) in units.iter().enumerate() {
        let from = *starts.last().unwrap_or(&0);
        let is_near = units[from..=at].iter().any(|unit| unit.has_speech)
            || units.get(at + 1).is_some_and(|next| next.has_speech);
        let is_self_called = unit.has_speech
            && matches!(unit.who, Who::Open)
            && last.is_some_and(|card| is_called(card, &line[at]));
        let is_new = match unit.who {
            Who::Named(card) => last.is_some_and(|last| last.name != card.name),
            Who::Another => last.is_some(),
            Who::Open => is_self_called,
        };
        if at > from && is_new && is_near && !unit.is_tag {
            let before = at - 1;
            let is_led = is_self_called
                && before > from
                && units[before].is_told
                && !units[before].has_speech
                && matches!(units[before].who, Who::Open);
            starts.push(if is_led { before } else { at });
            last = None;
        }
        if let Who::Named(card) = unit.who
            && (is_near || last.is_none())
        {
            last = Some(card);
        }
    }
    starts
}

pub fn name_again(book: &Book, old: &str, line: &mut [String]) {
    let Some(first) = line.first_mut() else {
        return;
    };
    let words = plain(&told(old));
    let Some(card) = first_card(book, &words) else {
        return;
    };
    let name = old.split(|letter: char| !letter.is_alphanumeric()).next();
    let name = name.filter(|name| old.starts_with(*name) && !name.is_empty());
    if let Some(name) = name {
        *first = named(card, name, first);
    }
}

fn named(card: &Card, name: &str, text: &str) -> String {
    for (word, own, end) in STARTS {
        let rest = text.strip_prefix(word).filter(|_| is_like(card, own));
        if let Some(rest) = rest.filter(|rest| rest.starts_with(' ')) {
            return format!("{name}{end}{rest}");
        }
    }
    text.to_owned()
}

pub fn named_start(book: &Book, text: &str, speakers: &[String]) -> String {
    let stage = &book.stage;
    let is_start = |card: &&Card| named(card, "", text) != text;
    if !stage.of(Owner::Writer).any(|card| is_start(&card)) {
        return text.to_owned();
    }
    let speaks = speakers.iter().filter_map(|name| stage.card(name));
    let mut here = stage.here().filter(|card| card.owner != Owner::Writer);
    let mut speaks = speaks.filter(|card| card.owner != Owner::Writer);
    let card = speaks.find(is_start).or_else(|| {
        let first = here.by_ref().find(is_start);
        first.filter(|_| !here.any(|card| is_start(&card)))
    });
    card.map_or_else(|| text.to_owned(), |card| named(card, &card.name, text))
}

pub fn part(book: &Book, lines: &mut Vec<Vec<String>>) {
    let mut parted: Vec<Vec<String>> = Vec::with_capacity(lines.len());
    for line in lines.drain(..) {
        let long: usize = line.iter().map(|one| count(one)).sum();
        let starts = if long >= LONG {
            starts(book, &line)
        } else {
            vec![0]
        };
        let mut rest = line;
        let mut parts: Vec<Vec<String>> = Vec::new();
        for start in starts.into_iter().rev() {
            parts.push(rest.split_off(start));
        }
        for (place, part) in parts.into_iter().rev().enumerate() {
            if place > 0 {
                parted.push(Vec::new());
            }
            parted.push(part);
        }
    }
    *lines = parted;
}

#[cfg(test)]
mod tests {
    use super::*;
    use quill_book::samples::book;
    use quill_book::words::{joined, lines};

    fn parted(text: &str) -> Vec<String> {
        let mut lines = lines(text);
        part(&book(), &mut lines);
        let text = joined(&lines);
        text.split("\n\n").map(str::to_owned).collect()
    }

    fn cut(text: &str) -> Vec<String> {
        text.split(" | ").map(str::to_owned).collect()
    }

    #[test]
    fn whoever_speaks_or_acts_gets_an_own_paragraph() {
        for text in [
            "Mara turns to Jem, her eyes wide. \"Two days? We have less time than we thought.\" She glances at Tobin. \"We leave tonight, Jem. Can you still guide us?\" | Jem nods and picks up the lantern. | Mara turns to Tobin. \"We need to wake the others.\" | Tobin nods and hurries up the ladder to the loft.",
            "\"Hide the lantern,\" Mara whispers. \"We can't risk it being seen from the road or the bridge.\" | Tobin puts out the flame and pushes it behind the bush. \"Done,\" he says. \"Nobody sees it there.\" | \"Good,\" says Mara. \"Now we wait until they are past the mill and the dogs are quiet.\"",
            "Mara pulls the sack shut and ties it with the cord from the door. \"Jem, we need your help. You know the roads better than we do, and nobody asks a post rider where she goes at night.\" | She nods and turns the map round. \"Then take the low path, Mara.\"",
        ] {
            let wanted = cut(text);
            assert_eq!(parted(&wanted.join(" ")), wanted);
        }
    }

    #[test]
    fn a_name_is_not_lost_with_its_sentence() {
        let book = book();
        for (old, left, wanted) in [
            ("Mara nods.", "She sits down.", "Mara sits down."),
            ("Mara's eyes narrow.", "She sits down.", "Mara sits down."),
            ("Tobin nods.", "She sits down.", "She sits down."),
            ("Tobin nods.", "His jaw works.", "Tobin's jaw works."),
            ("It rains.", "She sits down.", "She sits down."),
            ("Mara nods.", "\"No.\"", "\"No.\""),
        ] {
            let mut line = [left.to_owned()];
            name_again(&book, old, &mut line);
            assert_eq!(line[0], wanted, "{old}");
        }
    }

    #[test]
    fn an_answer_does_not_begin_with_a_she_that_could_be_two() {
        let book = book();
        let named = |text: &str, who: &str| named_start(&book, text, &[who.to_owned()]);
        for (text, who, wanted) in [
            ("She steps back.", "Mara", "Mara steps back."),
            ("She steps back.", "Tobin", "Mara steps back."),
            ("Her hands shake.", "Mara", "Mara's hands shake."),
            ("He steps back.", "Tobin", "He steps back."),
            ("\"No.\" She steps back.", "Mara", "\"No.\" She steps back."),
            ("Here she stands.", "Mara", "Here she stands."),
        ] {
            assert_eq!(named(text, who), wanted);
        }
    }

    #[test]
    fn what_belongs_together_stays_together() {
        for text in [
            "Mara breaks the seal and holds the letter to the light of the lantern. \"Blue, you say?\" she murmurs, and turns it round once more. \"That is the seal of the garrison. What do you want with the garrison at this hour, and who sent you?\"",
            "\"The garrison, you say?\" Tobin answers, slowly, and looks at the road behind her. \"I have a nephew there, a young man who gets into trouble. But enough about him, what brings you out so late, and with a lantern?\"",
            "Mara lifts the lid of the flour bin and looks at what is left of the winter. Tobin steps back to make room for her. Jem holds the lantern over both of them, and for a moment there is only the wheel and the water under the floor of the mill.",
            "Mara puts the bread on the table. \"Eat.\" She cuts it in three parts and pushes the largest over to the guest. \"There is more in the chest, but not much more, and the mill stands still until the water goes down. So eat slowly and tell me about the road.\"",
            "Mara nods. \"Yes.\" Tobin nods.",
        ] {
            assert_eq!(parted(text), [text]);
        }
        let two = "Mara nods.\n\nTobin waits.";
        assert_eq!(parted(two), ["Mara nods.", "Tobin waits."]);
    }
}
