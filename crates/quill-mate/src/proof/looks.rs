use super::colours::{Part, known, shade};
use super::facts::{Basis, Fact, of_card, of_step};
use super::plainly::Word;
use super::scene::{Scene, Sentence, name_at};
use super::{Doubt, Sure};
use crate::known::stands;
use quill_book::book::{Card, Field};
use quill_book::words::sentences;

const LOOSE: [&str; 30] = [
    "if", "dye", "dyed", "wig", "paint", "painted", "lenses", "used", "once", "would", "could",
    "not", "never", "longer", "turned", "turning", "went", "almost", "nearly", "seemed", "looked",
    "imagined", "wished", "like", "until", "before", "light", "dust", "flour", "snow",
];
const FAR: usize = 3;

fn is_loose(sentence: &Sentence, from: usize, until: usize) -> bool {
    let near = &sentence.words[from.saturating_sub(FAR)..sentence.words.len().min(until + FAR)];
    let is_word = |word: &Word| LOOSE.contains(&word.text.as_str());
    let is_after = sentence.words.get(until);
    near.iter().any(is_word)
        || is_after.is_some_and(|word| ["with", "from"].contains(&word.text.as_str()))
}

fn owner<'a>(
    scene: &Scene<'a>,
    place: usize,
    from: usize,
    noun: usize,
) -> Option<(&'a Card, usize, bool)> {
    let words = &scene.sentences[place].words;
    let named = scene.named(words);
    let at = from.checked_sub(1);
    let word = at.map(|at| words[at].text.as_str());
    if let (Some(at), Some(word)) = (at, word) {
        if word.ends_with("'s") {
            let own = |card: &&&Card| name_at(card, &words[at..=at]).is_some();
            return named.iter().find(own).map(|card| (*card, at, true));
        }
        if ["her", "his", "their"].contains(&word) {
            let card = scene.meant(place, at, word)?;
            return Some((card, at, false));
        }
        let [card] = &named[..] else {
            return None;
        };
        let name = name_at(card, words)?;
        let is_own = word == "with" || word == "a" && at > 0 && words[at - 1].text == "with";
        if is_own && name.end <= at && at - name.end <= FAR + 1 {
            return Some((card, name.start, true));
        }
    }
    let is_man = ["eyed", "haired"].contains(&words[noun].text.as_str());
    let next = words.get(noun + 1..noun + 2)?;
    let own = |card: &&&Card| name_at(card, next).is_some();
    let card = named.iter().find(own).filter(|_| is_man)?;
    Some((card, from, true))
}

fn facts(scene: &Scene, card: &Card, part: Part) -> Vec<Fact> {
    let mut facts: Vec<Fact> = [Field::Look, Field::Who]
        .into_iter()
        .filter_map(|field| of_card(card, field))
        .collect();
    facts.extend(card.steps.iter().map(|step| of_step(card, step)));
    let lines = stands(scene.book).iter();
    let lines = lines.filter(|line| line.starts_with(card.name.as_str()));
    facts.extend(lines.map(|line| Fact {
        text: line.clone(),
        page: Basis::Card(card.name.clone(), None),
    }));
    facts.retain(|fact| known(&fact.text, part) > 0);
    facts
}

fn compared(text: &str, part: Part) -> String {
    let mut own = sentences(text).into_iter();
    let own = own.find(|own| known(own, part) > 0);
    own.unwrap_or_else(|| text.to_owned())
}

pub fn doubts(scene: &Scene) -> Vec<Doubt> {
    let mut all = Vec::new();
    for (place, sentence) in scene.sentences.iter().enumerate() {
        for (noun, word) in sentence.words.iter().enumerate() {
            let Some(part) = Part::ALL.into_iter().find(|part| part.is(&word.text)) else {
                continue;
            };
            let own = shade(scene.text, &sentence.words, noun, part);
            if own.colour == 0 || is_loose(sentence, own.from, own.until) {
                continue;
            }
            let Some((card, from, is_named)) = owner(scene, place, own.from, noun) else {
                continue;
            };
            let facts = facts(scene, card, part);
            let colours = facts.iter().map(|fact| known(&fact.text, part));
            let is_known = colours.fold(0, |all, own| all | own) & own.colour > 0;
            let Some(fact) = facts.into_iter().next().filter(|_| !is_known) else {
                continue;
            };
            let end = own.until.max(noun + 1) - 1;
            let end = if ["eyed", "haired"].contains(&word.text.as_str()) {
                (noun + 1).min(sentence.words.len() - 1)
            } else {
                end
            };
            let at = sentence.words[from].at.start..sentence.words[end].at.end;
            let is_said = scene.is_said(at.start);
            all.push(Doubt {
                at,
                quote: String::new(),
                compared: compared(&fact.text, part),
                known: fact.text,
                why: format!("Another colour of the {}.", part.name()),
                page: fact.page,
                sure: match (is_named, is_said) {
                    (_, true) => Sure::Perhaps,
                    (true, false) => Sure::Certain,
                    (false, false) => Sure::Likely,
                },
            });
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use quill_book::samples::book;

    #[test]
    fn another_colour_of_eyes_or_hair_is_seen() {
        let mut book = book();
        let mara = book.stage.card_mut("Mara").unwrap();
        mara.look = "Tall, grey braid, green eyes.".into();
        book.stage.card_mut("Tobin").unwrap().look = "Brown eyes, a scar".into();
        let found = |text: &str| {
            let scene = Scene::new(&book, text);
            let all = doubts(&scene).into_iter();
            all.map(|own| (text[own.at].to_owned(), own.sure))
                .collect::<Vec<_>>()
        };
        for (text, quote, sure) in [
            (
                "Mara\u{2019}s blue eyes were tired.",
                "Mara\u{2019}s blue eyes",
                Sure::Certain,
            ),
            (
                "Mara sat down. Her eyes were very blue.",
                "Her eyes were very blue",
                Sure::Likely,
            ),
            (
                "Tobin laughed. Mara pushed her red hair back.",
                "her red hair",
                Sure::Likely,
            ),
            (
                "The black-haired Mara waited.",
                "black-haired Mara",
                Sure::Certain,
            ),
            (
                "In the door stood Mara, a woman with blue eyes.",
                "Mara, a woman with blue eyes",
                Sure::Certain,
            ),
        ] {
            assert_eq!(found(text), [(quote.to_owned(), sure)], "{text}");
        }
        for text in [
            "Mara\u{2019}s green eyes were tired.",
            "Mara\u{2019}s silver hair fell over her coat.",
            "Mara looked into Tobin\u{2019}s brown eyes.",
            "Mara looked at him. His brown eyes were wet.",
            "Mara\u{2019}s hair was white with flour.",
            "If Mara had blue eyes, nobody saw it.",
            "Mara had dyed her hair black.",
            "Mara hung up the blue coat and closed her eyes.",
            "Jem laughed. Her blue eyes shone.",
            "Mara wrung her hair. Red water ran out.",
        ] {
            assert_eq!(found(text), [], "{text}");
        }
        let step = quill_book::Step {
            text: "She dyed her hair black.".into(),
            ..quill_book::Step::default()
        };
        book.stage.card_mut("Mara").unwrap().steps.push(step);
        let scene = Scene::new(&book, "Mara\u{2019}s black hair was wet.");
        assert_eq!(doubts(&scene), []);
    }
}
