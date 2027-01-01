use super::sort::{Slot, Sort};
use super::text::Spot;
use quill_book::words::{capital, is_ended, plain};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Fact {
    pub text: String,
    pub spot: Spot,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Pick {
    #[default]
    Open,
    One(usize),
    All,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Choice {
    #[default]
    Book,
    Text,
    Both,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Filled {
    pub slot: Slot,
    pub to: String,
    pub text: String,
    pub facts: Vec<Fact>,
    pub ways: Vec<Fact>,
    pub pick: Pick,
    pub choice: Choice,
    pub is_out: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Found {
    pub id: u32,
    pub sort: Sort,
    pub name: String,
    pub others: Vec<String>,
    pub fields: Vec<Filled>,
    pub spots: Vec<Spot>,
    pub is_out: bool,
}

pub fn roots(text: &str) -> BTreeSet<String> {
    let words = plain(text).into_iter();
    let words = words.filter(|word| word.chars().count() > 3 || word.parse::<u32>().is_ok());
    words
        .map(|word| quill_book::words::root(&word).to_owned())
        .collect()
}

fn is_inside(one: &str, two: &str) -> bool {
    let (one, two) = (roots(one), roots(two));
    !one.is_empty() && one.is_subset(&two)
}

fn sentence(text: &str) -> String {
    let text = capital(text.trim().trim_end_matches([',', ';', ':']));
    if is_ended(&text) { text } else { text + "." }
}

impl Filled {
    pub fn joined(&self) -> String {
        if self.slot.is_one() {
            let first = self.facts.first();
            return first.map_or_else(String::new, |fact| fact.text.clone());
        }
        let mut facts: Vec<&Fact> = self.facts.iter().collect();
        facts.sort_by_key(|fact| fact.spot);
        let mut kept: Vec<&Fact> = Vec::new();
        for fact in facts {
            if kept.iter().any(|own| is_inside(&fact.text, &own.text)) {
                continue;
            }
            kept.retain(|own| !is_inside(&own.text, &fact.text));
            kept.push(fact);
        }
        let texts: Vec<String> = kept.iter().map(|fact| sentence(&fact.text)).collect();
        texts.join(" ")
    }

    pub fn choose(&mut self, pick: Pick) {
        let is_plain = self.text == self.joined();
        let chosen: Vec<Fact> = match pick {
            Pick::Open => Vec::new(),
            Pick::One(place) => self.ways.get(place).into_iter().cloned().collect(),
            Pick::All => self.ways.clone(),
        };
        let said = |facts: &[Fact]| -> Vec<String> {
            facts.iter().map(|fact| sentence(&fact.text)).collect()
        };
        let (old, new) = (said(&self.ways), said(&chosen).join(" "));
        self.facts.retain(|fact| !self.ways.contains(fact));
        self.facts.extend(chosen);
        self.pick = pick;
        if is_plain || self.slot.is_one() {
            self.text = self.joined();
            return;
        }
        let text = self.text.clone();
        let text = old.iter().fold(text, |text, own| text.replace(own, ""));
        self.text = [text.trim(), &new].join(" ").trim().to_owned();
    }

    pub fn is_picked(&self, pick: Pick) -> bool {
        match pick {
            Pick::Open => self.is_open(),
            Pick::One(place) if self.slot.is_one() => {
                let way = self.ways.get(place);
                way.is_some_and(|way| way.text == self.text)
            }
            own => self.pick == own,
        }
    }

    pub fn is_open(&self) -> bool {
        let is_told = self.slot.is_one() && !self.text.is_empty();
        !self.ways.is_empty() && self.pick == Pick::Open && !is_told
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty() && self.ways.is_empty()
    }
}

impl Found {
    pub fn new(sort: Sort, name: &str) -> Self {
        Self {
            sort,
            name: name.to_owned(),
            ..Self::default()
        }
    }

    pub fn field(&self, slot: Slot) -> Option<&Filled> {
        self.fields.iter().find(|field| field.slot == slot)
    }

    pub fn text(&self, slot: Slot) -> &str {
        self.field(slot).map_or("", |field| &field.text)
    }

    pub fn add(&mut self, slot: Slot, to: &str, fact: Fact) {
        let is_own = |field: &&mut Filled| field.slot == slot && field.to == to;
        let own = match self.fields.iter_mut().find(is_own) {
            Some(own) => own,
            None => {
                self.fields.push(Filled {
                    slot,
                    to: to.to_owned(),
                    ..Filled::default()
                });
                let last = self.fields.len() - 1;
                &mut self.fields[last]
            }
        };
        if !own.facts.contains(&fact) {
            own.facts.push(fact);
        }
        own.text = own.joined();
    }

    pub fn names(&self) -> impl Iterator<Item = &String> {
        std::iter::once(&self.name).chain(&self.others)
    }

    pub fn spots(&self) -> impl Iterator<Item = Spot> {
        let facts = self.fields.iter().flat_map(|field| &field.facts);
        facts
            .map(|fact| fact.spot)
            .chain(self.spots.iter().copied())
    }

    pub fn first(&self) -> Option<Spot> {
        self.spots().min()
    }

    pub fn title(&self) -> &str {
        if self.name.is_empty() {
            self.text(Slot::What)
        } else {
            &self.name
        }
    }

    pub fn has_doubts(&self) -> bool {
        self.fields.iter().any(Filled::is_open)
    }

    pub fn order(&mut self) {
        let slots = self.sort.slots();
        let place = |field: &Filled| slots.iter().position(|slot| *slot == field.slot);
        self.fields.sort_by_key(place);
    }

    pub fn turn(&mut self, sort: Sort) {
        self.sort = sort;
        let fields = std::mem::take(&mut self.fields);
        for field in fields {
            self.take(field);
        }
        self.order();
    }

    pub fn move_field(&mut self, place: usize, slot: Slot) {
        if place < self.fields.len() && self.sort.slots().contains(&slot) {
            let mut field = self.fields.remove(place);
            (field.slot, field.to) = (slot, String::new());
            self.take(field);
            self.order();
        }
    }

    fn take(&mut self, mut field: Filled) {
        let slot = self.sort.slot(field.slot);
        if slot != field.slot {
            if field.slot == Slot::Pronoun {
                return;
            }
            if field.slot.is_one() && !field.text.is_empty() {
                field.text = format!("{}: {}.", field.slot.name(self.sort), field.text);
            }
            (field.slot, field.to) = (slot, String::new());
        }
        let is_own = |own: &&mut Filled| own.slot == field.slot && own.to == field.to;
        let Some(own) = self.fields.iter_mut().find(is_own) else {
            self.fields.push(field);
            return;
        };
        let is_plain = own.text == own.joined() && field.text == field.joined();
        if is_plain {
            own.facts.append(&mut field.facts);
            own.text = own.joined();
        } else if own.text.is_empty() {
            own.text = field.text;
        } else if !own.slot.is_one() && !is_inside(&field.text, &own.text) {
            own.text = [own.text.as_str(), &field.text].join(" ").trim().to_owned();
        }
        for way in field.ways {
            if !own.ways.contains(&way) {
                own.ways.push(way);
            }
        }
        own.facts.extend(field.facts);
    }

    pub fn join(&mut self, other: Self) {
        for name in other.names() {
            let is_known = self
                .names()
                .any(|own| own.to_lowercase() == name.to_lowercase());
            if !is_known && !name.is_empty() {
                self.others.push(name.clone());
            }
        }
        for field in other.fields {
            self.take(field);
        }
        self.spots.extend(other.spots);
        self.spots.sort_unstable();
        self.spots.dedup();
        self.order();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fact(text: &str, from: usize) -> Fact {
        Fact {
            text: text.into(),
            spot: Spot {
                source: 0,
                from,
                until: from + 1,
            },
        }
    }

    #[test]
    fn facts_become_the_text_of_a_field() {
        let mut ilse = Found::new(Sort::Person, "Ilse");
        ilse.add(Slot::Look, "", fact("black fingers", 9));
        ilse.add(Slot::Look, "", fact("thin and long-armed", 2));
        ilse.add(Slot::Look, "", fact("long-armed", 12));
        assert_eq!(ilse.text(Slot::Look), "Thin and long-armed. Black fingers.");
        ilse.add(Slot::Look, "", fact("black fingers, always inky", 14));
        assert_eq!(
            ilse.text(Slot::Look),
            "Thin and long-armed. Black fingers, always inky."
        );
        assert_eq!(ilse.first().unwrap().from, 2);
    }

    #[test]
    fn another_kind_takes_what_fits_and_keeps_the_rest_as_text() {
        let mut hall = Found::new(Sort::Person, "The Hall");
        hall.add(Slot::What, "", fact("a school", 1));
        hall.add(Slot::Wants, "", fact("every map sealed", 2));
        hall.add(Slot::Tie, "Ilse", fact("taught her", 3));
        hall.turn(Sort::Group);
        assert_eq!(hall.fields.len(), 1);
        assert_eq!(
            hall.text(Slot::What),
            "A school. Every map sealed. Taught her."
        );
        assert_eq!(hall.fields[0].facts.len(), 3);
    }

    #[test]
    fn a_field_moves_to_another_box_of_the_page() {
        let mut ilse = Found::new(Sort::Person, "Ilse");
        ilse.add(Slot::What, "", fact("draws maps", 1));
        ilse.add(Slot::Look, "", fact("black fingers", 2));
        ilse.move_field(1, Slot::What);
        assert_eq!(ilse.fields.len(), 1);
        assert_eq!(ilse.text(Slot::What), "Draws maps. Black fingers.");
        ilse.move_field(0, Slot::Cost);
        assert_eq!(ilse.fields[0].slot, Slot::What);
        ilse.move_field(0, Slot::Look);
        assert_eq!(ilse.fields[0].slot, Slot::Look);
    }

    #[test]
    fn two_entries_become_one() {
        let mut one = Found::new(Sort::Person, "Queen Isolde");
        one.add(Slot::Age, "", fact("40", 1));
        let mut two = Found::new(Sort::Person, "Isolde");
        two.others.push("the queen".into());
        two.add(Slot::Look, "", fact("grey hair", 3));
        two.add(Slot::What, "", fact("rules the north", 4));
        one.join(two);
        assert_eq!(one.others, ["Isolde", "the queen"]);
        let slots: Vec<Slot> = one.fields.iter().map(|field| field.slot).collect();
        assert_eq!(slots, [Slot::Age, Slot::What, Slot::Look]);
    }

    #[test]
    fn a_choice_gets_into_the_text_and_out_again() {
        let mut look = Filled {
            slot: Slot::Look,
            text: "Thin.".into(),
            facts: vec![fact("thin", 1)],
            ways: vec![fact("brown eyes", 20), fact("grey eyes", 40)],
            ..Filled::default()
        };
        assert!(look.is_open() && look.is_picked(Pick::Open));
        look.choose(Pick::One(1));
        assert_eq!(
            (look.text.as_str(), look.facts.len()),
            ("Thin. Grey eyes.", 2)
        );
        assert!(look.is_picked(Pick::One(1)) && !look.is_open());
        look.text = "Very thin. Grey eyes.".into();
        look.choose(Pick::All);
        assert_eq!(look.text, "Very thin. Brown eyes. Grey eyes.");
        look.choose(Pick::Open);
        assert_eq!((look.text.as_str(), look.facts.len()), ("Very thin.", 1));
        let mut age = Filled {
            slot: Slot::Age,
            ways: vec![fact("34", 1), fact("31", 9)],
            ..Filled::default()
        };
        age.choose(Pick::One(0));
        assert_eq!(age.text, "34");
        age.text = "31".into();
        assert!(age.is_picked(Pick::One(1)) && !age.is_picked(Pick::One(0)));
        age.choose(Pick::Open);
        assert!(age.text.is_empty() && age.is_open());
        age.text = "40".into();
        assert!(!age.is_open());
    }

    #[test]
    fn an_age_says_what_it_is_on_another_page() {
        let mut bell = Found::new(Sort::Person, "Bell");
        bell.add(Slot::Pronoun, "", fact("she", 1));
        bell.add(Slot::Age, "", fact("34", 9));
        bell.add(Slot::What, "", fact("rings at noon", 20));
        bell.turn(Sort::Thing);
        assert_eq!(bell.text(Slot::What), "Age: 34. Rings at noon.");
    }
}
