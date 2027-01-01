use super::guard;
use super::said::is_named_speaker;
use quill_book::book::{Book, By, Card, Piece};
use quill_book::notes::Kind;
use quill_book::words::{listed, plain, sentences};

const DIES: [&str; 4] = ["dies", "died", "perishes", "perished"];
const IS: [&str; 7] = ["is", "was", "lies", "lay", "found", "has", "been"];
const DEAD: [&str; 9] = [
    "dead",
    "killed",
    "murdered",
    "slain",
    "executed",
    "hanged",
    "beheaded",
    "strangled",
    "lifeless",
];
const ON: [&str; 26] = [
    "in", "on", "at", "by", "because", "and", "when", "before", "after", "with", "inside", "under",
    "near", "behind", "beside", "since", "while", "for", "from", "during", "outside", "now",
    "there", "too", "already", "as",
];
const KILLS: [&str; 6] = ["kills", "killed", "murders", "murdered", "slays", "slew"];
const REMAINS: [&str; 5] = ["corpse", "grave", "funeral", "death", "murder"];
const FINDS: [&str; 7] = [
    "find",
    "finds",
    "found",
    "discover",
    "discovers",
    "discovered",
    "sees",
];
const TOUCH: [&str; 12] = [
    "hand", "hands", "finger", "fingers", "lip", "lips", "mouth", "kiss", "kisses", "kissed",
    "tongue", "touch",
];
const DOUBTS: [&str; 34] = [
    "not",
    "never",
    "nobody",
    "if",
    "almost",
    "nearly",
    "alive",
    "pretend",
    "pretends",
    "pretended",
    "think",
    "thinks",
    "thought",
    "believe",
    "believes",
    "believed",
    "maybe",
    "perhaps",
    "would",
    "could",
    "might",
    "will",
    "want",
    "wants",
    "plans",
    "threatens",
    "threatened",
    "fears",
    "feared",
    "dreams",
    "dreamed",
    "escapes",
    "faked",
    "survives",
];
const LIVES: [&str; 6] = [
    "alive",
    "survived",
    "survives",
    "resurrected",
    "revived",
    "undead",
];
const UNSURE: [&str; 16] = [
    "not", "never", "no", "if", "whether", "maybe", "perhaps", "might", "could", "would", "hopes",
    "hoped", "believes", "believed", "thinks", "thought",
];
const NEAR: usize = 5;
const MOST: usize = 8;

fn has(words: &[String], all: &[&str]) -> bool {
    words.iter().any(|word| all.contains(&word.as_str()))
}

pub fn is_told_dead(card: &Card, sentence: &str) -> bool {
    let words = plain(sentence);
    let Some(at) = card.named_at(&words) else {
        return false;
    };
    if has(&words, &DOUBTS) || sentence.contains("n't") {
        return false;
    }
    let (before, after) = (&words[..at.start], &words[at.end..]);
    let is_owner = words[at.end - 1].ends_with("'s");
    let near = &after[..after.len().min(NEAR)];
    let last = before.len().saturating_sub(2);
    let has_body = |words: &[String]| has(words, &["body"]) && !guard::is_intimate(sentence);
    if is_owner {
        let first = &after[..after.len().min(2)];
        let is_found = has(before, &FINDS) && !has(before, &TOUCH);
        return has(first, &REMAINS) || has_body(first) && (is_found || has(first, &DEAD));
    }
    let is_of = before.last().is_some_and(|word| word == "of");
    if is_of && (has(&before[last..], &REMAINS) || has_body(&before[last..])) {
        return true;
    }
    if before
        .last()
        .is_some_and(|word| KILLS.contains(&word.as_str()))
    {
        return true;
    }
    if has(&after[..after.len().min(2)], &DIES) {
        return true;
    }
    let is_found = before
        .last()
        .is_some_and(|word| FINDS.contains(&word.as_str()));
    let state = near.iter().position(|word| DEAD.contains(&word.as_str()));
    state.is_some_and(|place| {
        let next = near.get(place + 1).map(String::as_str);
        let others = near[..place]
            .iter()
            .filter(|word| !IS.contains(&word.as_str()));
        let is_end = next.is_none_or(|next| ON.contains(&next));
        let is_so = has(&near[..place], &IS) || place == 0 && is_found;
        is_so && others.count() <= 1 && is_end
    })
}

fn is_told_alive(card: &Card, sentence: &str) -> bool {
    let words = plain(sentence);
    let is_sure = !has(&words, &UNSURE) && !sentence.contains("n't");
    is_sure && has(&words, &LIVES) && card.is_named(&words)
}

fn places(book: &Book, card: &Card, is_told: impl Fn(&Card, &str) -> bool) -> Vec<usize> {
    let is_told = |text: &str| sentences(text).iter().any(|one| is_told(card, one));
    let in_pieces = book.pieces.iter().enumerate();
    let in_pieces = in_pieces.filter(|(_, piece)| is_told(&piece.happened));
    let steps = card.steps.iter().filter(|step| is_told(&step.text));
    let events = book.notes.iter().filter(|note| {
        let is_event = Kind::EVENTS.contains(&note.kind) || note.kind == Kind::History;
        is_event && (is_told(&note.text) || is_told(&note.name))
    });
    let from = steps.map(|step| Some(step.from));
    let from = from.chain(events.map(|note| note.from)).flatten();
    let places = from.filter_map(|id| book.place_of(id));
    places.chain(in_pieces.map(|(place, _)| place)).collect()
}

fn is_dead(book: &Book, card: &Card) -> bool {
    let Some(first) = places(book, card, is_told_dead).into_iter().min() else {
        return false;
    };
    let speaks = |piece: &Piece| {
        let is_hers = piece.by == By::Writer && piece.speakers.contains(&card.name);
        is_hers || is_named_speaker(book, piece, card)
    };
    let is_back = places(book, card, is_told_alive)
        .iter()
        .any(|at| *at > first);
    !is_back && !book.pieces[first + 1..].iter().any(|piece| speaks(piece))
}

pub fn dead(book: &Book) -> Vec<String> {
    let cast = book.stage.cast.iter();
    let cast = cast.filter(|card| is_dead(book, card));
    cast.map(|card| card.name.clone()).collect()
}

pub fn told(book: &Book) -> Option<String> {
    let mut dead = dead(book);
    let older = dead.len().saturating_sub(MOST);
    let dead = dead.split_off(older);
    let dead: Vec<&str> = dead.iter().map(String::as_str).collect();
    (!dead.is_empty()).then(|| format!("Dead: {}.", listed(&dead)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use quill_book::book::{Owner, Pronoun};
    use quill_book::notes::Note;
    use std::sync::Arc;

    #[test]
    fn only_a_plain_sentence_makes_somebody_dead() {
        let card = Card::new("Ruben", Owner::Shared);
        for text in [
            "Ruben was killed because he saw too much.",
            "Felix finds Ruben's lifeless body in the lighthouse.",
            "They find the body of Ruben in the attic.",
            "Ruben dies in her arms.",
            "Somebody murdered Ruben at night.",
            "Ruben is found dead in the boat.",
            "Felix finds Ruben dead.",
            "Mara and Felix talk about Ruben's death.",
        ] {
            assert!(is_told_dead(&card, text), "{text}");
        }
        for text in [
            "Ruben killed the guard.",
            "Ruben was told that the old guard is dead.",
            "Ruben was told Mara is dead.",
            "Ruben found the dead guard.",
            "Ruben is dead tired.",
            "Felix finds Ruben dead tired.",
            "Mara wants to know if Ruben is dead.",
            "Ruben was almost killed by the wave.",
            "Ruben pretended to be dead.",
            "Mara leans against Ruben's body.",
            "They kissed, and her hands found Ruben's body.",
            "Somebody killed Ruben's horse.",
            "Mara is dead, and Ruben weeps.",
            "Ruben finds the dead guard.",
        ] {
            assert!(!is_told_dead(&card, text), "{text}");
        }
        let card = Card::new("the old miller", Owner::Shared);
        assert!(is_told_dead(&card, "The old miller is dead."));
        assert!(!is_told_dead(&card, "The old miller sells a dead horse."));
    }

    #[test]
    fn who_speaks_again_is_not_dead() {
        let mut book = Book::new("a");
        book.new_chapter("");
        for name in ["Felix", "Ruben", "Mara"] {
            book.stage.add(Card::new(name, Owner::Shared));
        }
        book.add(By::Mate, "Ruben lies in the boat.", Vec::new());
        book.add(By::Mate, "Mara closes the door.", Vec::new());
        Arc::make_mut(&mut book.pieces[0]).happened = "Felix finds Ruben dead in the boat.".into();
        assert_eq!(dead(&book), ["Ruben"]);
        let id = book.pieces[1].id;
        book.learn(
            Note::new(Kind::Event, "The fire", "Mara dies in the fire."),
            id,
        );
        assert_eq!(dead(&book), ["Ruben", "Mara"]);
        assert_eq!(told(&book).unwrap(), "Dead: Ruben and Mara.");
        book.add(By::Writer, "\"I was only asleep,\" says Ruben.", Vec::new());
        Arc::make_mut(&mut book.pieces[2]).speakers = vec!["Ruben".into()];
        assert_eq!(dead(&book), ["Mara"]);
    }

    #[test]
    fn only_who_is_named_as_speaking_or_living_is_back() {
        let mut book = Book::new("a");
        book.new_chapter("");
        for (name, pronoun) in [("Ulla", Pronoun::She), ("Ingrid", Pronoun::She)] {
            let mut card = Card::new(name, Owner::Shared);
            card.pronoun = pronoun;
            book.stage.add(card);
        }
        book.add(By::Mate, "Sander told them about Ulla.", Vec::new());
        let id = book.pieces[0].id;
        let text = "Ulla was found dead at the base of the lighthouse.";
        book.learn(Note::new(Kind::History, "Ulla's death", text), id);
        let told = "Ingrid stopped. Here they found Ulla's body. \"She was my mother,\" she said.";
        book.add(By::Mate, told, Vec::new());
        let speakers = crate::said::speakers(&book, &book.pieces[1], "");
        assert_eq!(speakers, ["Ingrid"]);
        Arc::make_mut(&mut book.pieces[1]).speakers = vec!["Ulla".into()];
        assert_eq!(dead(&book), ["Ulla"]);
        let mut back = book.clone();
        back.add(By::Mate, "\"You found me,\" said Ulla.", Vec::new());
        assert!(dead(&back).is_empty());
        book.add(By::Mate, "The door opened.", Vec::new());
        Arc::make_mut(&mut book.pieces[2]).happened = "Ingrid hopes that Ulla is alive.".into();
        assert_eq!(dead(&book), ["Ulla"]);
        Arc::make_mut(&mut book.pieces[2]).happened = "Ingrid finds Ulla alive.".into();
        assert!(dead(&book).is_empty());
    }
}
