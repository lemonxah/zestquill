use std::collections::HashMap;
use std::sync::LazyLock;

const TEXTS: [&str; 2] = [
    include_str!("../words/english.txt"),
    include_str!("../words/more.txt"),
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Kind {
    #[default]
    Any,
    British,
    American,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Signs {
    not_british: bool,
    not_american: bool,
    pub is_common: bool,
    pub is_rude: bool,
}

pub const COMMON: Signs = Signs {
    not_british: false,
    not_american: false,
    is_common: true,
    is_rude: false,
};

static WORDS: LazyLock<HashMap<&'static str, Signs>> = LazyLock::new(|| {
    let lines = TEXTS.iter().flat_map(|text| text.lines());
    let words = lines.map(|line| {
        let (word, signs) = line.split_once(' ').unwrap_or((line, ""));
        (word, Signs::of(signs))
    });
    words.collect()
});

impl Signs {
    fn of(letters: &str) -> Self {
        let has = |letter: char| letters.contains(letter);
        Self {
            not_british: has('a') || has('o'),
            not_american: has('b') || has('o'),
            is_common: has('c'),
            is_rude: has('r'),
        }
    }

    pub fn is_of_one_side(self) -> bool {
        self.not_british != self.not_american
    }
}

impl Kind {
    pub const ALL: [Self; 3] = [Self::Any, Self::British, Self::American];

    pub fn of(language: &str) -> Option<Self> {
        let language = language.trim().to_lowercase().replace('_', "-");
        let (tongue, place) = language.split_once('-').unwrap_or((&language, ""));
        match (tongue, place) {
            ("" | "en", "" | "ca") => Some(Self::Any),
            ("en", "us") => Some(Self::American),
            ("en", _) => Some(Self::British),
            _ => None,
        }
    }

    pub fn language(self) -> &'static str {
        match self {
            Self::Any => "en",
            Self::British => "en-GB",
            Self::American => "en-US",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Any => "Both",
            Self::British => "British",
            Self::American => "American",
        }
    }

    fn has(self, signs: Signs) -> bool {
        match self {
            Self::Any => true,
            Self::British => !signs.not_british,
            Self::American => !signs.not_american,
        }
    }
}

pub fn find(word: &str, kind: Kind) -> Option<Signs> {
    WORDS.get(word).copied().filter(|signs| kind.has(*signs))
}

pub fn all(kind: Kind) -> impl Iterator<Item = (&'static str, Signs)> {
    let words = WORDS.iter().map(|(word, signs)| (*word, *signs));
    words.filter(move |(_, signs)| kind.has(*signs))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_line_of_the_lists_is_a_word_with_known_signs() {
        for line in TEXTS.iter().flat_map(|text| text.lines()) {
            let (word, signs) = line.split_once(' ').unwrap_or((line, ""));
            let is_word = |c: char| c.is_alphabetic() || matches!(c, '\'' | '-');
            assert!(
                word.chars().count() > 1 && word.chars().all(is_word),
                "{line}"
            );
            assert!(signs.chars().all(|sign| "abocr".contains(sign)), "{line}");
        }
        assert!(all(Kind::Any).count() > 90_000);
    }

    #[test]
    fn a_language_has_its_own_spelling() {
        assert_eq!(Kind::of(""), Some(Kind::Any));
        assert_eq!(Kind::of("en"), Some(Kind::Any));
        assert_eq!(Kind::of("en_US"), Some(Kind::American));
        assert_eq!(Kind::of("EN-za"), Some(Kind::British));
        assert_eq!(Kind::of("de-AT"), None);
        for kind in Kind::ALL {
            assert_eq!(Kind::of(kind.language()), Some(kind));
        }
        let known = |word: &str| Kind::ALL.map(|kind| find(word, kind).is_some());
        assert_eq!(known("colour"), [true, true, false]);
        assert_eq!(known("color"), [true, false, true]);
        assert_eq!(known("lamp"), [true, true, true]);
        assert_eq!(known("lammp"), [false, false, false]);
    }
}
