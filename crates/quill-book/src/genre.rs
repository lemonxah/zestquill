use crate::book::Book;
use crate::notes::Kind;
use crate::words::short;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const MOST_MORE: usize = 2;
const NAME: usize = 40;
const GUIDE: usize = 20_000;

pub const EROTICA: &str = "erotica";
pub const GUIDES: [(&str, &str); 20] = [
    ("epic fantasy", include_str!("../genres/epic-fantasy.md")),
    ("urban fantasy", include_str!("../genres/urban-fantasy.md")),
    ("cosy fantasy", include_str!("../genres/cosy-fantasy.md")),
    ("dark fantasy", include_str!("../genres/dark-fantasy.md")),
    ("romance", include_str!("../genres/romance.md")),
    (
        "romantic fantasy",
        include_str!("../genres/romantic-fantasy.md"),
    ),
    ("crime", include_str!("../genres/crime.md")),
    ("thriller", include_str!("../genres/thriller.md")),
    ("mystery", include_str!("../genres/mystery.md")),
    ("horror", include_str!("../genres/horror.md")),
    (
        "science fiction",
        include_str!("../genres/science-fiction.md"),
    ),
    ("dystopia", include_str!("../genres/dystopia.md")),
    ("historical", include_str!("../genres/historical.md")),
    ("adventure", include_str!("../genres/adventure.md")),
    ("comedy", include_str!("../genres/comedy.md")),
    ("drama", include_str!("../genres/drama.md")),
    ("young readers", include_str!("../genres/young-readers.md")),
    ("fairy tale", include_str!("../genres/fairy-tale.md")),
    ("slice of life", include_str!("../genres/slice-of-life.md")),
    (EROTICA, include_str!("../genres/erotica.md")),
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Audience {
    Children,
    Teenagers,
    #[default]
    Adults,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Degree {
    Low,
    #[default]
    Middle,
    High,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Genre {
    pub main: String,
    pub more: Vec<String>,
    pub light: Degree,
    pub pace: Degree,
    pub detail: Degree,
    pub audience: Audience,
    #[serde(skip)]
    pub guides: BTreeMap<String, String>,
}

impl Audience {
    pub const ALL: [Self; 3] = [Self::Children, Self::Teenagers, Self::Adults];

    pub fn name(self) -> &'static str {
        match self {
            Self::Children => "children",
            Self::Teenagers => "teenagers",
            Self::Adults => "adults",
        }
    }
}

impl Degree {
    pub const ALL: [Self; 3] = [Self::Low, Self::Middle, Self::High];
}

fn key(name: &str) -> String {
    short(name, NAME).to_lowercase()
}

impl Genre {
    pub fn checked(mut self) -> Self {
        self.main = key(&self.main);
        self.more = self.more.iter().map(|name| key(name)).collect();
        self.more
            .retain(|name| !name.is_empty() && *name != self.main);
        self.more.dedup();
        self.more.truncate(MOST_MORE);
        self
    }

    pub fn names(&self) -> Vec<&str> {
        let all = std::iter::once(&self.main).chain(&self.more);
        all.map(String::as_str)
            .filter(|name| !name.is_empty())
            .collect()
    }

    pub fn is_for_adults(&self) -> bool {
        self.audience == Audience::Adults
    }

    pub fn guide(&self, name: &str) -> &str {
        if let Some(own) = self.guides.get(name) {
            return own;
        }
        let known = GUIDES.iter().find(|(known, _)| *known == name);
        known.map_or("", |(_, text)| text)
    }

    pub fn set_guide(&mut self, name: &str, text: &str) {
        let text = crate::words::cut(text, GUIDE);
        let is_first = GUIDES
            .iter()
            .any(|(own, first)| *own == name && *first == text);
        if is_first || text.trim().is_empty() {
            self.guides.remove(name);
        } else {
            self.guides.insert(key(name), text);
        }
    }

    fn holds(&self, word: &str) -> bool {
        self.names().iter().any(|name| name.contains(word))
    }

    pub fn sections(&self) -> Vec<Kind> {
        let mut kinds = vec![Kind::Place, Kind::Main, Kind::Side, Kind::Event];
        if self.holds("fantasy") || self.holds("fairy") {
            kinds.extend([Kind::Magic, Kind::Group, Kind::Language, Kind::History]);
        }
        if self.holds("crime") || self.holds("mystery") || self.holds("thriller") {
            kinds.extend([Kind::Promise, Kind::Thing, Kind::Minor]);
        }
        if self.holds("science") || self.holds("dystopia") {
            kinds.extend([Kind::Rule, Kind::Group, Kind::Thing]);
        }
        if self.holds("historical") {
            kinds.extend([Kind::History, Kind::Research, Kind::Group]);
        }
        kinds
    }

    pub fn outline(&self) -> &'static [&'static str] {
        if self.holds("roman") {
            &[
                "They meet",
                "What draws them, what stands between them",
                "They come closer",
                "The first real trust",
                "It breaks",
                "Each of them alone",
                "One of them takes the risk",
                "How they are together at the end",
            ]
        } else if self.holds("crime") || self.holds("mystery") {
            &[
                "The case",
                "Who could have done it: the suspects",
                "The first clues, one of them wrong",
                "Someone lies",
                "A second blow",
                "The clue everybody saw and nobody understood",
                "Who it was and why",
                "What remains",
            ]
        } else if self.holds("fantasy") || self.holds("adventure") {
            &[
                "The world as it was",
                "What breaks it open",
                "The way out of the door",
                "Friends, enemies, rules",
                "The price is named",
                "The great loss",
                "The last attempt",
                "The world as it is now",
            ]
        } else {
            &[
                "Beginning",
                "What changes",
                "What it costs",
                "The turn",
                "End",
            ]
        }
    }
}

impl Book {
    pub fn set_audience(&mut self, audience: Audience) {
        self.genre.audience = audience;
        self.is_adult &= audience == Audience::Adults;
    }

    pub fn set_adult(&mut self, is_adult: bool) {
        self.is_adult = is_adult && self.genre.is_for_adults();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_genre_has_a_guide_that_can_be_changed_for_one_book() {
        for (name, text) in GUIDES {
            assert!(
                text.len() > 400 && text.len() < 2500,
                "{name}: {}",
                text.len()
            );
        }
        let mut genre = Genre {
            main: " Horror ".into(),
            more: vec![
                "comedy".into(),
                "horror".into(),
                "crime".into(),
                "drama".into(),
            ],
            ..Genre::default()
        }
        .checked();
        assert_eq!(genre.names(), ["horror", "comedy", "crime"]);
        assert_eq!(genre.guide("horror"), GUIDES[9].1);
        genre.set_guide("horror", "Keep the lamp on.");
        assert_eq!(genre.guide("horror"), "Keep the lamp on.");
        genre.set_guide("horror", GUIDES[9].1);
        assert!(genre.guides.is_empty() && genre.guide("own").is_empty());
    }

    #[test]
    fn books_for_young_readers_never_become_adult() {
        let mut book = Book::new("a");
        book.set_adult(true);
        assert!(book.is_adult);
        book.set_audience(Audience::Teenagers);
        assert!(!book.is_adult);
        book.set_adult(true);
        assert!(!book.is_adult);
        book.set_audience(Audience::Adults);
        assert!(!book.is_adult);
    }

    #[test]
    fn a_genre_chooses_the_first_sections() {
        let of = |main: &str| Genre {
            main: main.into(),
            ..Genre::default()
        };
        assert!(of("dark fantasy").sections().contains(&Kind::Magic));
        assert!(!of("crime").sections().contains(&Kind::Magic));
        assert_eq!(of("crime").outline()[0], "The case");
        assert_eq!(of("romantic fantasy").outline()[0], "They meet");
    }
}
