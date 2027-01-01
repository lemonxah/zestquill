use super::found::Found;
use super::sort::Sort;
use quill_book::words::{has_words, plain};

const LONG: usize = 7;
const NAME: usize = 80;
const ARTICLES: [&str; 14] = [
    "the", "a", "an", "der", "die", "das", "den", "dem", "ein", "eine", "le", "la", "el", "de",
];
const TITLES: [&str; 42] = [
    "mr",
    "mrs",
    "ms",
    "miss",
    "dr",
    "doctor",
    "captain",
    "lord",
    "lady",
    "sir",
    "dame",
    "king",
    "queen",
    "prince",
    "princess",
    "duke",
    "duchess",
    "count",
    "countess",
    "baron",
    "master",
    "mistress",
    "mother",
    "father",
    "sister",
    "brother",
    "aunt",
    "uncle",
    "old",
    "young",
    "sergeant",
    "marshal",
    "general",
    "commander",
    "judge",
    "professor",
    "saint",
    "st",
    "herr",
    "frau",
    "könig",
    "königin",
];
const COMMON: [&str; 30] = [
    "he", "she", "they", "it", "her", "him", "them", "i", "we", "you", "his", "man", "woman",
    "boy", "girl", "child", "people", "person", "place", "town", "house", "book", "story", "thing",
    "reader", "author", "er", "sie", "es", "world",
];
const HEADS: [&str; 66] = [
    "premise",
    "genre",
    "tone",
    "theme",
    "themes",
    "mood",
    "plot",
    "outline",
    "summary",
    "overview",
    "notes",
    "ideas",
    "idea",
    "questions",
    "characters",
    "character",
    "people",
    "persons",
    "cast",
    "places",
    "locations",
    "groups",
    "factions",
    "magic",
    "things",
    "objects",
    "items",
    "rules",
    "history",
    "legends",
    "languages",
    "language",
    "line",
    "lines",
    "storyline",
    "storylines",
    "promises",
    "events",
    "timeline",
    "background",
    "setting",
    "lore",
    "world",
    "beginning",
    "middle",
    "end",
    "ending",
    "ende",
    "einde",
    "dinge",
    "chapter",
    "chapters",
    "part",
    "act",
    "introduction",
    "figuren",
    "personen",
    "orte",
    "handlung",
    "ideen",
    "regeln",
    "geschichte",
    "sprachen",
    "welt",
    "fragen",
    "titel",
];

const TELLING: [&str; 22] = [
    "a", "an", "one", "some", "her", "his", "its", "their", "my", "our", "your", "ein", "eine",
    "sein", "seine", "ihr", "ihre", "mein", "meine", "een", "zijn", "haar",
];
const SHOWING: [&str; 5] = ["them", "these", "those", "us", "ihnen"];

const BETWEEN: [&str; 30] = [
    "in", "of", "at", "on", "near", "from", "to", "by", "behind", "under", "above", "below",
    "beside", "with", "and", "or", "von", "bei", "an", "auf", "aus", "zu", "mit", "und", "oder",
    "van", "op", "uit", "met", "en",
];

pub fn bare(name: &str) -> Vec<String> {
    let mut words = plain(name);
    if words.len() > 1 && ARTICLES.contains(&words[0].as_str()) {
        words.remove(0);
    }
    words
}

pub fn core(name: &str) -> Vec<String> {
    let words = bare(name);
    let core = words.iter().filter(|word| !TITLES.contains(&word.as_str()));
    let core: Vec<String> = core.cloned().collect();
    if core.is_empty() { words } else { core }
}

pub fn is_name(name: &str) -> bool {
    let words = bare(name);
    let is_common = words.iter().all(|word| COMMON.contains(&word.as_str()));
    !words.is_empty() && words.len() <= LONG && name.chars().count() <= NAME && !is_common
}

pub fn is_head_only(name: &str) -> bool {
    let words = bare(name);
    let known = |word: &String| HEADS.contains(&word.as_str());
    let is_joint = |word: &String| {
        let light = [
            "and", "of", "the", "open", "main", "side", "loose", "in", "und", "der",
        ];
        light.contains(&word.as_str())
    };
    words.iter().any(known) && words.iter().all(|word| known(word) || is_joint(word))
}

pub fn is_description(name: &str) -> bool {
    let words = plain(name);
    let is_told = words
        .first()
        .is_some_and(|own| TELLING.contains(&own.as_str()));
    let is_shown = words.iter().any(|own| SHOWING.contains(&own.as_str()));
    (is_told || is_shown) && !is_proper(name)
}

pub fn is_proper(name: &str) -> bool {
    let words = name.split_whitespace();
    let words = words.filter(|word| !ARTICLES.contains(&word.to_lowercase().as_str()));
    words
        .filter(|word| word.chars().count() > 2 || word.ends_with('.'))
        .any(|word| word.starts_with(char::is_uppercase))
}

pub fn is_written(name: &str, sentence: &str) -> bool {
    let own = bare(name);
    let words = sentence.split_whitespace().flat_map(|token| {
        let is_big = token.trim_start_matches(|own: char| !own.is_alphanumeric());
        let is_big = is_big.starts_with(char::is_uppercase);
        plain(token).into_iter().map(move |word| (word, is_big))
    });
    let words: Vec<(String, bool)> = words.collect();
    let parts = words.windows(own.len().max(1)).enumerate();
    let mut parts = parts.filter(|(_, part)| part.iter().map(|(word, _)| word).eq(&own));
    let Some(first) = parts.next() else {
        return true;
    };
    let is_big = |(at, part): (usize, &[(String, bool)])| {
        let mut own = part.iter().enumerate();
        own.any(|(place, (word, is_big))| {
            let is_start = at + place == 0 && part.len() == 1;
            *is_big && (is_start || at + place > 0 && word.chars().count() > 2)
        })
    };
    is_big(first) || parts.any(is_big)
}

pub fn is_same(one: &str, two: &str) -> bool {
    let (one, two) = (bare(one), bare(two));
    !one.is_empty() && one == two
}

fn is_core_of(short: &str, long: &str) -> bool {
    let (short, long) = (core(short), core(long));
    !short.is_empty() && short.iter().all(|word| long.contains(word))
}

fn is_near(found: &Found, name: &str, sort: Sort) -> bool {
    if found.sort != Sort::Person || sort != Sort::Person || !is_proper(name) {
        return false;
    }
    let is_own = |own: &String| is_proper(own) && (is_core_of(name, own) || is_core_of(own, name));
    found.names().any(is_own)
}

pub enum Known {
    New,
    One(usize),
    Many,
}

pub fn known(all: &[Found], name: &str, sort: Sort) -> Known {
    let exact = all
        .iter()
        .position(|found| found.names().any(|own| is_same(own, name)));
    if let Some(place) = exact {
        return Known::One(place);
    }
    let near = all.iter().enumerate();
    let near = near.filter(|(_, found)| is_near(found, name, sort));
    let near: Vec<usize> = near.map(|(place, _)| place).collect();
    match near[..] {
        [] => Known::New,
        [one] => Known::One(one),
        _ => Known::Many,
    }
}

pub fn stands_in(name: &str, words: &[String]) -> bool {
    has_words(words, &bare(name))
}

pub fn is_subject(found: &Found, sentence: &str) -> bool {
    let words = bare(sentence);
    let is_own = |name: &[String]| words.starts_with(name) && words.len() > name.len() + 1;
    found.names().any(|name| is_own(&bare(name)))
}

pub fn are_apart(one: &str, two: &str, words: &[String]) -> bool {
    let (one, two) = (bare(one), bare(two));
    if one.iter().any(|word| two.contains(word)) {
        return false;
    }
    let is_joined = |first: &[String], second: &[String]| {
        let places = words.windows(first.len().max(1)).enumerate();
        let mut places = places.filter(|(_, part)| *part == first);
        places.any(|(at, _)| {
            let rest = &words[at + first.len()..];
            let Some((next, rest)) = rest.split_first() else {
                return false;
            };
            let is_article = rest
                .first()
                .is_some_and(|word| ARTICLES.contains(&word.as_str()));
            let rest = &rest[usize::from(is_article)..];
            BETWEEN.contains(&next.as_str()) && rest.starts_with(second)
        })
    };
    is_joined(&one, &two) || is_joined(&two, &one)
}

pub fn is_fuller(new: &str, old: &str) -> bool {
    is_proper(new) && is_core_of(old, new) && bare(new).len() > bare(old).len()
}

pub fn persons_in(text: &str, all: &[Found]) -> Vec<usize> {
    let words = plain(text);
    let mut places: Vec<(usize, usize)> = Vec::new();
    for (place, found) in all.iter().enumerate() {
        if found.sort != Sort::Person {
            continue;
        }
        let names = found.names().filter(|name| is_proper(name));
        let mut firsts = names.flat_map(|name| {
            let mut ways = vec![bare(name)];
            let core = core(name);
            if core.len() > 1 {
                ways.push(vec![core[0].clone()]);
            }
            ways.push(core);
            ways
        });
        let stands = firsts.find_map(|own| words.windows(own.len()).position(|part| part == own));
        places.extend(stands.map(|at| (at, place)));
    }
    places.sort_unstable();
    places.into_iter().map(|(_, place)| place).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all() -> Vec<Found> {
        let mut corin = Found::new(Sort::Person, "Corin Thale");
        corin.others.push("the Reeve".into());
        vec![
            corin,
            Found::new(Sort::Person, "Brede Thale"),
            Found::new(Sort::Person, "Queen Isolde"),
            Found::new(Sort::Group, "The Hall of Lines"),
        ]
    }

    fn at(name: &str, sort: Sort) -> Option<usize> {
        match known(&all(), name, sort) {
            Known::One(place) => Some(place),
            _ => None,
        }
    }

    #[test]
    fn a_name_in_another_form_is_the_same_one() {
        assert_eq!(at("Corin", Sort::Person), Some(0));
        assert_eq!(at("the reeve", Sort::Person), Some(0));
        assert_eq!(at("Isolde", Sort::Person), Some(2));
        assert_eq!(at("Lady Brede Thale", Sort::Person), Some(1));
        assert_eq!(at("Hall of Lines", Sort::Place), Some(3));
        assert_eq!(at("Hall", Sort::Place), None);
        assert_eq!(at("Ilse", Sort::Person), None);
        assert!(matches!(known(&all(), "Thale", Sort::Person), Known::Many));
    }

    #[test]
    fn a_house_in_a_town_is_not_the_town() {
        let apart = |one: &str, two: &str, text: &str| are_apart(one, two, &plain(text));
        let text = "She was trained in the Hall of Lines in Verrin.";
        assert!(apart("Verrin", "the Hall of Lines", text));
        assert!(!apart(
            "Corin Thale",
            "the Reeve",
            "Corin Thale, called the Reeve, limps."
        ));
        assert!(!apart("Ilse Marrow", "Ilse", "Ilse Marrow and Ilse."));
        assert!(apart("Ilse", "Corin", "Ilse and Corin wait."));
    }

    #[test]
    fn a_small_word_is_no_name_because_it_stands_at_the_start_of_a_list() {
        assert!(!is_written("Library", "They hide in the library."));
        assert!(!is_written("The lift", "The lift is old."));
        assert!(!is_written(
            "Clock tower",
            "Clock tower and bridge are old."
        ));
        assert!(is_written("Library", "It is called the Library."));
        assert!(is_written("Leavings", "Leavings are dreams."));
        assert!(is_written("Ilse", "Here waits \"Ilse\"."));
        assert!(is_written("Rook", "Nobody is here."));
    }

    #[test]
    fn a_sentence_about_something_begins_with_it() {
        let hall = Found::new(Sort::Group, "the hall of lines");
        assert!(is_subject(&hall, "The Hall of Lines trains her."));
        assert!(!is_subject(&hall, "She waits in the Hall of Lines."));
        assert!(!is_subject(&hall, "The Hall of Lines."));
    }

    #[test]
    fn some_words_are_no_names() {
        assert!(!is_name("she") && !is_name("the man") && !is_name(""));
        assert!(!is_name("the one who came over the hill and stayed"));
        assert!(is_name("the Reeve") && is_name("Maps"));
        assert!(is_head_only("The main line") && is_head_only("Rules of the world"));
        assert!(!is_head_only("The Map War") && !is_head_only("Ilse"));
        assert!(is_proper("the Reeve") && !is_proper("the reeve"));
        assert!(is_fuller("Ilse Marrow", "Ilse") && !is_fuller("Brede", "Ilse"));
    }

    #[test]
    fn a_description_is_not_another_name() {
        for own in [
            "her brother",
            "a guild",
            "A grey weight",
            "the largest of them",
        ] {
            assert!(is_description(own), "{own}");
        }
        for own in ["the Reeve", "the courier", "Her Majesty", "Anna", "Old Ann"] {
            assert!(!is_description(own), "{own}");
        }
    }

    #[test]
    fn persons_are_found_in_a_text_in_their_order() {
        assert_eq!(persons_in("does not trust Brede or Corin", &all()), [1, 0]);
        assert_eq!(persons_in("the Reeve limps", &all()), [0]);
        assert!(persons_in("a reed", &all()).is_empty());
    }
}
