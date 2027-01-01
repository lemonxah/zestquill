use crate::files::{Loose, More};
use crate::words::{cut, has_words, plain, short};
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
use std::ops::Range;

const MOST_CAST: usize = 400;
const MOST_ALL: usize = 5000;
const FIELD: usize = 20_000;
const LINE: usize = 4000;
const NAME: usize = 120;
pub const UNNAMED: &str = "New character";
const NO_NAMES: [&str; 13] = [
    "the",
    "new",
    "old",
    "young",
    "little",
    "big",
    "small",
    "good",
    "poor",
    "dear",
    "great",
    "character",
    "person",
];
const PLACE: usize = 120;
const MOST_NAMES: usize = 60;
const MOST_RELATIONS: usize = 1000;
const MOST_STEPS: usize = 400;
const SHADES: u8 = 12;
const OLDEST: u16 = 9999;
const PAGE: usize = 2_000_000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Owner {
    Writer,
    Mate,
    #[default]
    Shared,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Pronoun {
    She,
    He,
    They,
    #[default]
    Unknown,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tone {
    pub pitch: i8,
    pub pace: i8,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Step {
    pub from: u32,
    pub text: String,
    #[serde(flatten)]
    pub more: Loose,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Relation {
    pub to: String,
    pub text: String,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub is_found: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub steps: Vec<Step>,
    #[serde(flatten)]
    pub more: Loose,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Card {
    pub name: String,
    pub others: Vec<String>,
    pub owner: Owner,
    pub pronoun: Pronoun,
    pub age: Option<u16>,
    pub who: String,
    pub look: String,
    pub speech: String,
    pub sample: String,
    pub wants: String,
    pub hides: String,
    pub stands: String,
    pub knows: String,
    pub history: String,
    pub arc: String,
    pub relations: Vec<Relation>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub steps: Vec<Step>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub refused: Vec<String>,
    pub seen: Option<u32>,
    pub place: String,
    pub voice: String,
    pub tone: Tone,
    pub is_here: bool,
    pub is_filled: bool,
    pub is_open: bool,
    pub is_pinned: bool,
    pub is_new: bool,
    pub shade: u8,
    pub last: usize,
    pub pictures: Vec<String>,
    pub is_local: bool,
    pub is_kept: bool,
    #[serde(skip)]
    pub page: String,
    #[serde(skip)]
    pub more: More,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Field {
    Name,
    Age,
    Who,
    Look,
    Speech,
    Wants,
    Hides,
    Stands,
    Knows,
    History,
    Arc,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Stage {
    pub place: String,
    pub cast: Vec<Card>,
}

fn names(name: &str) -> Vec<String> {
    let words = plain(name);
    let is_long = |word: &&String| word.chars().count() >= 3 && !NO_NAMES.contains(&word.as_str());
    let long: Vec<String> = words.iter().filter(is_long).cloned().collect();
    let is_plain = !name.contains(char::is_uppercase);
    if is_plain || long.is_empty() {
        return vec![words.join(" ")];
    }
    long
}

fn distance(one: &str, two: &str) -> usize {
    let two: Vec<char> = two.chars().collect();
    let mut row: Vec<usize> = (0..=two.len()).collect();
    for (at, letter) in one.chars().enumerate() {
        let mut before = std::mem::replace(&mut row[0], at + 1);
        for (place, other) in two.iter().enumerate() {
            let cost = before + usize::from(letter != *other);
            before = row[place + 1];
            row[place + 1] = cost.min(before + 1).min(row[place] + 1);
        }
    }
    row[two.len()]
}

fn is_same_name(one: &str, two: &str) -> bool {
    let is_proper = |name: &str| name.starts_with(char::is_uppercase);
    let (is_one, is_two) = (is_proper(one), is_proper(two));
    let (one, two) = (plain(one).join(" "), plain(two).join(" "));
    let (short, long) = if one.len() < two.len() {
        (&one, &two)
    } else {
        (&two, &one)
    };
    let is_nick = short.chars().count() >= 3 && long.starts_with(short.as_str());
    let allowed = long.chars().count() / 5;
    is_one && is_two && !long.contains(' ') && (is_nick || distance(&one, &two) <= allowed)
}

impl Pronoun {
    pub const ALL: [(&str, Self); 3] = [("she", Self::She), ("he", Self::He), ("they", Self::They)];

    pub fn word(self) -> &'static str {
        let known = Self::ALL.iter().find(|(_, own)| *own == self);
        known.map_or("they", |(word, _)| word)
    }

    pub fn own(self) -> &'static str {
        match self {
            Self::She => "herself",
            Self::He => "himself",
            Self::They | Self::Unknown => "themselves",
        }
    }
}

impl Field {
    pub const ALL: [Self; 11] = [
        Self::Name,
        Self::Age,
        Self::Who,
        Self::Look,
        Self::Speech,
        Self::Wants,
        Self::Hides,
        Self::Stands,
        Self::Knows,
        Self::History,
        Self::Arc,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Name => "Name",
            Self::Age => "Age",
            Self::Who => "Who",
            Self::Look => "Look",
            Self::Speech => "Speech",
            Self::Wants => "Wants",
            Self::Hides => "Hides",
            Self::Stands => "Stands",
            Self::Knows => "Knows",
            Self::History => "History",
            Self::Arc => "Way through the book",
        }
    }
}

impl Card {
    pub fn new(name: &str, owner: Owner) -> Self {
        Self {
            name: short(name, NAME),
            owner,
            is_here: true,
            ..Self::default()
        }
    }

    pub fn field(&self, field: Field) -> String {
        match field {
            Field::Name => self.name.clone(),
            Field::Age => self.age.map(|age| age.to_string()).unwrap_or_default(),
            Field::Who => self.who.clone(),
            Field::Look => self.look.clone(),
            Field::Speech => self.speech.clone(),
            Field::Wants => self.wants.clone(),
            Field::Hides => self.hides.clone(),
            Field::Stands => self.stands.clone(),
            Field::Knows => self.knows.clone(),
            Field::History => self.history.clone(),
            Field::Arc => self.arc.clone(),
        }
    }

    pub fn set(&mut self, field: Field, text: &str) {
        let long = cut(text.trim(), FIELD);
        match field {
            Field::Name if !long.is_empty() => self.name = short(text, NAME),
            Field::Name => {}
            Field::Age => {
                let digits: String = text.chars().filter(char::is_ascii_digit).collect();
                self.age = digits.parse().ok().filter(|age| *age <= OLDEST);
            }
            Field::Who => self.who = long,
            Field::Look => self.look = long,
            Field::Speech => self.speech = long,
            Field::Wants => self.wants = long,
            Field::Hides => self.hides = long,
            Field::Stands => self.stands = long,
            Field::Knows => self.knows = long,
            Field::History => self.history = long,
            Field::Arc => self.arc = long,
        }
    }

    pub fn checked(mut self) -> Self {
        for field in Field::ALL {
            let text = self.field(field);
            self.set(field, &text);
        }
        self.sample = short(&self.sample, LINE);
        self.place = short(&self.place, LINE);
        self.voice = short(&self.voice, NAME);
        self.shade %= SHADES;
        self.relations.truncate(MOST_RELATIONS);
        for relation in &mut self.relations {
            relation.to = short(&relation.to, NAME);
            relation.text = cut(relation.text.trim(), LINE);
            relation.steps.truncate(MOST_STEPS);
        }
        self.steps.truncate(MOST_STEPS);
        self.refused.truncate(MOST_STEPS);
        self.pictures.truncate(MOST_NAMES);
        self.page = cut(&self.page, PAGE);
        self.others.truncate(MOST_NAMES);
        self.others
            .iter_mut()
            .for_each(|name| *name = short(name, NAME));
        self.tone = Tone {
            pitch: self.tone.pitch.clamp(-6, 6),
            pace: self.tone.pace.clamp(-3, 3),
        };
        self
    }

    pub fn named_at(&self, words: &[String]) -> Option<Range<usize>> {
        let bare = |word: &String| word.strip_suffix("'s").unwrap_or(word).to_owned();
        let words: Vec<String> = words.iter().map(bare).collect();
        let places = self.names().into_iter().filter_map(|name| {
            let own = plain(&name);
            let mut parts = words.windows(own.len().max(1));
            let at = parts.position(|part| part == own)?;
            Some(at..at + own.len())
        });
        places.min_by_key(|place| (place.start, Reverse(place.end)))
    }

    pub fn first_at(&self, words: &[String]) -> Option<usize> {
        self.named_at(words).map(|place| place.start)
    }

    pub fn is_named(&self, words: &[String]) -> bool {
        self.first_at(words).is_some()
    }

    pub fn names(&self) -> Vec<String> {
        let all = std::iter::once(&self.name).chain(&self.others);
        all.flat_map(|name| names(name)).collect()
    }

    pub fn is_unnamed(&self) -> bool {
        let rest = self.name.strip_prefix(UNNAMED).map(str::trim);
        let is_number = |rest: &str| rest.chars().all(|letter| letter.is_ascii_digit());
        self.others.is_empty() && rest.is_some_and(is_number)
    }

    fn is_called(&self, words: &[String]) -> bool {
        let mut all = std::iter::once(&self.name).chain(&self.others);
        all.any(|name| plain(name) == words)
    }

    fn is_like(&self, name: &str) -> bool {
        let mut all = std::iter::once(&self.name).chain(&self.others);
        all.any(|known| is_same_name(known, name))
    }
}

impl Stage {
    pub fn checked(mut self) -> Self {
        self.place = short(&self.place, PLACE);
        self.cast = self.cast.into_iter().map(Card::checked).collect();
        self.cast.retain(|card| !card.name.is_empty());
        let mut has_own = false;
        for card in &mut self.cast {
            if card.owner == Owner::Mate && std::mem::replace(&mut has_own, true) {
                card.owner = Owner::Shared;
            }
        }
        self.keep_few();
        self
    }

    fn keep_few(&mut self) {
        while self.cast.len() > MOST_CAST {
            let cast = self.cast.iter().enumerate();
            let away = cast.filter(|(_, card)| {
                !card.is_here && !card.is_kept && !card.is_pinned && card.owner == Owner::Shared
            });
            let oldest = away.min_by_key(|(_, card)| card.last);
            let Some((place, _)) = oldest else {
                break;
            };
            self.cast.remove(place);
        }
        self.cast.truncate(MOST_ALL);
    }

    pub fn card(&self, name: &str) -> Option<&Card> {
        let words = plain(name);
        let is_same = |card: &&Card| card.is_called(&words);
        self.cast.iter().find(is_same).or_else(|| {
            let is_known = |card: &&Card| {
                let own = plain(&card.name);
                has_words(&own, &words) || has_words(&words, &own)
            };
            let mut known = self.cast.iter().filter(is_known);
            known.next().filter(|_| known.next().is_none())
        })
    }

    pub fn card_mut(&mut self, name: &str) -> Option<&mut Card> {
        let name = self.card(name)?.name.clone();
        self.cast.iter_mut().find(|card| card.name == name)
    }

    pub fn of(&self, owner: Owner) -> impl Iterator<Item = &Card> {
        self.cast.iter().filter(move |card| card.owner == owner)
    }

    pub fn own(&self) -> Option<&Card> {
        self.of(Owner::Mate).next()
    }

    pub fn here(&self) -> impl Iterator<Item = &Card> {
        self.cast.iter().filter(|card| card.is_here)
    }

    pub fn give(&mut self, name: &str, owner: Owner) {
        let Some(name) = self.card(name).map(|card| card.name.clone()) else {
            return;
        };
        for card in &mut self.cast {
            if card.name == name {
                card.owner = owner;
            } else if owner == Owner::Mate && card.owner == Owner::Mate {
                card.owner = Owner::Shared;
            }
        }
    }

    pub fn like(&self, name: &str) -> Option<&Card> {
        let mut like = self.cast.iter().filter(|card| card.is_like(name));
        self.card(name)
            .or_else(|| like.next().filter(|_| like.next().is_none()))
    }

    pub fn call(&mut self, name: &str, new: &str) {
        let is_free = self.card(new).is_none_or(|known| known.name == name);
        if let Some(card) = self.card_mut(name).filter(|_| is_free) {
            let old = std::mem::replace(&mut card.name, short(new, NAME));
            if old != card.name && !card.others.contains(&old) {
                card.others.push(old);
            }
            card.others.truncate(MOST_NAMES);
        }
    }

    pub fn join(&mut self, name: &str, other: &str) {
        let other = self
            .cast
            .iter()
            .position(|card| card.name == other && card.name != name);
        let Some(other) = other.map(|place| self.cast.remove(place)) else {
            return;
        };
        let Some(card) = self.card_mut(name) else {
            self.cast.push(other);
            return;
        };
        for field in Field::ALL.into_iter().skip(1) {
            if card.field(field).is_empty() {
                card.set(field, &other.field(field));
            }
        }
        card.others.push(other.name);
        card.others.extend(other.others);
        card.others.truncate(MOST_NAMES);
        card.is_here |= other.is_here;
        card.last = card.last.max(other.last);
        if card.voice.is_empty() {
            card.voice = other.voice;
        }
        if card.pronoun == Pronoun::Unknown {
            card.pronoun = other.pronoun;
        }
    }

    pub fn free_shade(&self) -> u8 {
        let used = |shade: u8| self.cast.iter().filter(|card| card.shade == shade).count();
        (0..SHADES).min_by_key(|shade| used(*shade)).unwrap_or(0)
    }

    pub fn add(&mut self, card: Card) {
        if self.card(&card.name).is_none() && !card.name.is_empty() {
            let shade = self.free_shade();
            self.cast.push(Card { shade, ..card });
            self.keep_few();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::samples::book;

    #[test]
    fn a_name_is_found_in_all_its_forms() {
        let mut stage = book().stage;
        stage.add(Card::new("Captain Rook", Owner::Shared));
        stage.add(Card::new("the old woman", Owner::Shared));
        assert_eq!(stage.card("rook").unwrap().name, "Captain Rook");
        assert_eq!(stage.card("Mara the innkeeper").unwrap().name, "Mara");
        assert!(stage.card("Ma").is_none() && stage.card("").is_none());
        let is_named = |name: &str, text: &str| stage.card(name).unwrap().is_named(&plain(text));
        assert!(is_named("Captain Rook", "She looks at Rook's hat"));
        assert!(is_named("the old woman", "Then the old woman nods."));
        assert!(!is_named("the old woman", "A woman nods."));
        assert!(!is_named("Mara", "The marathon is long."));
    }

    #[test]
    fn other_spellings_and_nicknames_are_the_same_person() {
        let stage = book().stage;
        let is = |name: &str| stage.like(name).map(|card| card.name.as_str());
        assert_eq!(
            (is("Tobi"), is("Tobyn"), is("tobin")),
            (Some("Tobin"), Some("Tobin"), Some("Tobin"))
        );
        assert_eq!(
            (is("Rook"), is("Mark"), is("Jeb"), is("the old man")),
            (None, None, None, None)
        );
    }

    #[test]
    fn a_person_gets_a_name_later_and_two_cards_become_one() {
        let mut book = book();
        book.stage.add(Card {
            voice: "own".into(),
            ..Card::new("the old man", Owner::Shared)
        });
        book.stage.call("the old man", "Corvin");
        let card = book.stage.card("the old man").unwrap();
        assert_eq!(card.name, "Corvin");
        assert!(card.is_named(&plain("Then the old man's hat falls.")));
        assert!(card.is_named(&plain("Corvin laughs.")));
        book.stage.call("Corvin", "Mara");
        assert_eq!(book.stage.card("the old man").unwrap().name, "Corvin");
        book.stage.join("Tobin", "Corvin");
        assert_eq!(book.stage.cast.len(), 3);
        let card = book.stage.card("Corvin").unwrap();
        assert_eq!((card.name.as_str(), card.voice.as_str()), ("Tobin", "own"));
        assert_eq!(card.who, "a drunk soldier");
        book.stage.join("Tobin", "Tobin");
        book.stage.join("Nobody", "Mara");
        assert_eq!(book.stage.cast.len(), 3);
    }

    #[test]
    fn there_is_one_character_of_her_own() {
        let mut stage = book().stage;
        stage.give("tobin", Owner::Mate);
        assert_eq!(stage.own().unwrap().name, "Tobin");
        assert_eq!(stage.card("Mara").unwrap().owner, Owner::Shared);
        stage.cast[0].owner = Owner::Mate;
        let stage = stage.checked();
        assert_eq!(stage.of(Owner::Mate).count(), 1);
    }

    #[test]
    fn every_person_gets_an_own_colour() {
        let mut stage = Stage::default();
        for count in 0..13 {
            stage.add(Card::new(&format!("P{count}"), Owner::Shared));
        }
        let shades: Vec<u8> = stage.cast.iter().map(|card| card.shade).collect();
        assert_eq!(shades[..12], [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]);
        assert_eq!(shades[12], 0);
    }
}
