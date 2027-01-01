use super::check;
use super::found::{Fact, Filled, Found, roots};
use super::names::persons_in;
use super::sort::{Slot, Sort};
use super::text::Spot;
use quill_book::words::plain;
use std::collections::BTreeSet;

const MOST: usize = 12;

pub struct Pair {
    pub id: u32,
    pub slot: Slot,
    pub to: String,
    pub ways: [Fact; 2],
}

fn split(found: &mut Found, slot: Slot, to: &str, ways: &[Fact]) {
    for field in &mut found.fields {
        let before = field.facts.len();
        let is_all = slot.is_one() && field.slot == slot;
        field.facts.retain(|fact| !is_all && !ways.contains(fact));
        if before != field.facts.len() {
            field.text = field.joined();
        }
    }
    let is_own = |field: &&mut Filled| field.slot == slot && field.to == to;
    let own = match found.fields.iter_mut().find(is_own) {
        Some(own) => own,
        None => {
            found.fields.push(Filled {
                slot,
                to: to.to_owned(),
                ..Filled::default()
            });
            let last = found.fields.len() - 1;
            &mut found.fields[last]
        }
    };
    for way in ways {
        if !own.ways.contains(way) {
            own.ways.push(way.clone());
        }
    }
    found.fields.retain(|field| !field.is_empty());
}

fn values(facts: &[Fact], value: impl Fn(&Fact) -> Option<String>) -> Vec<Fact> {
    let mut known: Vec<(String, Fact)> = Vec::new();
    for fact in facts {
        let Some(value) = value(fact) else {
            continue;
        };
        if !known.iter().any(|(own, _)| *own == value) {
            known.push((value, fact.clone()));
        }
    }
    known.into_iter().map(|(_, fact)| fact).collect()
}

fn leaders(facts: &[Fact], all: &[Found], row: &dyn Fn(Spot) -> usize) -> Vec<Fact> {
    let named = facts.iter().map(|fact| (persons_in(&fact.text, all), fact));
    let named: Vec<(Vec<usize>, &Fact)> = named.filter(|(names, _)| !names.is_empty()).collect();
    let clash = named.iter().enumerate().find_map(|(at, (one, first))| {
        let other = named[at + 1..].iter().find(|(two, second)| {
            let is_shared = two.iter().any(|name| one.contains(name));
            !is_shared && row(first.spot) != row(second.spot)
        });
        other.map(|(_, second)| vec![(*first).clone(), (*second).clone()])
    });
    clash.unwrap_or_default()
}

pub fn find_plain(all: &mut [Found], row: &dyn Fn(Spot) -> usize) {
    let known = all.to_vec();
    for found in all {
        for slot in [Slot::Age, Slot::When, Slot::Leader] {
            let Some(field) = found.field(slot) else {
                continue;
            };
            let ways = match slot {
                Slot::Age => values(&field.facts, |fact| Some(fact.text.clone())),
                Slot::When => values(&field.facts, |fact| {
                    check::numbers(&plain(&fact.text))
                        .first()
                        .map(u16::to_string)
                }),
                _ => leaders(&field.facts, &known, row),
            };
            if ways.len() > 1 {
                split(found, slot, "", &ways);
            }
        }
        found.order();
    }
}

fn is_apart(one: &BTreeSet<String>, two: &BTreeSet<String>) -> bool {
    !one.is_empty() && !two.is_empty() && one.is_disjoint(two)
}

fn weight(found: &Found, one: &Fact, two: &Fact, all: &[Found]) -> Option<u8> {
    let names: BTreeSet<String> = found.names().flat_map(|name| roots(name)).collect();
    let words = |fact: &Fact| -> BTreeSet<String> {
        let own = roots(&fact.text).into_iter();
        own.filter(|word| !names.contains(word)).collect()
    };
    let numbers = |fact: &Fact| -> BTreeSet<String> {
        let all = check::numbers(&plain(&fact.text)).into_iter();
        all.map(|number| number.to_string()).collect()
    };
    let named = |fact: &Fact| -> BTreeSet<String> {
        let all = persons_in(&fact.text, all).into_iter();
        all.map(|place| place.to_string()).collect()
    };
    let is_denied = check::is_denial(&one.text) != check::is_denial(&two.text);
    let is_shared = !words(one).is_disjoint(&words(two));
    if !is_shared {
        return None;
    }
    if is_apart(&numbers(one), &numbers(two)) {
        Some(0)
    } else if is_apart(&named(one), &named(two)) {
        Some(1)
    } else if is_denied {
        Some(2)
    } else {
        (found.sort == Sort::History).then_some(3)
    }
}

pub fn pairs(all: &[Found], row: &dyn Fn(Spot) -> usize) -> Vec<Pair> {
    let mut pairs: Vec<(u8, Pair)> = Vec::new();
    for found in all {
        let is_asked = found.sort.is_asked() || matches!(found.sort, Sort::Rule | Sort::World);
        let fields = found.fields.iter().filter(|field| !field.slot.is_one());
        for field in fields.filter(|_| is_asked) {
            for (at, one) in field.facts.iter().enumerate() {
                let others = field.facts[at + 1..].iter();
                for two in others.filter(|two| row(two.spot) != row(one.spot)) {
                    if let Some(weight) = weight(found, one, two, all) {
                        let pair = Pair {
                            id: found.id,
                            slot: field.slot,
                            to: field.to.clone(),
                            ways: [one.clone(), two.clone()],
                        };
                        pairs.push((weight, pair));
                    }
                }
            }
        }
    }
    pairs.sort_by_key(|(weight, _)| *weight);
    let pairs = pairs.into_iter().map(|(_, pair)| pair);
    pairs.take(MOST).collect()
}

pub fn told(pairs: &[Pair], all: &[Found], said: &dyn Fn(Spot) -> String) -> Vec<String> {
    let told = pairs.iter().enumerate().map(|(place, pair)| {
        let found = all.iter().find(|found| found.id == pair.id);
        let name = found.map_or("", |found| &found.name);
        let [one, two] = pair.ways.each_ref().map(|way| said(way.spot));
        format!("{}. {name}\na: {one}\nb: {two}", place + 1)
    });
    told.collect()
}

pub fn take(all: &mut [Found], pair: &Pair) {
    if let Some(found) = all.iter_mut().find(|found| found.id == pair.id) {
        split(found, pair.slot, &pair.to, &pair.ways);
        found.order();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fact(text: &str, from: usize) -> Fact {
        let spot = Spot {
            source: 0,
            from,
            until: from + 1,
        };
        Fact {
            text: text.into(),
            spot,
        }
    }

    fn row(spot: Spot) -> usize {
        spot.from / 10
    }

    fn found(id: u32, sort: Sort, name: &str) -> Found {
        Found {
            id,
            ..Found::new(sort, name)
        }
    }

    #[test]
    fn two_ages_and_two_leaders_stay_a_question() {
        let mut rowan = found(1, Sort::Person, "Rowan");
        rowan.add(Slot::Age, "", fact("31", 1));
        rowan.add(Slot::Age, "", fact("26", 40));
        rowan.add(Slot::Age, "", fact("31", 60));
        let mut guard = found(2, Sort::Group, "The Guard");
        guard.add(Slot::Leader, "", fact("Rowan leads them", 5));
        guard.add(Slot::Leader, "", fact("led by Ysolde", 55));
        guard.add(Slot::Leader, "", fact("nobody likes them", 56));
        let mut all = vec![rowan, guard, found(3, Sort::Person, "Ysolde")];
        find_plain(&mut all, &row);
        let ages = &all[0].field(Slot::Age).unwrap();
        assert_eq!((ages.text.as_str(), ages.ways.len()), ("", 2));
        let leader = &all[1].field(Slot::Leader).unwrap();
        assert_eq!(leader.text, "Nobody likes them.");
        assert_eq!(leader.ways.len(), 2);
    }

    #[test]
    fn only_sentences_that_can_clash_are_asked_about() {
        let mut wall = found(1, Sort::Place, "The wall");
        for (text, from) in [
            ("The wall has twelve towers", 1),
            ("Its towers are empty", 30),
            ("There are nine towers on the wall", 60),
            ("It smells of salt", 90),
            ("The wall has no gate", 120),
            ("A gate of iron", 121),
        ] {
            wall.add(Slot::What, "", fact(text, from));
        }
        let mut all = vec![wall];
        let pairs = pairs(&all, &row);
        assert_eq!(pairs.len(), 1);
        let said = |spot: Spot| spot.from.to_string();
        assert_eq!(told(&pairs, &all, &said), ["1. The wall\na: 1\nb: 60"]);
        take(&mut all, &pairs[0]);
        let what = all[0].field(Slot::What).unwrap();
        assert_eq!(what.ways.len(), 2);
        assert!(what.text.starts_with("Its towers are empty."));
    }
}
