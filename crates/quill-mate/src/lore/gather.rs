use super::check;
use super::cues;
use super::dates;
use super::found::{Fact, Found};
use super::names::{self, Known};
use super::sort::{Slot, Sort};
use super::text::{Part, Spot, told};
use quill_book::Pronoun;
use quill_book::words::{capital, count as count_words, plain, short};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

const LONG: usize = 45;
const TITLE: usize = 8;
const NEAR: usize = 2;
const MOST_PAIRS: usize = 60;
const TIE: usize = 10;
pub const SURE: usize = 3;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Pair {
    pub one: u32,
    pub two: u32,
    pub spots: Vec<Spot>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Gathered {
    pub found: Vec<Found>,
    pub pairs: Vec<Pair>,
    votes: BTreeMap<u32, Vec<Sort>>,
    next: u32,
}

pub struct Page<'a> {
    pub part: &'a Part,
    pub text: &'a str,
}

pub fn word(cells: &[Value], place: usize) -> String {
    told(cells.get(place).and_then(Value::as_str).unwrap_or_default())
}

pub fn number(cells: &[Value], place: usize) -> usize {
    let number = cells.get(place).and_then(Value::as_u64);
    number
        .and_then(|number| usize::try_from(number).ok())
        .unwrap_or(0)
}

pub fn title(text: &str) -> String {
    let first = text.split([',', ';', ':', '\u{2014}']).next();
    let first = first.unwrap_or_default().trim_end_matches(['.', '!']);
    let words: Vec<&str> = first.split_whitespace().take(TITLE).collect();
    capital(&words.join(" "))
}

impl Page<'_> {
    pub fn sentences(&self) -> Vec<String> {
        let all = self.part.sentences();
        all.map(|at| told(&self.text[at.clone()])).collect()
    }

    pub fn said(&self, spot: Spot) -> String {
        told(self.text.get(spot.from..spot.until).unwrap_or_default())
    }

    fn place_of(&self, name: &str) -> Option<usize> {
        let mut sentences = self.part.sentences();
        sentences.position(|at| names::stands_in(name, &plain(&self.text[at.clone()])))
    }

    fn is_apart(&self, one: &str, two: &str) -> bool {
        let mut sentences = self.part.sentences();
        sentences.any(|at| names::are_apart(one, two, &plain(&self.text[at.clone()])))
    }

    fn near(&self, one: &str, two: &str) -> Option<Vec<Spot>> {
        let places = |name: &str| -> Vec<usize> {
            let sentences = self.part.sentences().enumerate();
            let own = sentences
                .filter(|(_, at)| names::stands_in(name, &plain(&self.text[(*at).clone()])));
            own.map(|(place, _)| place).collect()
        };
        let (one, two) = (places(one), places(two));
        let pairs = one
            .iter()
            .flat_map(|one| two.iter().map(move |two| (*one, *two)));
        let (one, two) = pairs.min_by_key(|(one, two)| one.abs_diff(*two))?;
        let range = one.min(two)..=one.max(two);
        let spots = range.filter_map(|place| self.part.spot(place + 1));
        (one.abs_diff(two) <= NEAR).then(|| spots.collect())
    }
}

impl Gathered {
    pub fn get(&self, id: u32) -> Option<&Found> {
        self.found.iter().find(|found| found.id == id)
    }

    pub fn get_mut(&mut self, id: u32) -> Option<&mut Found> {
        self.found.iter_mut().find(|found| found.id == id)
    }

    pub fn known_as(&self, name: &str) -> Option<u32> {
        let own = |found: &&Found| found.names().any(|own| names::is_same(own, name));
        self.found.iter().find(own).map(|found| found.id)
    }

    pub fn vote(&mut self, id: u32, sort: Sort, count: usize) {
        let own = self.votes.entry(id).or_default();
        own.extend(std::iter::repeat_n(sort, count));
    }

    pub fn call(&mut self, id: u32, names: Vec<String>) {
        if let Some(found) = self.get_mut(id) {
            for name in names {
                if !found.names().any(|own| names::is_same(own, &name)) {
                    found.others.push(name);
                }
            }
        }
    }

    pub fn put(&mut self, mut found: Found) -> u32 {
        self.next += 1;
        found.id = self.next;
        self.found.push(found);
        self.next
    }

    pub fn known_in(&self, words: &[String]) -> Vec<u32> {
        let stands = |found: &&Found| {
            found.sort.is_asked() && found.names().any(|name| names::stands_in(name, words))
        };
        let own = self.found.iter().filter(stands);
        own.map(|found| found.id).collect()
    }

    pub fn told(&self, ids: &[u32]) -> Vec<(String, Sort)> {
        let own = ids.iter().filter_map(|id| self.get(*id));
        own.map(|found| (found.name.clone(), found.sort)).collect()
    }

    fn others(&self, page: &Page, name: &str, cells: &[Value]) -> Vec<String> {
        let words = page.part.words(page.text);
        let own = names::bare(name);
        let all = cells.get(2).and_then(Value::as_array);
        let all = all.into_iter().flatten().filter_map(Value::as_str);
        let is_fit = |other: &String| {
            let shares = names::bare(other).iter().any(|word| own.contains(word));
            names::is_name(other)
                && !names::is_head_only(other)
                && !names::is_description(other)
                && !names::is_same(other, name)
                && !page.is_apart(name, other)
                && names::stands_in(other, &words)
                && (shares && names::is_proper(other) || page.near(name, other).is_some())
        };
        all.map(told).filter(is_fit).collect()
    }

    fn link(&mut self, one: u32, two: u32, spots: Vec<Spot>) {
        let is_known = |pair: &Pair| [(one, two), (two, one)].contains(&(pair.one, pair.two));
        if one != two && self.pairs.len() < MOST_PAIRS && !self.pairs.iter().any(is_known) {
            self.pairs.push(Pair { one, two, spots });
        }
    }

    fn name(&mut self, page: &Page, name: &str, sort: Sort, others: Vec<String>) -> Option<u32> {
        let place = page.place_of(name)?;
        let spot = page.part.spot(place + 1)?;
        let id = match names::known(&self.found, name, sort) {
            Known::Many => return None,
            Known::One(at) => {
                let found = &mut self.found[at];
                if names::is_fuller(name, &found.name) && found.sort == Sort::Person {
                    let old = std::mem::replace(&mut found.name, name.to_owned());
                    found.others.retain(|own| !names::is_same(own, name));
                    found.others.push(old);
                } else if !found.names().any(|own| names::is_same(own, name)) {
                    found.others.push(name.to_owned());
                }
                found.id
            }
            Known::New => self.put(Found::new(sort, &capital(name))),
        };
        for other in others {
            let two = match names::known(&self.found, &other, sort) {
                Known::One(at) => self.found[at].id,
                Known::Many => continue,
                Known::New => id,
            };
            if two != id {
                let spots = page.near(name, &other).unwrap_or_default();
                self.link(id, two, spots);
            } else if let Some(found) = self.get_mut(id)
                && !found.names().any(|own| names::is_same(own, &other))
            {
                found.others.push(other);
            }
        }
        self.vote(id, sort, 1);
        let found = self.get_mut(id)?;
        if !found.spots.contains(&spot) {
            found.spots.push(spot);
        }
        Some(id)
    }

    pub fn take_names(&mut self, page: &Page, rows: &[Vec<Value>]) -> Vec<u32> {
        let mut here = self.known_in(&page.part.words(page.text));
        for cells in rows {
            let (name, sort) = (word(cells, 0), Sort::from_word(&word(cells, 1)));
            let Some(sort) = sort.filter(|_| names::is_name(&name)) else {
                continue;
            };
            if names::is_head_only(&name) {
                continue;
            }
            let others = self.others(page, &name, cells);
            here.extend(self.name(page, &name, sort, others));
        }
        for id in &here {
            let sort = self.votes.get(id).and_then(|votes| most(votes));
            if let (Some(sort), Some(found)) = (sort, self.get_mut(*id)) {
                found.sort = sort;
            }
        }
        here.sort_unstable();
        here.dedup();
        here
    }

    pub fn take_facts(&mut self, page: &Page, here: &[u32], rows: &[Vec<Value>]) -> usize {
        let known: Vec<String> = here
            .iter()
            .filter_map(|id| self.get(*id))
            .flat_map(|found| found.names().flat_map(|name| plain(name)))
            .collect();
        let (seen, points) = (self.seen(page, here), self.points());
        let (mut last, mut count) = (0, 0);
        for cells in rows {
            let (hint, name, text) = (number(cells, 0), word(cells, 1), word(cells, 3));
            let own = here.iter().filter_map(|id| self.get(*id));
            let mut own = own.filter(|found| names::is_same(&found.name, &name));
            let Some(found) = own.next_back() else {
                continue;
            };
            let slot = Slot::from_word(&word(cells, 2)).filter(|slot| {
                found.sort.asked().contains(slot) && !check::is_filler(&text, &found.name)
            });
            let place = page.place(&text, hint.wrapping_sub(1), last, &known);
            let (Some(slot), Some((at, is_whole))) = (slot, place) else {
                continue;
            };
            last = at;
            let id = self.whose(page, &seen, at, found.id, slot);
            let (Some(id), Some(spot)) = (id, page.part.spot(at + 1)) else {
                continue;
            };
            if points.contains(&spot) {
                continue;
            }
            let sentence = page.said(spot);
            let own = self.get(id).into_iter().flat_map(Found::names);
            let own: Vec<String> = own.flat_map(|name| plain(name)).collect();
            let is_guessed = || !check::is_told(&text, &sentence, &own);
            let is_whole = is_whole && !(cues::has_many(&sentence) && is_guessed());
            let is_short = count_words(&sentence) <= LONG;
            if !is_whole && (!is_short || slot == Slot::Age) {
                continue;
            }
            let text = if is_whole { text } else { sentence };
            self.fact(id, slot, Fact { text, spot }, page);
            count += 1;
        }
        count
    }

    fn fact(&mut self, id: u32, slot: Slot, mut fact: Fact, page: &Page) {
        let Some(sort) = self.get(id).map(|found| found.sort) else {
            return;
        };
        let sentence = page.said(fact.spot);
        let mut slot = slot;
        if slot == Slot::Age {
            match check::age(&fact.text, &sentence) {
                Some(age) => fact.text = age.to_string(),
                None => slot = Slot::What,
            }
        }
        let mut to = String::new();
        if sort == Sort::Person && matches!(slot, Slot::Tie | Slot::What) {
            let other = self.other_in(&fact.text, id);
            match other {
                Some(other) if slot == Slot::Tie => to = other,
                Some(other) if count_words(&fact.text) <= TIE => {
                    self.add(id, Slot::Tie, &other, fact.clone());
                }
                None if slot == Slot::Tie => match self.other_in(&sentence, id) {
                    Some(other) => to = other,
                    None => slot = Slot::What,
                },
                _ => {}
            }
        }
        self.add(id, sort.slot(slot), &to, fact);
    }

    fn other_in(&self, text: &str, id: u32) -> Option<String> {
        let places = names::persons_in(text, &self.found).into_iter();
        let mut others = places.map(|place| &self.found[place]);
        let other = others.find(|found| found.id != id)?;
        Some(other.name.clone())
    }

    pub fn add(&mut self, id: u32, slot: Slot, to: &str, fact: Fact) {
        if let Some(found) = self.get_mut(id) {
            found.add(slot, to, fact);
        }
    }

    fn sorts_at(&self, spot: Spot) -> Vec<Sort> {
        let has = |found: &&Found| {
            let mut facts = found.fields.iter().flat_map(|field| &field.facts);
            facts.any(|fact| fact.spot == spot)
        };
        let own = self.found.iter().filter(has);
        own.map(|found| found.sort).collect()
    }

    fn is_free(&self, sort: Sort, spot: Spot) -> bool {
        let known = self.sorts_at(spot);
        let has = |sorts: &[Sort]| known.iter().any(|own| sorts.contains(own));
        match sort {
            Sort::Promise | Sort::Point => !has(&[sort]),
            Sort::Thought => !has(&[Sort::Point, Sort::Promise, sort]),
            Sort::Rule => !has(&[Sort::Person, Sort::Group, Sort::Magic, Sort::Thing, sort]),
            _ => !has(&[Sort::Person, Sort::Place, Sort::Thing, sort]),
        }
    }

    pub fn take_story(&mut self, page: &Page, rows: &[Vec<Value>]) {
        let mut last: Option<(Sort, Spot, u32)> = None;
        for cells in rows {
            let sort = Sort::from_word(&word(cells, 1));
            let Some(sort) = sort.filter(|sort| !Sort::NAMED.contains(sort)) else {
                continue;
            };
            let hint = number(cells, 0).wrapping_sub(1);
            let place = page.place(
                &word(cells, 2),
                hint,
                hint.min(page.part.sentences().count()),
                &[],
            );
            let Some(spot) = place.and_then(|(at, _)| page.part.spot(at + 1)) else {
                continue;
            };
            let sentence = page.said(spot);
            let is_head = page.part.row_of(spot).is_none_or(|row| row.is_head);
            if is_head || !cues::fits(sort, &sentence) || !self.is_free(sort, spot) {
                continue;
            }
            let mut fact = Fact {
                text: sentence,
                spot,
            };
            if sort == Sort::Genre {
                let genres = check::genres(&fact.text);
                if genres.is_empty() {
                    continue;
                }
                fact.text = genres.join(", ");
            }
            if sort.is_single() {
                self.single(sort, fact);
                continue;
            }
            let before = last.filter(|(own, before, _)| {
                let row = page.part.row_of(*before);
                let is_joined = matches!(sort, Sort::Rule | Sort::Main | Sort::Side);
                *own == sort && is_joined && row == page.part.row_of(spot)
            });
            let id = if let Some((.., id)) = before {
                self.add(id, Slot::What, "", fact);
                Some(id)
            } else {
                self.story(sort, "", vec![(fact.spot, fact.text)])
            };
            last = id.map(|id| (sort, spot, id));
        }
    }

    pub fn single(&mut self, sort: Sort, fact: Fact) {
        let known = self.found.iter().find(|found| found.sort == sort);
        let id = match known.map(|found| found.id) {
            Some(id) => id,
            None => self.put(Found::new(sort, "")),
        };
        self.add(id, Slot::What, "", fact);
    }

    pub fn join(&mut self, one: u32, two: u32) {
        let place = |id: u32| self.found.iter().position(|found| found.id == id);
        let (Some(_), Some(at)) = (place(one), place(two).filter(|_| one != two)) else {
            return;
        };
        let other = self.found.remove(at);
        let (name, sort) = (other.name.clone(), other.sort);
        let Some(own) = self.get_mut(one) else {
            return;
        };
        let old = own.name.clone();
        let is_fuller =
            names::is_proper(&name) && !names::is_proper(&old) || names::is_fuller(&name, &old);
        own.join(other);
        if is_fuller {
            own.others.retain(|other| *other != name);
            own.others
                .push(std::mem::replace(&mut own.name, name.clone()));
        }
        let new = own.name.clone();
        own.fields
            .retain(|field| field.to.is_empty() || field.to != new);
        if own.sort != sort && own.fields.is_empty() {
            own.sort = sort;
        }
        for found in &mut self.found {
            for field in &mut found.fields {
                if field.to == name || field.to == old {
                    field.to.clone_from(&new);
                }
            }
        }
        for pair in &mut self.pairs {
            for id in [&mut pair.one, &mut pair.two] {
                if *id == two {
                    *id = one;
                }
            }
        }
        self.pairs.retain(|pair| pair.one != pair.two);
    }

    fn is_shared(&self, found: &Found, spot: Spot) -> bool {
        let others = self.found.iter().filter(|other| other.id != found.id);
        let mut others = others.filter(|other| other.sort == Sort::Person);
        others.any(|other| {
            let mut facts = other.fields.iter().flat_map(|field| &field.facts);
            facts.any(|fact| fact.spot == spot)
        })
    }

    fn pronoun(&self, found: &Found, said: &dyn Fn(Spot) -> String) -> Option<Fact> {
        let facts = found.fields.iter().flat_map(|field| &field.facts);
        let own: BTreeSet<Spot> = facts.map(|fact| fact.spot).collect();
        let own = own.into_iter().filter(|spot| !self.is_shared(found, *spot));
        let mut spots: Vec<Spot> = own.collect();
        if spots.is_empty() {
            let is_alone = |spot: &Spot| names::persons_in(&said(*spot), &self.found).len() < 2;
            spots.extend(found.first().filter(is_alone));
        }
        let texts: Vec<String> = spots.iter().map(|spot| said(*spot)).collect();
        let (pronoun, place) = check::pronoun(&texts, &found.name)?;
        Some(Fact {
            text: Pronoun::word(pronoun).to_owned(),
            spot: *spots.get(place)?,
        })
    }

    fn counted(&self, found: &Found, said: &dyn Fn(Spot) -> String) -> Option<(Slot, Fact)> {
        let slot = match found.sort {
            Sort::Person => Slot::Age,
            Sort::History => Slot::When,
            _ => return None,
        };
        let facts = found.fields.iter().flat_map(|field| &field.facts);
        let spots: BTreeSet<Spot> = facts.map(|fact| fact.spot).collect();
        let mut spots = spots.into_iter().filter(|_| found.field(slot).is_none());
        let fact = spots.find_map(|spot| {
            let sentence = said(spot);
            let text = match slot {
                Slot::Age => dates::age_in(&sentence).map(|age| age.to_string()),
                _ => dates::time_in(&sentence),
            };
            let text = text.filter(|_| slot != Slot::Age || !self.is_shared(found, spot))?;
            Some(Fact { text, spot })
        })?;
        Some((slot, fact))
    }

    pub fn settle(&mut self, said: &dyn Fn(Spot) -> String) {
        let votes = &self.votes;
        self.found.retain(|found| {
            let is_mention = matches!(found.sort, Sort::Person | Sort::Place);
            let facts = found.fields.iter().flat_map(|field| &field.facts);
            let spots: BTreeSet<Spot> = facts.map(|fact| fact.spot).collect();
            let is_sure = votes.get(&found.id).is_some_and(|own| own.len() >= SURE);
            let mut own = found.spots.iter();
            let is_written = own.any(|spot| names::is_written(&found.name, &said(*spot)));
            let is_proper = is_sure
                || !found.sort.is_asked()
                || names::is_proper(&found.name) && (is_written || found.spots.is_empty());
            let is_told = spots.len() > 1
                || found.sort != Sort::Person && names::is_subject(found, found.text(Slot::What));
            !spots.is_empty() && (is_proper || is_told) || is_mention && is_proper
        });
        let persons = self.found.iter().filter(|found| found.sort == Sort::Person);
        let known = persons.map(|found| (found.id, self.pronoun(found, said)));
        for (id, pronoun) in known.collect::<Vec<_>>() {
            if let Some(fact) = pronoun {
                self.add(id, Slot::Pronoun, "", fact);
            }
        }
        let counted = self.found.iter();
        let counted = counted.filter_map(|found| Some((found.id, self.counted(found, said)?)));
        for (id, (slot, fact)) in counted.collect::<Vec<_>>() {
            self.add(id, slot, "", fact);
        }
        for found in &mut self.found {
            found.name = short(&found.name, 120);
            found.order();
        }
        self.found
            .sort_by_key(|found| (found.sort, found.first(), found.id));
    }
}

fn most(votes: &[Sort]) -> Option<Sort> {
    let count = |sort: Sort| votes.iter().filter(|own| **own == sort).count();
    let first = |sort: Sort| votes.iter().position(|own| *own == sort);
    let own = votes.iter().copied();
    own.max_by_key(|sort| (count(*sort), std::cmp::Reverse(first(*sort))))
}
