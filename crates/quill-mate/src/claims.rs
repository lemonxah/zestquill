mod article;
mod ask;
mod close;
#[cfg(test)]
mod real;
#[cfg(test)]
mod tests;
mod world;

use crate::play::Errand;
use crate::proof::parts;
use crate::proof::plainly::Plainly;
use quill_book::{Book, Right};
use serde_json::Value;
use std::ops::Range;
use world::World;

pub const MOST: usize = 6;
const PART: usize = 900;
const TRIES: u8 = 2;
const NAME: u32 = 900;
const COMPARE: u32 = 260;
const AGAIN: f32 = 0.4;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    pub title: String,
    pub text: String,
    pub link: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Verdict {
    #[default]
    Open,
    Agrees,
    Differs,
    Silent,
    Missing,
    Failed(String),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Claim {
    pub at: Range<usize>,
    pub quote: String,
    pub claim: String,
    pub topic: String,
    pub is_on: bool,
    pub page: Option<Page>,
    pub says: String,
    pub why: String,
    pub verdict: Verdict,
    sentence: String,
    lines: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Naming,
    Choosing,
    Looking,
    Comparing,
    Over,
}

pub struct Claims {
    whole: Plainly,
    world: World,
    cleared: Vec<Right>,
    parts: Vec<Range<usize>>,
    read: usize,
    missed: usize,
    tries: u8,
    stage: Stage,
    all: Vec<Claim>,
    before: Vec<Claim>,
    wanted: Vec<String>,
    got: usize,
}

impl Claims {
    pub fn new(book: &Book, source: &str) -> Self {
        let whole = Plainly::of(source);
        let parts = parts(&whole.text, PART);
        let right = book.cleared.right.iter();
        Self {
            world: World::of(book, &whole.text),
            cleared: right.filter(|own| !own.topic.is_empty()).cloned().collect(),
            stage: if parts.is_empty() {
                Stage::Over
            } else {
                Stage::Naming
            },
            whole,
            parts,
            read: 0,
            missed: 0,
            tries: 0,
            all: Vec::new(),
            before: Vec::new(),
            wanted: Vec::new(),
            got: 0,
        }
    }

    pub fn after(mut self, old: &Self) -> Self {
        let known = if old.all.is_empty() {
            &old.before
        } else {
            &old.all
        };
        self.before.clone_from(known);
        self
    }

    pub fn all(&self) -> &[Claim] {
        &self.all
    }

    pub fn stage(&self) -> Stage {
        self.stage
    }

    pub fn missed(&self) -> usize {
        self.missed
    }

    pub fn unread(&self) -> usize {
        self.parts.len() - self.read
    }

    pub fn count(&self) -> (usize, usize) {
        match self.stage {
            Stage::Looking => (self.got, self.wanted.len()),
            Stage::Comparing | Stage::Over => {
                let own = self.all.iter().filter(|own| own.page.is_some());
                let open = own.clone().filter(|own| own.verdict == Verdict::Open);
                let all = own.count();
                (all - open.count(), all)
            }
            _ => (self.read, self.parts.len()),
        }
    }

    fn room(&self) -> usize {
        let left = self.parts.len() - self.read;
        (MOST - self.all.len()).div_ceil(left.max(1))
    }

    fn open(&self) -> Option<usize> {
        let is_open = |own: &Claim| own.page.is_some() && own.verdict == Verdict::Open;
        self.all.iter().position(is_open)
    }

    fn errand(&self, asked: ask::Asked, length: u32) -> Errand {
        let heat = if self.tries > 0 { AGAIN } else { 0.0 };
        Errand {
            heat,
            ..Errand::new(asked, length)
        }
    }

    pub fn ask(&self) -> Option<Errand> {
        match self.stage {
            Stage::Naming => {
                let text = &self.whole.text[self.parts.get(self.read)?.clone()];
                let asked = ask::name(&self.world, text, self.room());
                Some(self.errand(asked, NAME))
            }
            Stage::Comparing => {
                let asked = ask::compare(&self.all[self.open()?]);
                Some(self.errand(asked, COMPARE))
            }
            _ => None,
        }
    }

    pub fn hear(&mut self, value: Option<&Value>) {
        if value.is_none() {
            self.tries += 1;
            if self.tries < TRIES {
                return;
            }
        }
        self.tries = 0;
        match self.stage {
            Stage::Naming => self.named(value),
            Stage::Comparing => self.compared(value),
            _ => {}
        }
    }

    fn named(&mut self, value: Option<&Value>) {
        let Some(part) = self.parts.get(self.read).cloned() else {
            return;
        };
        let room = self.room();
        let text = &self.whole.text[part.clone()];
        let new = value.map_or(Vec::new(), |value| ask::named(&self.world, text, value));
        self.missed += usize::from(value.is_none());
        let mut left = room;
        for own in new {
            let at = own.at.start + part.start..own.at.end + part.start;
            let source = self.whole.source(&at);
            let quote = self.whole.text[at].to_owned();
            let is_near =
                |known: &Claim| known.at.start < source.end && source.start < known.at.end;
            let is_same = |known: &Claim| {
                let is_told = known.claim == own.claim && own.claim != own.sentence;
                is_near(known) || is_told || known.quote == quote
            };
            let is_right = self.cleared.iter().any(|known| known.has_words_of(&quote));
            if left == 0 || is_right || self.all.iter().any(is_same) {
                continue;
            }
            left -= 1;
            let before = self.before.iter().find(|known| known.quote == quote);
            let topic = before.map(|known| known.topic.clone());
            self.all.push(Claim {
                at: source,
                quote,
                topic: topic.unwrap_or(own.topic),
                is_on: before.is_none_or(|known| known.is_on),
                ..own
            });
        }
        self.read += 1;
        if self.read == self.parts.len() || self.all.len() >= MOST {
            self.all.sort_by_key(|own| own.at.start);
            self.stage = if self.all.is_empty() {
                Stage::Over
            } else {
                Stage::Choosing
            };
        }
    }

    fn compared(&mut self, value: Option<&Value>) {
        let Some(place) = self.open() else {
            return;
        };
        let own = &mut self.all[place];
        match value {
            Some(value) => ask::compared(own, value),
            None => own.verdict = Verdict::Failed("The model gave no answer.".into()),
        }
        self.go_on();
    }

    fn go_on(&mut self) {
        self.stage = match self.open() {
            Some(_) => Stage::Comparing,
            None => Stage::Over,
        };
    }

    pub fn tick(&mut self, place: usize) {
        if let Some(own) = self.all.get_mut(place) {
            own.is_on = !own.is_on;
        }
    }

    pub fn name(&mut self, place: usize, topic: String) {
        if let Some(own) = self.all.get_mut(place) {
            own.topic = topic;
        }
    }

    pub fn topics(&self) -> Vec<String> {
        let mut topics: Vec<String> = Vec::new();
        for own in self.all.iter().filter(|own| own.is_on) {
            let topic = own.topic.trim();
            if !topic.is_empty() && !topics.iter().any(|known| known == topic) {
                topics.push(topic.to_owned());
            }
        }
        topics
    }

    pub fn look_up(&mut self) -> Vec<String> {
        if self.stage != Stage::Choosing {
            return Vec::new();
        }
        self.wanted = self.topics();
        if !self.wanted.is_empty() {
            (self.stage, self.got) = (Stage::Looking, 0);
            for own in &mut self.all {
                own.is_on &= !own.topic.trim().is_empty();
            }
        }
        let mut wanted = self.wanted.clone();
        wanted.retain(|topic| match self.page_before(topic) {
            Some(page) => {
                self.found(topic, &Ok(Some(page)));
                false
            }
            None => true,
        });
        wanted
    }

    fn page_before(&self, topic: &str) -> Option<Page> {
        let mut known = self.before.iter().filter(|own| own.topic.trim() == topic);
        known.find_map(|own| own.page.clone())
    }

    pub fn found(&mut self, topic: &str, page: &Result<Option<Page>, String>) {
        if self.stage != Stage::Looking || !self.wanted.iter().any(|known| known == topic) {
            return;
        }
        let is_wanted = |own: &&mut Claim| own.is_on && own.topic.trim() == topic;
        for own in self.all.iter_mut().filter(is_wanted) {
            match page {
                Ok(Some(page)) => {
                    own.lines = ask::read(own, page);
                    if own.lines.is_empty() {
                        own.verdict = Verdict::Silent;
                    }
                    own.page = Some(page.clone());
                }
                Ok(None) => own.verdict = Verdict::Missing,
                Err(why) => own.verdict = Verdict::Failed(why.clone()),
            }
        }
        self.got += 1;
        if self.got == self.wanted.len() {
            self.go_on();
        }
    }

    pub fn stop(&mut self) {
        self.stage = Stage::Over;
    }
}
