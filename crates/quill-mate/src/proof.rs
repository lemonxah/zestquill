mod ages;
mod ask;
mod colours;
mod dead;
mod dies;
mod facts;
mod looks;
mod plainly;
#[cfg(test)]
mod real;
mod scene;
mod spelt;
#[cfg(test)]
mod tests;

pub use facts::Basis;

use crate::fellow::seen_from;
use crate::play::Errand;
use facts::{Fact, facts};
use plainly::Plainly;
use quill_book::pins::paragraphs;
use quill_book::words::count;
use quill_book::{Ask, Book};
use scene::Scene;
use serde_json::Value;
use std::ops::Range;

const PART: usize = 450;
const TRIES: u8 = 2;
const LOOK: u32 = 1000;
const WEIGH: u32 = 500;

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
}

pub struct Proof {
    whole: Plainly,
    parts: Vec<Part>,
    place: usize,
    found: Vec<Doubt>,
    weighed: Vec<Doubt>,
    tries: u8,
    missed: usize,
}

impl Doubt {
    fn is_near(&self, at: &Range<usize>) -> bool {
        self.at.start < at.end && at.start < self.at.end
    }
}

fn parts(text: &str) -> Vec<Range<usize>> {
    let mut all: Vec<Range<usize>> = Vec::new();
    let mut long = 0;
    for own in paragraphs(text).filter(|own| !text[own.clone()].trim().is_empty()) {
        let words = count(&text[own.clone()]);
        match all.last_mut().filter(|_| long + words <= PART) {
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

impl Proof {
    pub fn new(book: &Book, spot: Origin, source: &str, is_word: &dyn Fn(&str) -> bool) -> Self {
        let whole = Plainly::of(source);
        let mut own = Self {
            parts: Vec::new(),
            place: 0,
            found: Vec::new(),
            weighed: Vec::new(),
            tries: 0,
            missed: 0,
            whole,
        };
        for range in parts(&own.whole.text) {
            let text = own.whole.text[range.clone()].to_owned();
            let at = own.whole.source(&range).start;
            let (then, cut) = known(book, spot, at);
            let scene = Scene::new(&then, &text);
            let mut doubts = ages::doubts(&scene);
            doubts.extend(looks::doubts(&scene));
            doubts.extend(dead::doubts(&scene));
            doubts.extend(spelt::doubts(&scene, is_word));
            let part = Part {
                facts: facts(&then, cut, &text),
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
        Some(if self.weighed.is_empty() {
            Errand::new(ask::look(&part.facts, &part.text), LOOK)
        } else {
            Errand::new(ask::weigh(&part.text, &self.weighed), WEIGH)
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
        let is_weighing = !self.weighed.is_empty();
        let Some(value) = value else {
            self.tries += 1;
            if self.tries >= TRIES {
                self.missed += usize::from(!is_weighing);
                let doubts = std::mem::take(&mut self.weighed);
                self.end_part(doubts);
            }
            return;
        };
        self.tries = 0;
        if is_weighing {
            let doubts = std::mem::take(&mut self.weighed);
            return self.end_part(ask::weighed(doubts, value));
        }
        self.weighed = ask::found(&part.facts, &part.text, value);
        if self.weighed.is_empty() {
            self.end_part(Vec::new());
        }
    }

    pub fn stop(&mut self) {
        self.missed += self.parts.len() - self.place;
        self.place = self.parts.len();
        self.weighed.clear();
    }
}
