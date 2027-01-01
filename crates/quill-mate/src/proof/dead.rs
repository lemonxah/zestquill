use super::dies::{dies, has};
use super::facts::{Basis, Fact, of_card, of_note, of_step};
use super::plainly::{Word, words};
use super::scene::{Scene, name_at};
use super::{Doubt, Sure};
use crate::known::{ended, stands};
use quill_book::book::{Book, Card, Field};
use quill_book::notes::Kind;
use quill_book::words::root;

const BACK: [&str; 6] = [
    "alive",
    "revived",
    "resurrected",
    "undead",
    "ghost",
    "reborn",
];
const APART: [&str; 32] = [
    "had",
    "would",
    "could",
    "might",
    "if",
    "once",
    "used",
    "remember",
    "remembers",
    "remembered",
    "memory",
    "memories",
    "dream",
    "dreams",
    "dreamed",
    "dreamt",
    "ghost",
    "grave",
    "body",
    "corpse",
    "portrait",
    "picture",
    "photograph",
    "late",
    "dead",
    "died",
    "death",
    "buried",
    "funeral",
    "imagined",
    "ago",
    "earlier",
];
const SAID: [&str; 8] = [
    "said",
    "says",
    "asked",
    "asks",
    "whispered",
    "answered",
    "replied",
    "shouted",
];
const FILL: [&str; 6] = ["just", "only", "still", "then", "slowly", "also"];
const ACTS: [&str; 82] = [
    "say", "says", "said", "ask", "laugh", "walk", "nod", "smile", "comes", "came", "goes", "went",
    "runs", "ran", "sits", "sat", "stands", "stood", "open", "takes", "took", "look", "grin",
    "whisper", "shout", "answer", "reply", "turn", "shrug", "sigh", "eats", "ate", "drinks",
    "drank", "sings", "sang", "holds", "held", "puts", "put", "pour", "wave", "pull", "push",
    "reach", "step", "lean", "grabs", "grabbed", "climb", "knock", "call", "tells", "told",
    "gives", "gave", "hands", "handed", "lift", "wink", "frown", "stare", "watch", "wait", "jump",
    "leaves", "entered", "enters", "mutter", "growl", "cries", "cried", "points", "pointed",
    "picks", "picked", "brings", "brought", "throws", "threw", "speaks", "spoke",
];

fn lines(book: &Book, card: &Card) -> Vec<Fact> {
    let mut lines: Vec<Fact> = [Field::Who, Field::History]
        .into_iter()
        .filter_map(|field| of_card(card, field))
        .collect();
    let told = book
        .pieces
        .iter()
        .filter(|piece| !piece.happened.is_empty());
    lines.extend(told.map(|piece| Fact {
        text: ended(&piece.happened),
        page: Basis::Chapter(piece.chapter),
    }));
    let events = book.notes.iter();
    let events =
        events.filter(|note| Kind::EVENTS.contains(&note.kind) || note.kind == Kind::History);
    lines.extend(events.map(of_note));
    lines.extend(card.steps.iter().map(|step| of_step(card, step)));
    let now = stands(book).iter();
    lines.extend(now.map(|line| Fact {
        text: ended(line),
        page: Basis::Card(card.name.clone(), None),
    }));
    lines
}

fn death(book: &Book, card: &Card) -> Option<Fact> {
    let mut found = None;
    for fact in lines(book, card) {
        let words = words(&fact.text);
        if name_at(card, &words).is_none() {
            continue;
        }
        if has(&words, &BACK) {
            return None;
        }
        if let Some(text) = dies(&fact.text, card) {
            let text = ended(text);
            found = Some(Fact { text, ..fact });
        }
    }
    found
}

fn act(words: &[Word], name: &std::ops::Range<usize>) -> Option<std::ops::Range<usize>> {
    let word = |at: usize| words.get(at).map_or("", |word| word.text.as_str());
    if word(name.end - 1).ends_with("'s") {
        return None;
    }
    let is_act = |word: &str| {
        let own = root(word);
        ACTS.iter()
            .any(|known| *known == word || root(known) == own)
    };
    let skipped = usize::from(FILL.contains(&word(name.end)));
    let at = name.end + skipped;
    if is_act(word(at)) {
        return Some(name.start..at + 1);
    }
    let is_said = name.start == 1 && SAID.contains(&word(0));
    is_said.then_some(0..name.end)
}

pub fn doubts(scene: &Scene) -> Vec<Doubt> {
    let mut all = Vec::new();
    for card in &scene.book.stage.cast {
        let is_there = |words: &[Word]| name_at(card, words).is_some();
        if !scene.sentences.iter().any(|own| is_there(&own.words)) {
            continue;
        }
        let Some(fact) = death(scene.book, card) else {
            continue;
        };
        let found = scene.sentences.iter().find_map(|own| {
            let told = own
                .words
                .iter()
                .filter(|word| !scene.is_said(word.at.start));
            let told: Vec<Word> = told.cloned().collect();
            let name = name_at(card, &told).filter(|_| !has(&told, &APART))?;
            let own = act(&told, &name)?;
            Some(told[own.start].at.start..told[own.end - 1].at.end)
        });
        all.extend(found.map(|at| Doubt {
            at,
            quote: String::new(),
            compared: fact.text.clone(),
            known: fact.text,
            why: format!("{} is dead at this place.", card.name),
            page: fact.page,
            sure: Sure::Likely,
        }));
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use quill_book::Step;
    use quill_book::samples::book;

    #[test]
    fn a_dead_man_who_acts_is_seen() {
        let mut book = book();
        let found = |book: &Book, text: &str| {
            let scene = Scene::new(book, text);
            let all = doubts(&scene).into_iter();
            all.map(|own| text[own.at].to_owned()).collect::<Vec<_>>()
        };
        let text = "Tobin laughed and sat down.";
        assert!(found(&book, text).is_empty());
        let step = Step {
            text: "Tobin drowned in the ford.".into(),
            ..Step::default()
        };
        book.stage.card_mut("Tobin").unwrap().steps.push(step);
        for (text, quote) in [
            (text, "Tobin laughed"),
            ("\u{201c}I know,\u{201d} said Tobin.", "said Tobin"),
            (
                "It rained. Then old Tobin still nodded.",
                "Tobin still nodded",
            ),
        ] {
            assert_eq!(found(&book, text), [quote], "{text}");
        }
        for text in [
            "Tobin had laughed about it.",
            "Jem remembered how Tobin laughed.",
            "\u{201c}Tobin said so,\u{201d} Mara whispered.",
            "Tobin\u{2019}s coat hung on the wall.",
            "Mara laughed.",
        ] {
            assert!(found(&book, text).is_empty(), "{text}");
        }
        let back = Step {
            text: "Tobin is alive after all.".into(),
            ..Step::default()
        };
        book.stage.card_mut("Tobin").unwrap().steps.push(back);
        assert!(found(&book, text).is_empty());
    }
}
