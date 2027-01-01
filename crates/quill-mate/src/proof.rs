mod ages;
mod ask;
mod colours;
mod dead;
mod dies;
mod facts;
mod looks;
mod near;
pub(crate) mod plainly;
#[cfg(test)]
pub(crate) mod real;
mod scene;
mod spelt;
#[cfg(test)]
mod tests;

pub(crate) use ask::has_not;
pub use facts::Basis;

use crate::fellow::seen_from;
use crate::play::Errand;
use facts::{Fact, facts};
use near::Near;
use plainly::Plainly;
use quill_book::pins::paragraphs;
use quill_book::words::count;
use quill_book::{Ask, Book};
use scene::Scene;
use serde_json::Value;
use std::collections::VecDeque;
use std::ops::Range;

const PART: usize = 160;
const TRIES: u8 = 2;
const LOOK: u32 = 1000;
const WEIGH: u32 = 90;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Sure {
    Certain,
    Likely,
    Perhaps,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Doubt {
    pub at: Range<usize>,
    pub quote: String,
    pub known: String,
    pub compared: String,
    pub why: String,
    pub page: Basis,
    pub sure: Sure,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    Chapter(u32, usize),
    Pad(u32),
}

struct Part {
    text: String,
    start: usize,
    facts: Vec<Fact>,
    new: usize,
}

pub struct Proof {
    whole: Plainly,
    parts: Vec<Part>,
    place: usize,
    found: Vec<Doubt>,
    weighed: VecDeque<Doubt>,
    kept: Vec<Doubt>,
    names: String,
    tries: u8,
    missed: usize,
}

impl Doubt {
    fn is_near(&self, at: &Range<usize>) -> bool {
        self.at.start < at.end && at.start < self.at.end
    }
}

pub(crate) fn parts(text: &str, most: usize) -> Vec<Range<usize>> {
    let mut all: Vec<Range<usize>> = Vec::new();
    let mut long = 0;
    for own in paragraphs(text).filter(|own| !text[own.clone()].trim().is_empty()) {
        let words = count(&text[own.clone()]);
        match all.last_mut().filter(|_| long + words <= most) {
            Some(last) => {
                last.end = own.end;
                long += words;
            }
            None => {
                all.push(own);
                long = words;
            }
        }
    }
    all
}

fn known<'a>(book: &'a Book, spot: Origin, at: usize) -> (std::borrow::Cow<'a, Book>, Option<u32>) {
    let ask = match spot {
        Origin::Pad(pad) => Ask::from_pad(book, pad).unwrap_or_default(),
        Origin::Chapter(chapter, from) => Ask {
            pin: book.pin(chapter, from + at, false),
            ..Ask::end_of(chapter)
        },
    };
    let (then, _) = seen_from(book, &ask);
    let last = then.pieces.last();
    let cut = last.filter(|last| {
        let whole = book.place_of(last.id).map(|place| &book.pieces[place]);
        whole.is_some_and(|whole| whole.text != last.text)
    });
    let cut = cut.map(|piece| piece.id);
    (then, cut)
}

fn put(all: &mut Vec<Doubt>, mut new: Vec<Doubt>) {
    new.sort_by_key(|own| own.at.start);
    for own in new {
        let is_known = |known: &Doubt| known.page == own.page && known.is_near(&own.at);
        let is_same = |known: &Doubt| known.known == own.known && known.quote == own.quote;
        if !all.iter().any(|known| is_known(known) || is_same(known)) {
            all.push(own);
        }
    }
}

fn names(book: &Book) -> String {
    let all = book.stage.cast.iter();
    let all = all.flat_map(|card| std::iter::once(&card.name).chain(&card.others));
    all.map(String::as_str).collect::<Vec<_>>().join(" ")
}

impl Proof {
    pub fn new(book: &Book, spot: Origin, source: &str, is_word: &dyn Fn(&str) -> bool) -> Self {
        let whole = Plainly::of(source);
        let mut own = Self {
            parts: Vec::new(),
            place: 0,
            found: Vec::new(),
            weighed: VecDeque::new(),
            kept: Vec::new(),
            names: names(book),
            tries: 0,
            missed: 0,
            whole,
        };
        for range in parts(&own.whole.text, PART) {
            let text = own.whole.text[range.clone()].to_owned();
            let at = own.whole.source(&range).start;
            let (then, cut) = known(book, spot, at);
            let scene = Scene::new(&then, &text);
            let mut doubts = ages::doubts(&scene);
            doubts.extend(looks::doubts(&scene));
            doubts.extend(dead::doubts(&scene));
            doubts.extend(spelt::doubts(&scene, is_word));
            let (facts, new) = facts(&then, cut, &text);
            let part = Part {
                facts,
                new,
                start: range.start,
                text: text.clone(),
            };
            let doubts = own.placed(&part, doubts);
            own.parts.push(part);
            put(&mut own.found, doubts);
        }
        own.skip();
        own
    }

    fn placed(&self, part: &Part, doubts: Vec<Doubt>) -> Vec<Doubt> {
        let own = doubts.into_iter().map(|own| {
            let at = own.at.start + part.start..own.at.end + part.start;
            Doubt {
                quote: self.whole.text[at.clone()].to_owned(),
                at: self.whole.source(&at),
                ..own
            }
        });
        own.collect()
    }

    fn skip(&mut self) {
        while self.now().is_some_and(|part| part.facts.is_empty()) {
            self.place += 1;
        }
    }

    fn now(&self) -> Option<&Part> {
        self.parts.get(self.place)
    }

    pub fn found(&self) -> &[Doubt] {
        &self.found
    }

    pub fn is_over(&self) -> bool {
        self.now().is_none()
    }

    pub fn missed(&self) -> usize {
        self.missed
    }

    pub fn count(&self) -> (usize, usize) {
        (self.place, self.parts.len())
    }

    pub fn ask(&self) -> Option<Errand> {
        let part = self.now()?;
        Some(match self.weighed.front() {
            None => Errand::new(ask::look(&part.facts, part.new, &part.text), LOOK),
            Some(doubt) => Errand::new(ask::weigh(&part.text, doubt), WEIGH),
        })
    }

    fn end_part(&mut self, doubts: Vec<Doubt>) {
        if let Some(part) = self.parts.get(self.place) {
            let doubts = self.placed(part, doubts);
            put(&mut self.found, doubts);
        }
        (self.place, self.tries) = (self.place + 1, 0);
        self.skip();
    }

    pub fn hear(&mut self, value: Option<&Value>) {
        let Some(part) = self.parts.get(self.place) else {
            return;
        };
        self.tries += 1;
        if value.is_none() && self.tries < TRIES {
            return;
        }
        self.tries = 0;
        if let Some(doubt) = self.weighed.pop_front() {
            let own = ask::weighed(doubt, value);
            if let Some(own) = &own {
                self.weighed.retain(|other| !other.is_near(&own.at));
            }
            self.kept.extend(own);
        } else if let Some(value) = value {
            let near = Near::new(&part.facts, part.new, &self.names);
            let (sure, open) = ask::found(&part.facts, &near, &part.text, value);
            (self.kept, self.weighed) = (sure, open.into());
        } else {
            self.missed += 1;
        }
        if self.weighed.is_empty() {
            let kept = std::mem::take(&mut self.kept);
            self.end_part(kept);
        }
    }

    pub fn stop(&mut self) {
        self.missed += self.parts.len() - self.place;
        if let Some(part) = self.now() {
            let kept = self.placed(part, self.kept.clone());
            put(&mut self.found, kept);
        }
        self.place = self.parts.len();
        self.weighed.clear();
        self.kept.clear();
    }
}
