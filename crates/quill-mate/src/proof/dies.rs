use super::plainly::{Word, spans, words};
use super::scene::name_at;
use quill_book::book::Card;

const DIES: [&str; 7] = [
    "died", "dies", "drowned", "drowns", "perished", "perishes", "starved",
];
const IS_KILLED: [&str; 10] = [
    "dead", "killed", "murdered", "hanged", "executed", "slain", "beheaded", "buried", "drowned",
    "stabbed",
];
const IS: [&str; 9] = [
    "is", "was", "were", "lies", "lay", "found", "falls", "fell", "been",
];
const KILLS: [&str; 14] = [
    "kills", "killed", "murders", "murdered", "executes", "executed", "bury", "buries", "buried",
    "slays", "slew", "beheads", "hang", "hangs",
];
const ENDS: [&str; 5] = ["death", "corpse", "funeral", "grave", "murder"];
const DOUBTFUL: [&str; 24] = [
    "not",
    "never",
    "nearly",
    "almost",
    "would",
    "will",
    "could",
    "if",
    "wants",
    "wanted",
    "fears",
    "feared",
    "thinks",
    "thought",
    "believes",
    "believed",
    "says",
    "said",
    "pretends",
    "dreams",
    "dreamed",
    "threatens",
    "hopes",
    "learns",
];

pub fn has(words: &[Word], known: &[&str]) -> bool {
    let mut own = words.iter();
    own.any(|word| known.contains(&word.text.as_str()))
}

pub fn dies<'a>(line: &'a str, card: &Card) -> Option<&'a str> {
    let sentences = spans(line).into_iter();
    let mut sentences = sentences.map(|at| line[at].trim());
    sentences.find(|sentence| {
        let words = words(sentence);
        let Some(name) = name_at(card, &words).filter(|_| !has(&words, &DOUBTFUL)) else {
            return false;
        };
        let word = |at: usize| words.get(at).map_or("", |word| word.text.as_str());
        let before = |back: usize| name.start.checked_sub(back).map_or("", word);
        if word(name.end - 1).ends_with("'s") {
            return ENDS.contains(&word(name.end)) || word(name.end + 1) == "death";
        }
        let is_hit = |back: usize| KILLS.contains(&before(back)) && !IS.contains(&before(back + 1));
        if is_hit(1) || ["the", "old", "young"].contains(&before(1)) && is_hit(2) {
            return true;
        }
        if before(1) == "of" && before(2) == "death" {
            return true;
        }
        let first = usize::from(["has", "had"].contains(&word(name.end)));
        let at = name.end + first;
        let is_passive = IS.contains(&word(at))
            && (IS_KILLED.contains(&word(at + 1)) || IS_KILLED.contains(&word(at + 2)));
        is_passive || DIES.contains(&word(at))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use quill_book::samples::book;

    #[test]
    fn a_line_tells_that_somebody_died() {
        let book = book();
        let card = book.stage.card("Tobin").unwrap();
        for text in [
            "In the evening Tobin is dead.",
            "Tobin died in the river.",
            "Tobin was found dead below the mill.",
            "Tobin has drowned.",
            "The riders killed Tobin.",
            "They bury old Tobin under the willow.",
            "Mara stands at Tobin\u{2019}s grave.",
            "It was the day of the death of Tobin.",
        ] {
            assert!(dies(text, card).is_some(), "{text}");
        }
        for text in [
            "Tobin killed the miller.",
            "Tobin was nearly killed.",
            "Jem fears that Tobin is dead.",
            "The miller died in Tobin\u{2019}s boat.",
            "Tobin carries the dead miller.",
            "Tobin is tired. The horse is dead.",
        ] {
            assert!(dies(text, card).is_none(), "{text}");
        }
    }
}
