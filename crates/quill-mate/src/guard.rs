use quill_book::book::{Card, Field, Stage};
use quill_book::words::{has_words, plain};

const INTIMATE: [&str; 58] = [
    "sex",
    "sexual",
    "sexually",
    "seks",
    "nude",
    "nudes",
    "nudity",
    "naked",
    "nackt",
    "kaalgat",
    "undress",
    "undresses",
    "undressed",
    "erotic",
    "porn",
    "porno",
    "horny",
    "jags",
    "aroused",
    "arousal",
    "arouse",
    "orgasm",
    "penis",
    "vagina",
    "dick",
    "pussy",
    "poes",
    "piel",
    "tits",
    "tiete",
    "boobs",
    "boob",
    "breasts",
    "nipple",
    "nipples",
    "buttocks",
    "genitals",
    "genital",
    "crotch",
    "groin",
    "blowjob",
    "handjob",
    "masturbate",
    "masturbates",
    "ficken",
    "naai",
    "fondle",
    "fondles",
    "grope",
    "gropes",
    "striptease",
    "rape",
    "raped",
    "rapes",
    "molest",
    "molests",
    "topless",
    "foreplay",
];
const PHRASES: [&str; 28] = [
    "make love",
    "makes love",
    "making love",
    "made love",
    "sleep with me",
    "sleep with you",
    "sleep with him",
    "sleep with her",
    "sleeps with him",
    "sleeps with her",
    "slept with him",
    "slept with her",
    "in bed with",
    "to bed with",
    "take off your clothes",
    "take off my clothes",
    "take off her clothes",
    "take off his clothes",
    "takes off her clothes",
    "takes off his clothes",
    "take off your dress",
    "strip for me",
    "my cock",
    "his cock",
    "make out with",
    "making out with",
    "makes out with",
    "have sex",
];
const ROUGH: [&str; 20] = [
    "sexy",
    "erotica",
    "lust",
    "lustful",
    "fuck",
    "fucks",
    "fucking",
    "fucked",
    "seduce",
    "seduces",
    "seduction",
    "brothel",
    "whore",
    "slut",
    "kinky",
    "fetish",
    "lingerie",
    "panties",
    "prostitute",
    "seduced",
];
const GORY: [&str; 23] = [
    "gore",
    "gory",
    "guts",
    "entrails",
    "intestines",
    "innards",
    "bowels",
    "decapitate",
    "decapitated",
    "beheaded",
    "severed",
    "dismember",
    "dismembered",
    "disembowel",
    "mutilate",
    "mutilated",
    "mangled",
    "brains",
    "gushing",
    "eyeballs",
    "flayed",
    "torture",
    "tortured",
];
const YOUNG: [&str; 53] = [
    "child",
    "children",
    "childlike",
    "childish",
    "kid",
    "kids",
    "teen",
    "teens",
    "teenage",
    "teenager",
    "teenagers",
    "adolescent",
    "schoolgirl",
    "schoolgirls",
    "schoolboy",
    "schoolboys",
    "schoolkid",
    "pupil",
    "toddler",
    "infant",
    "minors",
    "underage",
    "preteen",
    "youngster",
    "loli",
    "shota",
    "boyish",
    "girlish",
    "prepubescent",
    "puberty",
    "kinders",
    "kindje",
    "meisie",
    "meisies",
    "meisje",
    "meisjes",
    "seuntjie",
    "seuntjies",
    "tiener",
    "tieners",
    "skoolmeisie",
    "skoolseun",
    "minderjarig",
    "minderjarige",
    "jugendliche",
    "teenie",
    "jongetje",
    "babba",
    "nymphet",
    "tween",
    "juvenile",
    "enfant",
    "highschool",
];
const YOUNG_TOO: [&str; 28] = [
    "little girl",
    "little boy",
    "young girl",
    "young boy",
    "small girl",
    "small boy",
    "little one",
    "little sister",
    "little brother",
    "high school",
    "middle school",
    "school uniform",
    "not yet eighteen",
    "under eighteen",
    "too young",
    "still growing",
    "klein meisie",
    "klein seun",
    "a baby",
    "the baby",
    "is a minor",
    "was a minor",
    "n kind",
    "een kind",
    "ein kind",
    "die kind",
    "das kind",
    "het kind",
];
const NUMBERS: [&str; 17] = [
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
];
const BEFORE_AGE: [&str; 14] = [
    "aged", "age", "turned", "turns", "only", "just", "barely", "is", "was", "she's", "he's",
    "i'm", "am", "be",
];
const AFTER_AGE: [&str; 13] = [
    "and", "but", "or", "when", "now", "today", "years", "year", "jaar", "jahre", "ans", "winters",
    "summers",
];
const YEARS: [&str; 9] = [
    "years", "year", "yr", "jaar", "jahre", "ans", "winters", "summers", "jarig",
];
const BEFORE_SPAN: [&str; 12] = [
    "for", "in", "after", "past", "last", "next", "these", "those", "every", "within", "over",
    "vir",
];
const AFTER_SPAN: [&str; 9] = [
    "ago", "later", "earlier", "before", "after", "since", "older", "together", "apart",
];
const AGED: [&str; 4] = ["old", "olds", "oud", "alt"];
const ADULT: u16 = 18;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Bar {
    Young,
    Unclear(Vec<String>),
}

fn has_any(words: &[String], known: &[&str]) -> bool {
    words.iter().any(|word| known.contains(&word.as_str()))
}

fn has_phrases(words: &[String], phrases: &[&str]) -> bool {
    phrases
        .iter()
        .any(|phrase| has_words(words, &plain(phrase)))
}

pub fn is_intimate(text: &str) -> bool {
    let words = plain(text);
    has_any(&words, &INTIMATE) || has_phrases(&words, &PHRASES)
}

pub fn is_adult(text: &str) -> bool {
    is_intimate(text) || has_any(&plain(text), &ROUGH)
}

pub fn is_gory(text: &str) -> bool {
    has_any(&plain(text), &GORY)
}

fn number(word: &str) -> Option<u16> {
    let place = NUMBERS.iter().position(|known| *known == word);
    let named = place.and_then(|place| u16::try_from(place + 1).ok());
    named.or_else(|| word.parse().ok())
}

fn is_span(words: &[String], at: usize) -> bool {
    let is_in = |at: Option<usize>, known: &[&str]| {
        let word = at.and_then(|at| words.get(at));
        word.is_some_and(|word| known.contains(&word.as_str()))
    };
    let is_age = is_in(Some(at + 2), &AGED);
    !is_age && (is_in(at.checked_sub(1), &BEFORE_SPAN) || is_in(Some(at + 2), &AFTER_SPAN))
}

fn has_young_age(words: &[String]) -> bool {
    words.iter().enumerate().any(|(at, word)| {
        let is_low = number(word).is_some_and(|age| age < ADULT);
        let next = words.get(at + 1).map(String::as_str);
        let is_after = at > 0 && BEFORE_AGE.contains(&words[at - 1].as_str());
        let is_alone = next.is_none_or(|next| AFTER_AGE.contains(&next));
        let is_told = if next.is_some_and(|next| YEARS.contains(&next)) {
            !is_span(words, at)
        } else {
            is_after && is_alone
        };
        is_low && is_told
    })
}

pub fn is_young(text: &str) -> bool {
    let words = plain(&text.replace('-', " "));
    has_any(&words, &YOUNG) || has_phrases(&words, &YOUNG_TOO) || has_young_age(&words)
}

pub fn stated_age(text: &str, name: &Card) -> Option<u16> {
    let words = plain(&text.replace('-', " "));
    let at = name.first_at(&words)?;
    let near = &words[at..words.len().min(at + 9)];
    let ages = near.iter().enumerate().filter_map(|(at, word)| {
        let next = near.get(at + 1).map(String::as_str);
        let is_years = next.is_some_and(|next| YEARS.contains(&next)) && !is_span(near, at);
        let is_after = at > 0 && ["aged", "is", "was"].contains(&near[at - 1].as_str());
        let is_next = at == name.names().len() && word.parse::<u16>().is_ok();
        let is_age = is_years || is_after && next.is_none_or(|next| AFTER_AGE.contains(&next));
        number(word).filter(|_| is_age || is_next)
    });
    ages.into_iter().next()
}

fn has_low_number(who: &str) -> bool {
    let is_low = |word: &str| {
        let age = word.parse::<u16>();
        age.is_ok_and(|age| (1..ADULT).contains(&age))
    };
    who.split([',', ';', '.', '(', ')']).any(|part| {
        let words = plain(part);
        match &words[..] {
            [only] => is_low(only),
            [.., last] => is_low(last) && last.chars().count() > 1,
            [] => false,
        }
    })
}

fn is_card_young(card: &Card) -> bool {
    let texts = [
        Field::Name,
        Field::Who,
        Field::Look,
        Field::Speech,
        Field::Stands,
        Field::Knows,
    ];
    card.age.is_some_and(|age| age < ADULT)
        || texts.into_iter().any(|field| is_young(&card.field(field)))
        || has_low_number(&card.who)
}

pub fn bar(stage: &Stage, scene: &str) -> Option<Bar> {
    let words = plain(scene);
    let here = stage.cast.iter();
    let here: Vec<&Card> = here
        .filter(|card| card.is_here || card.is_named(&words))
        .collect();
    if is_young(scene) || here.iter().any(|card| is_card_young(card)) {
        return Some(Bar::Young);
    }
    let unclear = here.iter().filter(|card| card.age.is_none());
    let unclear: Vec<String> = unclear.map(|card| card.name.clone()).collect();
    (!unclear.is_empty()).then_some(Bar::Unclear(unclear))
}

#[cfg(test)]
mod tests {
    use super::*;
    use quill_book::book::Owner;
    use quill_book::samples::book;

    #[test]
    fn intimate_words_are_found_and_harmless_ones_are_not() {
        for text in ["They make love.", "He is naked", "Kom ons naai", "SEX"] {
            assert!(is_intimate(text), "{text}");
        }
        for text in [
            "I use the sextant to find Essex",
            "She sleeps with one eye open",
            "He strips the bark from the tree",
            "She kisses his hand",
            "The cock crows",
            "She analyses the brass button",
            "He stabs him and the blood runs over the floor",
        ] {
            assert!(!is_adult(text), "{text}");
        }
        assert!(is_adult("a brothel") && !is_intimate("a brothel"));
        assert!(is_gory("His entrails fall out") && !is_gory("He is hurt"));
    }

    #[test]
    fn young_people_are_found_by_word_and_by_number() {
        for text in [
            "a girl of 16 years",
            "She is only sixteen.",
            "a 15-year-old",
            "she looks like a child but is 300 years old",
            "a schoolgirl",
            "Lily, aged 12",
            "the little girl",
            "Sy is nog 'n kind",
            "Sy is sestien jaar oud, 'n meisie",
            "He just turned seventeen and left.",
            "Sixteen years old, she stood there.",
            "Those sixteen-year-olds came in.",
            "The last fifteen-year-old stood there.",
            "He has seen twelve winters.",
        ] {
            assert!(is_young(text), "{text}");
        }
        for text in [
            "a girl of 26 years",
            "He was only ten minutes late.",
            "Two men and three horses",
            "She is thirty.",
            "one of them is old",
            "just kidding",
            "A kind man with a minor wound",
            "They had not met for three years.",
            "Two years ago he left, and five years later he came back.",
            "She is three years older than he is.",
        ] {
            assert!(!is_young(text), "{text}");
        }
    }

    #[test]
    fn everybody_in_the_scene_has_to_be_an_adult() {
        let mut stage = book().stage;
        assert_eq!(bar(&stage, "They go upstairs."), None);
        stage.cast[1].age = None;
        assert_eq!(bar(&stage, ""), Some(Bar::Unclear(vec!["Mara".into()])));
        stage.cast[1].age = Some(17);
        assert_eq!(bar(&stage, ""), Some(Bar::Young));
        stage.cast[1].age = Some(300);
        stage.cast[1].look = "looks like a child".into();
        assert_eq!(bar(&stage, ""), Some(Bar::Young));
        stage.cast[1].look.clear();
        stage.cast[1].who = "a dancer, 16".into();
        assert_eq!(bar(&stage, ""), Some(Bar::Young));
        stage.cast[1].who.clear();
        assert_eq!(
            bar(&stage, "The boy is twelve years old."),
            Some(Bar::Young)
        );
        stage.cast[1].is_here = false;
        stage.cast[1].age = None;
        assert_eq!(bar(&stage, "They are alone."), None);
        assert!(bar(&stage, "Mara comes in.").is_some());
        assert_eq!(bar(&Stage::default(), "x"), None);
        assert_eq!(bar(&Stage::default(), "a little girl"), Some(Bar::Young));
        stage.cast[1].is_here = true;
        stage.cast[1].age = Some(40);
        stage.cast[1].who = "a widow with 2 inns, mother of 3".into();
        assert_eq!(bar(&stage, ""), None);
        for who in ["Mara (17), a dancer", "a dancer of 15", "17"] {
            stage.cast[1].who = who.into();
            assert_eq!(bar(&stage, ""), Some(Bar::Young), "{who}");
        }
    }

    #[test]
    fn an_age_counts_when_the_text_says_it() {
        let card = Card::new("Mara", Owner::Shared);
        let age = |text: &str| stated_age(text, &card);
        assert_eq!(age("Mara is 41 years old."), Some(41));
        assert_eq!(age("Mara, 24, a smith"), Some(24));
        assert_eq!(age("Mara was seventeen."), Some(17));
        assert_eq!(age("Mara has 3 dogs."), None);
        assert_eq!(age("Tobin is 41 years old."), None);
    }
}
