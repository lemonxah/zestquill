use quill_book::Kind;
use quill_book::idea::Part;
use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum Sort {
    Person,
    Place,
    Group,
    Magic,
    Thing,
    History,
    Language,
    Rule,
    World,
    Main,
    Side,
    Point,
    Promise,
    #[default]
    Thought,
    Idea,
    About,
    Tone,
    Genre,
}

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum Slot {
    Pronoun,
    Age,
    #[default]
    What,
    Look,
    Speech,
    Wants,
    Hides,
    History,
    Arc,
    Tie,
    People,
    Beliefs,
    Customs,
    Leader,
    Rules,
    Cost,
    Limits,
    Users,
    Where,
    Power,
    Sounds,
    Words,
    When,
}

impl Sort {
    pub const ALL: [Self; 18] = [
        Self::Person,
        Self::Place,
        Self::Group,
        Self::Magic,
        Self::Thing,
        Self::History,
        Self::Language,
        Self::Rule,
        Self::World,
        Self::Main,
        Self::Side,
        Self::Point,
        Self::Promise,
        Self::Thought,
        Self::Idea,
        Self::About,
        Self::Tone,
        Self::Genre,
    ];
    pub const NAMED: [Self; 7] = [
        Self::Person,
        Self::Place,
        Self::Group,
        Self::Magic,
        Self::Thing,
        Self::History,
        Self::Language,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Person => "Characters",
            Self::Main => "Main lines",
            Self::Side => "Side lines",
            Self::Point => "Points of the storyline",
            Self::Thought => "Loose ideas",
            Self::Idea => Part::Idea.name(),
            Self::About => Part::About.name(),
            Self::Tone => Part::Tone.name(),
            Self::Genre => "Genre",
            _ => self.kind().map_or("", Kind::name),
        }
    }

    pub fn one(self) -> &'static str {
        match self {
            Self::Person => "Character",
            Self::Place => "Place",
            Self::Group => "People or group",
            Self::Magic => "Magic system",
            Self::Thing => "Thing",
            Self::History => "History or legend",
            Self::Language => "Language",
            Self::Rule => "Rule of the world",
            Self::World => "The world at large",
            Self::Main => "Main line",
            Self::Side => "Side line",
            Self::Point => "Point of the storyline",
            Self::Promise => "Promise or open question",
            Self::Thought => "Loose idea",
            Self::Idea | Self::About | Self::Tone | Self::Genre => self.name(),
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Self::Person => "person",
            Self::Place => "place",
            Self::Group => "group",
            Self::Magic => "magic",
            Self::Thing => "thing",
            Self::History => "history",
            Self::Language => "language",
            Self::Rule => "rule",
            Self::World => "world",
            Self::Main => "main line",
            Self::Side => "side line",
            Self::Point => "event",
            Self::Promise => "open question",
            Self::Thought => "idea",
            Self::Idea => "premise",
            Self::About => "theme",
            Self::Tone => "tone",
            Self::Genre => "genre",
        }
    }

    pub fn from_word(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|sort| sort.word() == word)
    }

    pub fn kind(self) -> Option<Kind> {
        Some(match self {
            Self::Place => Kind::Place,
            Self::Group => Kind::Group,
            Self::Magic => Kind::Magic,
            Self::Thing => Kind::Thing,
            Self::History => Kind::History,
            Self::Language => Kind::Language,
            Self::Rule => Kind::Rule,
            Self::World => Kind::World,
            Self::Main => Kind::Main,
            Self::Side => Kind::Side,
            Self::Promise => Kind::Promise,
            _ => return None,
        })
    }

    pub fn part(self) -> Option<Part> {
        match self {
            Self::Idea => Some(Part::Idea),
            Self::About => Some(Part::About),
            Self::Tone => Some(Part::Tone),
            _ => None,
        }
    }

    pub fn is_named(self) -> bool {
        self.slots().len() > 1 || matches!(self, Self::Rule | Self::World | Self::Main | Self::Side)
    }

    pub fn is_asked(self) -> bool {
        Self::NAMED.contains(&self)
    }

    pub fn is_single(self) -> bool {
        matches!(self, Self::Idea | Self::About | Self::Tone | Self::Genre)
    }

    pub fn slots(self) -> &'static [Slot] {
        match self {
            Self::Person => &[
                Slot::Pronoun,
                Slot::Age,
                Slot::What,
                Slot::Look,
                Slot::Speech,
                Slot::Wants,
                Slot::Hides,
                Slot::History,
                Slot::Arc,
                Slot::Tie,
            ],
            Self::Place => &[Slot::What, Slot::Where, Slot::Look, Slot::People],
            Self::Group => &[Slot::What, Slot::Beliefs, Slot::Customs, Slot::Leader],
            Self::Magic => &[
                Slot::What,
                Slot::Rules,
                Slot::Cost,
                Slot::Limits,
                Slot::Users,
            ],
            Self::Thing => &[Slot::What, Slot::Where, Slot::Power],
            Self::History => &[Slot::What, Slot::When],
            Self::Language => &[Slot::What, Slot::Sounds, Slot::Words],
            _ => &[Slot::What],
        }
    }

    pub fn slot(self, slot: Slot) -> Slot {
        if self.slots().contains(&slot) {
            slot
        } else {
            Slot::What
        }
    }

    pub fn asked(self) -> &'static [Slot] {
        match self {
            Self::Person => &[
                Slot::What,
                Slot::Age,
                Slot::Look,
                Slot::Speech,
                Slot::Wants,
                Slot::Hides,
                Slot::History,
                Slot::Arc,
                Slot::Tie,
            ],
            Self::Place => &[
                Slot::What,
                Slot::Where,
                Slot::Look,
                Slot::People,
                Slot::History,
            ],
            Self::Group => &[
                Slot::What,
                Slot::Beliefs,
                Slot::Customs,
                Slot::Leader,
                Slot::History,
            ],
            Self::Thing => &[
                Slot::What,
                Slot::Look,
                Slot::Where,
                Slot::Power,
                Slot::History,
            ],
            _ => self.slots(),
        }
    }
}

impl Slot {
    const ALL: [Self; 23] = [
        Self::Pronoun,
        Self::Age,
        Self::What,
        Self::Look,
        Self::Speech,
        Self::Wants,
        Self::Hides,
        Self::History,
        Self::Arc,
        Self::Tie,
        Self::People,
        Self::Beliefs,
        Self::Customs,
        Self::Leader,
        Self::Rules,
        Self::Cost,
        Self::Limits,
        Self::Users,
        Self::Where,
        Self::Power,
        Self::Sounds,
        Self::Words,
        Self::When,
    ];

    pub fn word(self) -> &'static str {
        match self {
            Self::Pronoun => "pronoun",
            Self::Age => "age",
            Self::What => "what",
            Self::Look => "looks",
            Self::Speech => "speaks",
            Self::Wants => "wants",
            Self::Hides => "hides",
            Self::History => "past",
            Self::Arc => "change",
            Self::Tie => "relation",
            Self::People => "people",
            Self::Beliefs => "believes",
            Self::Customs => "customs",
            Self::Leader => "leader",
            Self::Rules => "rule",
            Self::Cost => "cost",
            Self::Limits => "limit",
            Self::Users => "users",
            Self::Where => "where",
            Self::Power => "power",
            Self::Sounds => "sounds",
            Self::Words => "words",
            Self::When => "when",
        }
    }

    pub fn from_word(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|slot| slot.word() == word)
    }

    pub fn name(self, sort: Sort) -> &'static str {
        let place = match (sort, self) {
            (Sort::Magic, Self::Rules)
            | (Sort::Place | Sort::Thing, Self::Where)
            | (Sort::Group, Self::Beliefs)
            | (Sort::Language, Self::Sounds) => Some(0),
            (Sort::Magic, Self::Cost)
            | (Sort::Place, Self::Look)
            | (Sort::Group, Self::Customs)
            | (Sort::Thing, Self::Power)
            | (Sort::Language, Self::Words) => Some(1),
            (Sort::Magic, Self::Limits)
            | (Sort::Place, Self::People)
            | (Sort::Group, Self::Leader) => Some(2),
            (Sort::Magic, Self::Users) => Some(3),
            _ => None,
        };
        let known = place.and_then(|place| sort.kind()?.fields().get(place));
        known.copied().unwrap_or(match self {
            Self::Pronoun => "She, he or they",
            Self::Age => "Age",
            Self::What if sort == Sort::Person => "Who this is",
            Self::What if sort.is_named() => "In short",
            Self::Look => "Looks",
            Self::Speech => "Speaks",
            Self::Wants => "Wants",
            Self::Hides => "Hides",
            Self::History => "History",
            Self::Arc => "Way through the book",
            Self::Tie => "Relations",
            Self::When => "When",
            _ => "Text",
        })
    }

    pub fn is_one(self) -> bool {
        matches!(self, Self::Pronoun | Self::Age | Self::When)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn every_word_is_said_once_and_found_again() {
        let words: BTreeSet<&str> = Sort::ALL.iter().map(|sort| sort.word()).collect();
        assert_eq!(words.len(), Sort::ALL.len());
        for sort in Sort::ALL {
            assert_eq!(Sort::from_word(sort.word()), Some(sort));
            assert!(!sort.name().is_empty() && !sort.one().is_empty());
            assert!(sort.slots().contains(&Slot::What));
        }
        let words: BTreeSet<&str> = Slot::ALL.iter().map(|slot| slot.word()).collect();
        assert_eq!(words.len(), Slot::ALL.len());
    }

    #[test]
    fn the_boxes_have_the_names_of_the_pages() {
        for sort in Sort::ALL {
            let fields = sort.kind().map_or(&[][..], Kind::fields);
            let names = sort.slots().iter().map(|slot| slot.name(sort));
            let names: Vec<&str> = names.filter(|name| fields.contains(name)).collect();
            assert_eq!(names, fields, "{sort:?}");
        }
    }
}
