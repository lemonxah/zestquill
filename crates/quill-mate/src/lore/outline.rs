use super::check;
use super::cues;
use super::dates;
use super::found::{Fact, Found};
use super::gather::{Gathered, Page, SURE, title};
use super::heads::{self, Label, Owner, Told, Use};
use super::names::{self, is_name};
use super::sort::{Slot, Sort};
use super::text::{Part, Row, Source, Spot, rows, told};
use quill_book::words::{capital, count};
use std::collections::BTreeSet;
use std::ops::Range;

const LONG: usize = 45;
const SPARE: usize = 4;
const SHORT: usize = 6;

pub fn is_asked(row: &Row, text: &str) -> bool {
    row.is_head || heads::used(row, text) == Use::Asked && steps(row, text).is_none()
}

fn sentences<'a>(row: &Row, text: &'a str) -> Vec<&'a str> {
    let all = row.sentences.iter();
    all.map(|at| &text[at.clone()]).collect()
}

fn steps(row: &Row, text: &str) -> Option<usize> {
    cues::first_step(&sentences(row, text))
}

fn spot(source: usize, at: &Range<usize>) -> Spot {
    Spot {
        source,
        from: at.start,
        until: at.end,
    }
}

struct Last {
    sort: Sort,
    heads: Vec<String>,
    id: u32,
}

impl Gathered {
    pub fn read_outline(&mut self, place: usize, source: &Source) {
        let text = source.text.as_str();
        let mut heads: Vec<(String, Spot)> = Vec::new();
        let mut last: Option<Last> = None;
        for row in rows(text) {
            if row.is_head {
                let own = row.sentences.first().map(|at| spot(place, at));
                let name = own.map(|own| told(&text[own.from..own.until]));
                heads.extend(name.zip(own));
                continue;
            }
            let of = |name: &str| {
                let is_own = |head: &str| heads::split_name(head).is_some_and(|own| own.0 == name);
                let own = heads.iter().rev().find(|(head, _)| is_own(head));
                own.map_or_else(|| spot(place, &row.at), |(_, spot)| *spot)
            };
            match heads::used(&row, text) {
                Use::Box(owner, all) => {
                    if let Some(id) = self.own(&owner, of(&owner.name)) {
                        self.read_box(id, &all, spot(place, &row.at), text);
                    }
                }
                Use::Story(sort) => {
                    let row = heads::kind(&row, text).map_or(row, |(_, row)| row);
                    self.read_story(sort, place, &row, text, &mut last);
                }
                Use::Asked => {
                    let owner = heads::owner(&row, text).filter(|own| own.sort.is_some());
                    if let Some(owner) = owner {
                        self.own(&owner, of(&owner.name));
                    } else if let Some(from) = steps(&row, text) {
                        for at in &row.sentences[from..] {
                            self.story(
                                Sort::Point,
                                "",
                                vec![(spot(place, at), told(&text[at.clone()]))],
                            );
                        }
                    }
                }
            }
        }
    }

    fn own(&mut self, owner: &Owner, spot: Spot) -> Option<u32> {
        let sort = owner.sort.unwrap_or(Sort::Person);
        if !is_name(&owner.name) || names::is_head_only(&owner.name) {
            return None;
        }
        let known = self.known_as(&owner.name);
        let id = known.unwrap_or_else(|| self.put(Found::new(sort, &capital(&owner.name))));
        self.vote(id, sort, SURE);
        let found = self.get_mut(id)?;
        if !found.spots.contains(&spot) {
            found.spots.push(spot);
        }
        if let Some(text) = owner.more.clone() {
            found.add(Slot::What, "", Fact { text, spot });
        }
        Some(id)
    }

    fn read_box(&mut self, id: u32, all: &[Told], row: Spot, text: &str) {
        for own in all {
            let value = told(&text[own.at.clone()]);
            let slot = match own.label {
                Label::Name => continue,
                Label::Others => {
                    let names = value.split([',', '/']).map(str::trim);
                    let names: Vec<String> = names
                        .filter(|name| is_name(name))
                        .map(str::to_owned)
                        .collect();
                    self.call(id, names);
                    continue;
                }
                Label::Slot(slot) => slot,
            };
            let Some(sort) = self.get(id).map(|found| found.sort) else {
                return;
            };
            let spot = spot(row.source, &own.at);
            let age = (slot == Slot::Age).then(|| check::age(&value, &value));
            let fact = match (sort.slot(slot) == slot, age) {
                (true, Some(Some(age))) => (slot, age.to_string(), spot),
                (true, None) => (slot, value, spot),
                _ => (Slot::What, told(&text[row.from..row.until]), row),
            };
            let (slot, text, spot) = fact;
            self.add(id, slot, "", Fact { text, spot });
        }
    }

    fn read_story(
        &mut self,
        sort: Sort,
        place: usize,
        row: &Row,
        text: &str,
        last: &mut Option<Last>,
    ) {
        let all = row.sentences.iter();
        let facts: Vec<(Spot, String)> = all
            .map(|at| (spot(place, at), capital(&told(&text[at.clone()]))))
            .collect();
        let whole = vec![(spot(place, &row.at), capital(&told(&text[row.at.clone()])))];
        let head = row
            .heads
            .last()
            .filter(|head| heads::sort_of(head).is_none());
        let head = head.map(String::as_str).unwrap_or_default();
        match sort {
            Sort::Idea | Sort::About | Sort::Tone => {
                for (spot, text) in facts {
                    let is_theme = sort == Sort::Idea && cues::is_theme(&text);
                    let sort = if is_theme { Sort::About } else { sort };
                    if cues::names_kind(&text) {
                        self.read_genre(spot, &text);
                    }
                    self.single(sort, Fact { text, spot });
                }
            }
            Sort::Genre => {
                let (spot, text) = whole[0].clone();
                if !self.read_genre(spot, &text) && count(&text) <= SHORT {
                    self.single(Sort::Genre, Fact { text, spot });
                }
            }
            Sort::World | Sort::Main => {
                let known = last.as_ref();
                let known = known.filter(|own| own.sort == sort && own.heads == row.heads);
                if let Some(id) = known.map(|own| own.id) {
                    for (spot, text) in facts {
                        self.add(id, Slot::What, "", Fact { text, spot });
                    }
                    return;
                }
                let first = row.heads.last().map(String::as_str);
                let head = if sort == Sort::World && head.is_empty() {
                    first.unwrap_or_default()
                } else {
                    head
                };
                let id = self.story(sort, head, facts);
                let heads = row.heads.clone();
                *last = id.map(|id| Last { sort, heads, id });
            }
            Sort::Point if cues::line_in(&whole[0].1).is_some() => {
                let sort = cues::line_in(&whole[0].1).unwrap_or(sort);
                self.story(sort, "", facts);
            }
            Sort::Point if !row.is_item && count(&text[row.at.clone()]) > LONG => {
                for fact in facts {
                    self.story(sort, "", vec![fact]);
                }
            }
            Sort::Point | Sort::Promise | Sort::Thought => {
                self.story(sort, "", whole);
            }
            _ => {
                self.story(sort, head, facts);
            }
        }
    }

    fn read_genre(&mut self, spot: Spot, sentence: &str) -> bool {
        let genres = check::genres(sentence);
        let has_some = !genres.is_empty();
        if has_some {
            let text = genres.join(", ");
            self.single(Sort::Genre, Fact { text, spot });
        }
        has_some
    }

    pub fn story(&mut self, sort: Sort, head: &str, facts: Vec<(Spot, String)>) -> Option<u32> {
        let (_, first) = facts.first()?;
        let label = first.split_once(": ").map(|(label, _)| label);
        let label = label.filter(|label| count(label) <= SHORT && is_name(label));
        let name = match (sort.is_named(), head.is_empty(), label) {
            (false, ..) => String::new(),
            (true, false, _) => head.to_owned(),
            (true, true, Some(label)) => label.to_owned(),
            (true, true, None) => title(first),
        };
        let id = self.put(Found::new(sort, &name));
        for (spot, text) in facts {
            self.add(id, Slot::What, "", Fact { text, spot });
        }
        Some(id)
    }

    fn read_free(
        &mut self,
        source: usize,
        row: &Row,
        text: &str,
        known: &BTreeSet<(Spot, String)>,
    ) {
        let head = row.heads.last();
        let sort = head.and_then(|head| heads::sort_of(head));
        let own = [Sort::Magic, Sort::Language, Sort::History];
        let Some((head, sort)) = head.zip(sort.filter(|sort| own.contains(sort))) else {
            return;
        };
        let spots = row.sentences.iter().map(|at| spot(source, at));
        let is_known = |own: &Spot| known.iter().any(|(spot, _)| spot == own);
        if spots.clone().any(|own| is_known(&own)) {
            return;
        }
        let facts = spots.zip(&row.sentences);
        let facts = facts.map(|(spot, at)| (spot, told(&text[at.clone()])));
        let mut facts: Vec<(Spot, String)> = facts.collect();
        if sort != Sort::History {
            self.story(sort, head, facts);
            return;
        }
        let label = heads::split_label(text, row.at.clone());
        let label = label.filter(|(label, _)| dates::is_time(label));
        if let (Some((_, rest)), Some(first)) = (&label, facts.first_mut()) {
            first.1 = told(&text[rest.start..first.0.until]);
        }
        let first = facts.first().map(|(spot, _)| *spot);
        let id = self.story(sort, "", facts);
        if let (Some(id), Some((text, _)), Some(spot)) = (id, label, first) {
            self.add(id, Slot::When, "", Fact { text, spot });
        }
    }

    fn nearest(&self, row: &Row) -> Option<u32> {
        let heads = row.heads.iter().skip(usize::from(row.is_titled)).rev();
        let mut names = heads.filter_map(|head| heads::split_name(head));
        names.find_map(|(name, _)| self.known_as(name))
    }

    pub fn read_rest(&mut self, parts: &[Part], sources: &[Source]) {
        let facts = self.found.iter().flat_map(|found| &found.fields);
        let facts = facts.flat_map(|field| field.facts.iter().chain(&field.ways));
        let known: Vec<(Spot, String)> = facts.map(|fact| (fact.spot, fact.text.clone())).collect();
        let known: BTreeSet<(Spot, String)> = known.into_iter().collect();
        let titled = |source: usize| {
            let parts = parts.iter().filter(|part| part.source == source);
            let rows: Vec<&Row> = parts.flat_map(|part| &part.rows).collect();
            let is_known = |head: &str| self.known_as(head).is_some();
            heads::has_title(&rows, &|head| {
                heads::sort_of(head).is_some() || is_known(head)
            })
        };
        let titled: Vec<bool> = (0..sources.len()).map(titled).collect();
        for part in parts {
            let text = sources[part.source].text.as_str();
            let page = Page { part, text };
            for row in part.rows.iter().filter(|row| !row.is_head) {
                let under = Row {
                    is_titled: titled[part.source],
                    ..row.clone()
                };
                let owner = heads::owner(&under, text);
                let owner = owner.and_then(|own| Some((self.known_as(&own.name)?, own.label)));
                let owner = owner.or_else(|| Some((self.nearest(&under)?, 0)));
                let Some((id, label)) = owner else {
                    self.read_free(part.source, row, text, &known);
                    continue;
                };
                for at in &row.sentences {
                    let spot = spot(part.source, at);
                    let own = known.iter().filter(|(own, _)| *own == spot);
                    let own: Vec<&str> = own.map(|(_, text)| text.as_str()).collect();
                    let sentence = page.said(spot);
                    if check::left(&own.join(" "), &sentence, SPARE) {
                        let from = row.at.start + label;
                        let is_labelled = at.start == row.at.start && from < at.end;
                        let text = if is_labelled {
                            told(&text[from..at.end])
                        } else {
                            sentence
                        };
                        self.add(id, Slot::What, "", Fact { text, spot });
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::text::parts;
    use super::*;

    const WORLD: &str = "# The Nine Lamps

Everything stands in one file, old and new.

## The lake

The water is black even at noon.

## Characters

### Greta Moss
She mends nets for the whole harbour.

## Greta Moss

She never sings while the boats are out.";

    fn taken(text: &str, names: &[&str]) -> Vec<(String, String)> {
        let source = Source {
            name: String::new(),
            text: text.into(),
        };
        let mut all = Gathered::default();
        for name in names {
            all.put(Found::new(Sort::Thing, name));
        }
        all.read_rest(&parts(0, text, &|_| true), &[source]);
        let told = all.found.iter().flat_map(|own| {
            let fields = own.fields.iter().flat_map(|field| &field.facts);
            fields.map(|fact| (own.name.clone(), fact.text.clone()))
        });
        told.collect()
    }

    #[test]
    fn the_title_of_a_whole_world_does_not_take_what_stands_below() {
        let taken = taken(WORLD, &["The Nine Lamps", "Greta Moss"]);
        let greta = |text: &str| ("Greta Moss".to_owned(), text.to_owned());
        assert_eq!(
            taken,
            [
                greta("She mends nets for the whole harbour."),
                greta("She never sings while the boats are out.")
            ]
        );
    }

    #[test]
    fn the_nearest_heading_with_an_entry_takes_its_paragraphs() {
        let text = "## The five hands, one after the other

### The North Hand

Hills, sheep and wind.

### The rest of it

Nobody goes there.";
        let north = (
            "The North Hand".to_owned(),
            "Hills, sheep and wind.".to_owned(),
        );
        assert_eq!(taken(text, &["The North Hand"]), [north]);
    }

    #[test]
    fn a_file_about_one_character_stays_with_this_character() {
        let text = "# Greta Moss

## Family

Her brother rows the ferry at night.

## Early life

She grew up above the smokehouse.";
        let taken = taken(text, &["Greta Moss"]);
        assert!(taken.len() == 2 && taken.iter().all(|own| own.0 == "Greta Moss"));
    }
}
