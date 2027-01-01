mod check;
mod course;
mod cues;
mod dates;
mod doubts;
mod forms;
mod found;
mod gather;
mod heads;
mod known;
mod letter;
mod names;
mod outline;
mod remark;
mod rest;
mod review;
mod sort;
mod take;
#[cfg(test)]
mod tests;
mod text;
mod whose;

pub use found::{Choice, Fact, Filled, Found, Pick};
pub use known::Target;
pub use rest::around;
pub use sort::{Slot, Sort};
pub use take::{Clash, Taken, View};
pub use text::{Source, Spot, spoken};

use crate::ask::{Job, Question};
use crate::guard;
use forms::Sheet;
use gather::{Gathered, Page};
use quill_book::words::{count, plain};
use quill_book::{Card, Stage};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;
use text::{Part, Row};

const TRIES: u8 = 2;
const ROUNDS: u8 = 2;
const LEFT: usize = 50;
const PAIRS: usize = 8;
const MOST_KNOWN: usize = 40;
const MOST_WORDS: usize = 300_000;
const MOST_SIGNS: usize = 1_900_000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Step {
    #[default]
    Names,
    Course,
    Facts,
    Story,
    Same,
    Doubts,
    Done,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Lore {
    pub sources: Vec<Source>,
    pub unread: Vec<Spot>,
    gathered: Gathered,
    here: Vec<u32>,
    at: usize,
    step: Step,
    tries: u8,
    #[serde(skip)]
    round: u8,
    #[serde(skip)]
    parts: Vec<Part>,
    #[serde(skip)]
    courses: BTreeSet<(usize, usize)>,
}

fn said(sources: &[Source]) -> impl Fn(Spot) -> String {
    |spot| spoken(spot, sources)
}

fn row_in(parts: &[Part]) -> impl Fn(Spot) -> usize {
    |spot| {
        let own = parts.iter().filter(|part| part.source == spot.source);
        let row = own.filter_map(|part| part.row_of(spot)).next();
        row.map_or(usize::MAX, |row| {
            row.at.start + spot.source * MOST_WORDS * 100
        })
    }
}

impl Lore {
    pub fn new(sources: Vec<Source>) -> Self {
        let mut own = Self {
            sources,
            ..Self::default()
        };
        own.sources.retain(|source| !source.text.trim().is_empty());
        for (place, source) in own.sources.iter().enumerate() {
            own.gathered.read_outline(place, source);
        }
        own.checked()
    }

    pub fn checked(mut self) -> Self {
        let sources = self.sources.iter().enumerate();
        self.parts = sources
            .flat_map(|(place, source)| {
                let is_asked = |row: &Row| outline::is_asked(row, &source.text);
                text::parts(place, &source.text, &is_asked)
            })
            .collect();
        self.courses = course::starts(&self.parts, &self.sources);
        if self.step < Step::Same {
            (self.step, self.tries) = (Step::Names, 0);
            if self.at >= self.parts.len() {
                self.settle();
            }
        }
        self
    }

    pub fn without_model(mut self) -> Self {
        self.gathered.pairs.clear();
        self.at = self.parts.len();
        self.begin_doubts();
        self.step = Step::Done;
        self
    }

    pub fn words(sources: &[Source]) -> usize {
        sources.iter().map(|source| count(&source.text)).sum()
    }

    pub fn is_too_long(sources: &[Source]) -> bool {
        let is_endless = |source: &Source| source.text.chars().count() > MOST_SIGNS;
        Self::words(sources) > MOST_WORDS || sources.iter().any(is_endless)
    }

    pub fn is_done(&self) -> bool {
        self.step == Step::Done
    }

    pub fn progress(&self) -> (usize, usize) {
        let all = self.parts.len() * 3 + 2;
        let done = match self.step {
            Step::Names => self.at * 3,
            Step::Course | Step::Facts => self.at * 3 + 1,
            Step::Story => self.at * 3 + 2,
            Step::Same => self.parts.len() * 3,
            Step::Doubts => self.parts.len() * 3 + 1,
            Step::Done => all,
        };
        (done, all)
    }

    pub fn parts(&self) -> (usize, usize) {
        (self.at.min(self.parts.len()), self.parts.len())
    }

    pub fn found(&self) -> &[Found] {
        &self.gathered.found
    }

    fn stage(&self, stage: &Stage) -> Stage {
        let mut stage = stage.clone();
        let persons = self.gathered.found.iter();
        for person in persons.filter(|found| found.sort == Sort::Person) {
            if stage.card(&person.name).is_none() {
                stage.cast.push(Card {
                    name: person.name.clone(),
                    others: person.others.clone(),
                    age: person.text(Slot::Age).parse().ok(),
                    who: person.text(Slot::What).to_owned(),
                    ..Card::default()
                });
            }
        }
        stage
    }

    fn bar(&mut self, stage: &Stage) {
        let Some(part) = self.parts.get(self.at) else {
            return;
        };
        let text = &self.sources[part.source].text;
        let is_intimate = |row: &text::Row| guard::is_intimate(&text[row.at.clone()]);
        if !part.rows.iter().any(is_intimate) {
            return;
        }
        let texts: Vec<&str> = part.rows.iter().map(|row| &text[row.at.clone()]).collect();
        if guard::bar(&self.stage(stage), &texts.join("\n")).is_none() {
            return;
        }
        let kept = part.rows.iter().filter(|row| !is_intimate(row)).cloned();
        let kept = kept.collect();
        self.parts[self.at].rows = kept;
    }

    fn is_covered(&self, source: usize, row: &Row) -> bool {
        let fields = self.gathered.found.iter().flat_map(|found| &found.fields);
        let mut facts = fields.flat_map(|field| field.facts.iter().chain(&field.ways));
        facts.any(|fact| {
            let spot = fact.spot;
            spot.source == source && row.at.start <= spot.from && spot.until <= row.at.end
        })
    }

    fn part(&self) -> Option<Part> {
        let mut part = self.parts.get(self.at)?.clone();
        if self.step == Step::Course {
            let source = part.source;
            part.rows
                .retain(|row| self.courses.contains(&(source, row.at.start)));
        } else if self.step > Step::Course {
            let (source, points) = (part.source, self.gathered.points());
            part.rows
                .retain(|row| row.is_head || !course::is_spent(row, source, &points));
        }
        if self.round > 0 {
            let source = part.source;
            part.rows
                .retain(|row| row.is_head || !self.is_covered(source, row));
        }
        Some(part)
    }

    fn has_more(&self) -> bool {
        let Some(part) = self.parts.get(self.at) else {
            return false;
        };
        let text = &self.sources[part.source].text;
        let words = |row: &&Row| count(&text[row.at.clone()]);
        let told = part.rows.iter().filter(|row| !row.is_head);
        let open = told.clone().filter(|row| {
            let words = plain(&text[row.at.clone()]);
            let is_owned = heads::owner(row, text)
                .is_some_and(|owner| self.gathered.known_as(&owner.name).is_some());
            let is_named = || self.gathered.known_in(&words).iter().any(|_| true);
            !self.is_covered(part.source, row) && (is_owned || is_named())
        });
        let all: usize = told.map(|row| words(&row)).sum();
        let open: usize = open.map(|row| words(&row)).sum();
        self.round < ROUNDS && open >= LEFT && open * 4 >= all
    }

    fn has_course(&self) -> bool {
        let part = self.parts.get(self.at);
        part.is_some_and(|part| {
            let mut starts = part.rows.iter().map(|row| (part.source, row.at.start));
            starts.any(|start| self.courses.contains(&start))
        })
    }

    fn has_facts(&self) -> bool {
        let part = self.part();
        !self.here.is_empty() && part.is_some_and(|part| part.rows.iter().any(|row| !row.is_head))
    }

    fn has_cues(&self) -> bool {
        self.part().is_some_and(|part| {
            let text = &self.sources[part.source].text;
            let rows = part.rows.iter().filter(|row| !row.is_head);
            let mut all = rows.flat_map(|row| &row.sentences);
            all.any(|at| cues::is_any(&text[at.clone()]))
        })
    }

    fn doubted(&self) -> Vec<doubts::Pair> {
        doubts::pairs(&self.gathered.found, &row_in(&self.parts))
    }

    fn sheet(&self) -> Option<Sheet> {
        if self.step == Step::Done {
            return None;
        }
        if self.step == Step::Same {
            return Some(forms::same(&self.pairs()));
        }
        if self.step == Step::Doubts {
            let told = doubts::told(&self.doubted(), &self.gathered.found, &said(&self.sources));
            return Some(forms::doubts(&told));
        }
        let part = &self.part()?;
        let text = &self.sources[part.source].text;
        let (heads, shown) = (part.heads(), part.shown(text));
        let count = part.sentences().count();
        Some(match self.step {
            Step::Names => {
                let mut known = self.gathered.known_in(&part.words(text));
                known.truncate(MOST_KNOWN);
                forms::names(heads, &shown, &self.gathered.told(&known))
            }
            Step::Course => forms::course(heads, &shown, count),
            Step::Facts => forms::facts(heads, &shown, count, &self.gathered.told(&self.here)),
            _ => forms::story(heads, &shown, count),
        })
    }

    pub fn question(&mut self, number: u32, stage: &Stage) -> Option<Question> {
        if self.step == Step::Names {
            self.bar(stage);
            while self
                .parts
                .get(self.at)
                .is_some_and(|part| part.rows.iter().all(|row| row.is_head))
            {
                self.next_part();
                self.bar(stage);
            }
        }
        let sheet = self.sheet()?;
        let system = match self.step {
            Step::Names => forms::NAMES,
            Step::Course => forms::COURSE,
            Step::Facts => forms::FACTS,
            Step::Same => forms::SAME,
            Step::Doubts => forms::DOUBTS,
            _ => forms::STORY,
        };
        Some(Question {
            number,
            job: Job::Lore,
            system: system.to_owned(),
            turns: Vec::new(),
            words: sheet.words,
            can_leave: false,
            form: Some(sheet.form),
            length: sheet.length,
            heat: if self.tries > 0 { 0.4 } else { 0.0 },
        })
    }

    pub fn hear(&mut self, answer: &str) {
        let name = match self.step {
            Step::Names => "entries",
            Step::Course => "steps",
            Step::Facts => "facts",
            Step::Story => "found",
            Step::Same => "pairs",
            Step::Doubts => "doubts",
            Step::Done => return,
        };
        let Some(rows) = forms::read(answer, name) else {
            return self.miss();
        };
        self.tries = 0;
        match self.step {
            Step::Same => self.take_same(&rows),
            Step::Doubts => self.take_doubts(&rows),
            _ => {
                let count = self.take(&rows);
                if self.step == Step::Facts && count > 0 && self.has_more() {
                    self.round += 1;
                    return;
                }
            }
        }
        self.go_on();
    }

    pub fn miss(&mut self) {
        self.tries += 1;
        if self.tries < TRIES || self.is_done() {
            return;
        }
        self.tries = 0;
        if self.step < Step::Same
            && let Some(part) = self.parts.get(self.at)
        {
            let rows = part.rows.iter().filter(|row| !row.is_head);
            let spots = rows.map(|row| Spot {
                source: part.source,
                from: row.at.start,
                until: row.at.end,
            });
            self.unread.extend(spots);
            self.next_part();
            return;
        }
        if self.step == Step::Same {
            self.take_same(&[]);
        }
        self.go_on();
    }

    fn take(&mut self, rows: &[Vec<Value>]) -> usize {
        let Some(part) = self.part() else {
            return 0;
        };
        let page = Page {
            part: &part,
            text: &self.sources[part.source].text,
        };
        match self.step {
            Step::Names => self.here = self.gathered.take_names(&page, rows),
            Step::Course => self.gathered.take_course(&page, rows),
            Step::Facts => return self.gathered.take_facts(&page, &self.here, rows),
            _ => self.gathered.take_story(&page, rows),
        }
        0
    }

    fn go_on(&mut self) {
        self.round = 0;
        match self.step {
            Step::Names if self.has_course() => self.step = Step::Course,
            Step::Names | Step::Course => self.begin_facts(),
            Step::Facts => self.begin_story(),
            Step::Story => self.next_part(),
            Step::Same if self.gathered.pairs.is_empty() => self.begin_doubts(),
            Step::Doubts => self.step = Step::Done,
            Step::Same | Step::Done => {}
        }
    }

    fn begin_facts(&mut self) {
        self.step = Step::Facts;
        if !self.has_facts() {
            self.begin_story();
        }
    }

    fn begin_story(&mut self) {
        self.step = Step::Story;
        if !self.has_cues() {
            self.next_part();
        }
    }

    fn next_part(&mut self) {
        self.at += 1;
        self.step = Step::Names;
        self.here.clear();
        if self.at >= self.parts.len() {
            self.settle();
        }
    }

    fn settle(&mut self) {
        self.step = Step::Same;
        if self.gathered.pairs.is_empty() {
            self.begin_doubts();
        }
    }

    fn begin_doubts(&mut self) {
        self.gathered.read_rest(&self.parts, &self.sources);
        self.gathered.read_subjects(&self.parts, &self.sources);
        let open = self.unsorted(self.found());
        self.gathered.read_remarks(&open, &self.sources);
        let open = self.unsorted(self.found());
        self.unread.retain(|spot| open.contains(spot));
        self.gathered.settle(&said(&self.sources));
        doubts::find_plain(&mut self.gathered.found, &row_in(&self.parts));
        self.step = if self.doubted().is_empty() {
            Step::Done
        } else {
            Step::Doubts
        };
    }

    fn pairs(&self) -> Vec<String> {
        let said = said(&self.sources);
        let pairs = self.gathered.pairs.iter().take(PAIRS).enumerate();
        let told = pairs.map(|(place, pair)| {
            let name = |id: u32| self.gathered.get(id).map_or("", |found| &found.name);
            let mut spots: Vec<Spot> = pair.spots.clone();
            for id in [pair.one, pair.two] {
                let own = self.gathered.get(id).into_iter();
                spots.extend(own.flat_map(Found::spots).take(3));
            }
            spots.sort_unstable();
            spots.dedup();
            let texts: Vec<String> = spots.into_iter().map(&said).collect();
            let names = format!("{} / {}", name(pair.one), name(pair.two));
            format!("{}. {names}\n{}", place + 1, texts.join("\n"))
        });
        told.collect()
    }

    fn take_same(&mut self, rows: &[Vec<Value>]) {
        let most = PAIRS.min(self.gathered.pairs.len());
        let asked: Vec<gather::Pair> = self.gathered.pairs.drain(..most).collect();
        let mut gone: Vec<(u32, u32)> = Vec::new();
        for row in rows {
            let place = row.first().and_then(Value::as_u64).unwrap_or(0);
            let place = usize::try_from(place).unwrap_or(0).checked_sub(1);
            let is_same = row.get(1).and_then(Value::as_str) == Some("same");
            let Some(pair) = place.and_then(|place| asked.get(place)).filter(|_| is_same) else {
                continue;
            };
            let now = |id: u32| {
                let mut id = id;
                for (two, one) in &gone {
                    id = if id == *two { *one } else { id };
                }
                id
            };
            let (one, two) = (now(pair.one), now(pair.two));
            self.gathered.join(one, two);
            gone.push((two, one));
        }
    }

    fn take_doubts(&mut self, rows: &[Vec<Value>]) {
        let pairs = self.doubted();
        for cells in rows {
            let place = cells.first().and_then(Value::as_u64).unwrap_or(0);
            let place = usize::try_from(place).unwrap_or(0).checked_sub(1);
            let is_clash = cells.get(1).and_then(Value::as_str) == Some("clash");
            if let Some(pair) = place
                .and_then(|place| pairs.get(place))
                .filter(|_| is_clash)
            {
                doubts::take(&mut self.gathered.found, pair);
            }
        }
    }
}
