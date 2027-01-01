use super::check;
use super::sort::Sort;
use quill_book::words::{has_words, plain};

const BOOK: [&str; 16] = [
    "book", "story", "novel", "reader", "readers", "chapter", "series", "buch", "roman", "leser",
    "kapitel", "boek", "verhaal", "storie", "lesers", "hoofstuk",
];
const THEME: [&str; 9] = [
    "theme",
    "asks",
    "question",
    "really about",
    "thema",
    "frage",
    "eigentlich um",
    "tema",
    "eintlik oor",
];
const IS: [&str; 14] = [
    "it is",
    "it's",
    "this is",
    "the book is",
    "this book is",
    "the story is",
    "this story is",
    "the novel is",
    "es ist",
    "das buch ist",
    "die geschichte ist",
    "dit is",
    "die boek is",
    "die storie is",
];
const PLAIN_GENRES: [&str; 8] = [
    "fantasy",
    "fiction",
    "sci-fi",
    "thriller",
    "steampunk",
    "space opera",
    "noir",
    "krimi",
];
const TONE: [&str; 14] = [
    "feel",
    "feels",
    "feeling",
    "tone",
    "mood",
    "reader",
    "atmosphere",
    "stimmung",
    "leser",
    "toon",
    "gevoel",
    "voel",
    "stemming",
    "atmosfeer",
];
const MAIN: [&str; 6] = [
    "line",
    "storyline",
    "plot",
    "centre",
    "center",
    "hauptfigur",
];
const SIDE: [&str; 9] = [
    "line",
    "storyline",
    "subplot",
    "thread",
    "beside",
    "alongside",
    "aside",
    "nebenbei",
    "langs",
];
const MAIN_NAMES: [&str; 6] = [
    "main line",
    "main storyline",
    "main plot",
    "main story",
    "haupthandlung",
    "hooflyn",
];
const SIDE_NAMES: [&str; 7] = [
    "side line",
    "side storyline",
    "side plot",
    "side story",
    "subplot",
    "nebenhandlung",
    "newelyn",
];
const RULE: [&str; 38] = [
    "nobody",
    "nothing",
    "everybody",
    "everyone",
    "whoever",
    "always",
    "never",
    "must",
    "may",
    "forbidden",
    "allowed",
    "law",
    "laws",
    "rule",
    "rules",
    "cannot",
    "belongs",
    "every",
    "only",
    "without",
    "niemand",
    "jeder",
    "jede",
    "immer",
    "nie",
    "niemals",
    "darf",
    "muss",
    "müssen",
    "gesetz",
    "verboten",
    "altyd",
    "nooit",
    "moet",
    "mag",
    "elkeen",
    "wet",
    "verbode",
];
const OPEN: [&str; 18] = [
    "not solved",
    "still open",
    "nicht gelöst",
    "nog oop",
    "not know",
    "don't know",
    "know yet",
    "not decided",
    "undecided",
    "to decide",
    "not sure",
    "find out",
    "weiß nicht",
    "weiß noch",
    "nicht entschieden",
    "weet nie",
    "weet nog",
    "nie besluit",
];
const THOUGHT: [&str; 18] = [
    "maybe",
    "perhaps",
    "could",
    "might",
    "should",
    "would",
    "idea",
    "want",
    "vielleicht",
    "könnte",
    "sollte",
    "idee",
    "dalk",
    "miskien",
    "sou",
    "kon",
    "has to come",
    "what if",
];
const ORDER: [&str; 26] = [
    "first",
    "then",
    "after",
    "afterwards",
    "later",
    "next",
    "finally",
    "at the end",
    "in the end",
    "at last",
    "in the middle",
    "in the beginning",
    "at the beginning",
    "zuerst",
    "dann",
    "danach",
    "später",
    "schließlich",
    "am ende",
    "eers",
    "dan",
    "daarna",
    "later",
    "uiteindelik",
    "op die ou end",
    "aan die einde",
];
const PAST: [&str; 22] = [
    "was", "were", "had", "came", "went", "took", "fell", "began", "ago", "died", "became", "war",
    "waren", "hatte", "hatten", "kam", "wurde", "wurden", "het", "gelede", "toe", "destyds",
];
const FIRST: [&str; 10] = [
    "first",
    "at first",
    "in the beginning",
    "at the beginning",
    "at the start",
    "zuerst",
    "am anfang",
    "eers",
    "aan die begin",
    "in die begin",
];
const PERSONAL: [&str; 20] = [
    "she", "he", "her", "his", "him", "herself", "himself", "sie", "er", "ihr", "ihre", "ihn",
    "ihm", "sein", "seine", "sy", "hy", "haar", "hom", "syne",
];
const PRONOUNS: [&str; 26] = [
    "she", "he", "it", "they", "her", "his", "its", "their", "this", "these", "that", "sie", "er",
    "es", "ihr", "ihre", "sein", "seine", "diese", "dieser", "sy", "hy", "dit", "hulle", "haar",
    "each",
];
const MAYBE: [&str; 7] = [
    "maybe",
    "perhaps",
    "what if",
    "vielleicht",
    "dalk",
    "miskien",
    "wat as",
];
const MANY: [&str; 3] = ["them", "ihnen", "hulle"];
const JOINTS: [&str; 6] = ["and", "but", "und", "aber", "en", "maar"];
const STEPS: usize = 3;

fn has(words: &[String], known: &[&str]) -> bool {
    known.iter().any(|own| has_words(words, &plain(own)))
}

fn begins(words: &[String], known: &[&str]) -> bool {
    known.iter().any(|own| words.starts_with(&plain(own)))
}

pub fn opening(words: &[String]) -> &[String] {
    let is_joint = words
        .first()
        .is_some_and(|word| JOINTS.contains(&word.as_str()));
    &words[usize::from(is_joint)..]
}

pub fn is_step(sentence: &str) -> bool {
    let words = plain(sentence);
    let words = opening(&words);
    begins(words, &ORDER)
}

pub fn begins_with_pronoun(sentence: &str) -> bool {
    let words = plain(sentence);
    let first = opening(&words).first();
    first.is_some_and(|word| PRONOUNS.contains(&word.as_str()))
}

pub fn has_pronoun(sentence: &str) -> bool {
    let words = plain(sentence);
    words.iter().any(|word| PRONOUNS.contains(&word.as_str()))
}

pub fn is_undecided(text: &str) -> bool {
    has(&plain(text), &OPEN)
}

pub fn is_maybe(sentence: &str) -> bool {
    let words = plain(sentence);
    let words = opening(&words);
    begins(words, &MAYBE)
}

pub fn has_many(sentence: &str) -> bool {
    let words = plain(sentence);
    words.iter().any(|word| MANY.contains(&word.as_str()))
}

pub fn is_of_person(sentence: &str) -> bool {
    let words = plain(sentence);
    words.iter().any(|word| PERSONAL.contains(&word.as_str()))
}

fn is_start(sentence: &str) -> bool {
    let words = plain(sentence);
    let words = opening(&words);
    begins(words, &FIRST)
}

pub fn is_past(sentence: &str) -> bool {
    let words = plain(sentence);
    let is_verb = |word: &String| word.len() > 4 && word.ends_with("ed");
    has(&words, &PAST) || words.iter().any(is_verb)
}

pub fn first_step(sentences: &[&str]) -> Option<usize> {
    let steps = sentences.iter().filter(|own| is_step(own)).count();
    let past = sentences.iter().filter(|own| is_past(own)).count();
    let is_plan = steps >= STEPS && past * 2 < sentences.len();
    let first = sentences.iter().position(|own| is_start(own));
    first.filter(|_| is_plan)
}

pub fn line_in(sentence: &str) -> Option<Sort> {
    let words = plain(sentence);
    let is_main = has(&words, &MAIN_NAMES).then_some(Sort::Main);
    is_main.or_else(|| has(&words, &SIDE_NAMES).then_some(Sort::Side))
}

pub fn is_theme(sentence: &str) -> bool {
    has(&plain(sentence), &THEME)
}

pub fn names_kind(sentence: &str) -> bool {
    let words = plain(sentence);
    begins(opening(&words), &IS) || has(&words, &BOOK)
}

pub fn says_genre(sentence: &str) -> bool {
    let words = plain(sentence);
    let words = opening(&words);
    let genres = check::genres(sentence);
    let is_plain = |own: &String| PLAIN_GENRES.iter().any(|known| own.contains(known));
    begins(words, &IS) && (genres.iter().any(is_plain) || has(words, &BOOK) && !genres.is_empty())
}

pub fn is_about_book(sentence: &str) -> bool {
    has(&plain(sentence), &BOOK)
}

pub fn fits(sort: Sort, sentence: &str) -> bool {
    let words = plain(sentence);
    let is_of_book = has(&words, &BOOK);
    match sort {
        Sort::Idea => is_of_book,
        Sort::Genre => is_of_book || check::genres(sentence).len() > 1,
        Sort::About => has(&words, &THEME),
        Sort::Tone => has(&words, &TONE),
        Sort::Main => is_of_book || has(&words, &MAIN),
        Sort::Side => has(&words, &SIDE),
        Sort::Rule => has(&words, &RULE),
        Sort::Promise => sentence.contains('?') || has(&words, &OPEN),
        Sort::Thought => has(&words, &THOUGHT),
        Sort::Point => is_step(sentence) || is_of_book,
        _ => false,
    }
}

pub fn is_any(sentence: &str) -> bool {
    Sort::ALL.into_iter().any(|sort| fits(sort, sentence))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plan_is_known_by_its_steps_and_a_past_is_not() {
        let plan = [
            "The order of things, roughly.",
            "First the drill breaks.",
            "Then Nadia listens and says nothing.",
            "And at the end the whole town listens.",
        ];
        assert_eq!(first_step(&plan), Some(1));
        let past = [
            "First the old king died.",
            "Then his sons were at war.",
            "After that the bridge fell.",
        ];
        assert_eq!(first_step(&past), None);
        assert_eq!(first_step(&plan[..2]), None);
        let way = [
            "Then come eleven platforms.",
            "Then the pump house.",
            "Then the galleries.",
        ];
        assert_eq!(first_step(&way), None);
    }

    #[test]
    fn a_kind_needs_a_word_that_speaks_for_it() {
        assert!(fits(Sort::Rule, "Whoever cuts a rope is put on the ship."));
        assert!(!fits(Sort::Rule, "He limps on the left leg."));
        assert!(fits(Sort::Promise, "Who cut the rope?"));
        assert!(fits(
            Sort::Promise,
            "I do not know yet what she wants with it."
        ));
        assert!(!fits(Sort::Idea, "She wants to open the old door."));
        assert!(fits(Sort::Idea, "The book is about a door."));
        assert!(fits(Sort::Tone, "The feeling of the whole should be warm."));
        assert!(fits(
            Sort::Genre,
            "A quiet fantasy with some mystery in it."
        ));
        assert!(!fits(Sort::Genre, "The mystery of the bell is old."));
        assert!(says_genre("It is science fiction, I suppose."));
        assert!(says_genre("This is a detective story."));
        assert!(!says_genre("It is a mystery to everybody."));
        assert!(!says_genre("He reads fantasy."));
        assert!(!is_any("The houses stand on stilts."));
        assert!(begins_with_pronoun("And she waits.") && !begins_with_pronoun("Ilse waits."));
    }
}
