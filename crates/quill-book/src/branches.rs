use crate::book::Book;
use crate::files::Loose;
use crate::notes::{Kind, Note, State};
use crate::points::Point;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[cfg(test)]
mod tests;

const MOST: usize = 20_000;
const MOST_TOUCHED: usize = 40;
const NEW: &str = "New storyline";

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Fork {
    pub event: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    #[serde(flatten)]
    pub more: Loose,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Touch {
    pub event: u32,
    pub lines: Vec<u32>,
    #[serde(flatten)]
    pub more: Loose,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Branch {
    pub line: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub leaves: Option<Fork>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub joins: Option<Fork>,
    pub is_idea: bool,
    #[serde(flatten)]
    pub more: Loose,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Branches {
    pub events: Vec<Touch>,
    pub lines: Vec<Branch>,
    #[serde(flatten)]
    pub more: Loose,
}

impl Branch {
    fn is_empty(&self) -> bool {
        self.leaves.is_none() && self.joins.is_none() && !self.is_idea && self.more.is_empty()
    }
}

impl Branches {
    pub fn is_empty(&self) -> bool {
        self.events.is_empty() && self.lines.is_empty() && self.more.is_empty()
    }

    pub fn checked(mut self) -> Self {
        self.events.truncate(MOST);
        self.lines.truncate(MOST);
        for own in &mut self.events {
            own.lines.truncate(MOST_TOUCHED);
        }
        self
    }

    pub fn of(&self, line: u32) -> Option<&Branch> {
        self.lines.iter().find(|own| own.line == line)
    }

    pub fn is_idea(&self, line: u32) -> bool {
        self.of(line).is_some_and(|own| own.is_idea)
    }

    fn change(&mut self, line: u32, change: impl FnOnce(&mut Branch)) {
        let place = self.lines.iter().position(|own| own.line == line);
        let place = place.unwrap_or_else(|| {
            self.lines.push(Branch {
                line,
                ..Branch::default()
            });
            self.lines.len() - 1
        });
        change(&mut self.lines[place]);
        self.lines.retain(|own| !own.is_empty());
    }

    fn touch(&mut self, event: u32, lines: Vec<u32>) {
        match self.events.iter_mut().find(|own| own.event == event) {
            Some(own) => own.lines = lines,
            None => self.events.push(Touch {
                event,
                lines,
                ..Touch::default()
            }),
        }
        let is_kept = |own: &Touch| !own.lines.is_empty() || !own.more.is_empty();
        self.events.retain(is_kept);
    }

    pub fn forget(&mut self, id: u32) {
        self.events.retain(|own| own.event != id);
        self.lines.retain(|own| own.line != id);
        for own in &mut self.events {
            own.lines.retain(|line| *line != id);
        }
        let is_there = |fork: &Fork| fork.event != id && fork.line != Some(id);
        for own in &mut self.lines {
            own.leaves = own.leaves.take().filter(is_there);
            own.joins = own.joins.take().filter(is_there);
        }
        self.lines.retain(|own| !own.is_empty());
    }
}

pub fn is_event(note: &Note) -> bool {
    matches!(note.kind, Kind::Event | Kind::Minor | Kind::History) && note.over.is_none()
}

pub fn is_line(note: &Note) -> bool {
    note.kind.is_line() && note.over.is_none()
}

fn add_lines(points: &[Point], used: &mut BTreeSet<u32>) {
    for point in points {
        used.extend(&point.lines);
        add_lines(&point.points, used);
    }
}

impl Book {
    pub(crate) fn make_own(&mut self, note: u32) {
        let notes = self.notes.iter_mut().filter(|own| own.id == note);
        notes.for_each(|own| own.is_own = true);
    }

    fn has(&self, id: u32, is_wanted: fn(&Note) -> bool) -> bool {
        self.notes.iter().any(|own| own.id == id && is_wanted(own))
    }

    pub(crate) fn used_lines(&self, stays: impl Fn(&Note) -> bool) -> BTreeSet<u32> {
        let mut used = BTreeSet::new();
        for note in self.notes.iter().filter(|note| stays(note)) {
            used.extend(self.touched(note.id));
        }
        let forks = self.branches.lines.iter();
        for fork in forks.flat_map(|own| own.leaves.iter().chain(&own.joins)) {
            used.extend(fork.line);
            used.insert(fork.event);
        }
        used.extend(self.branches.lines.iter().map(|own| own.line));
        add_lines(&self.points, &mut used);
        used
    }

    pub fn touched(&self, event: u32) -> Vec<u32> {
        let own = self.notes.iter().find(|note| note.id == event);
        let first = own.and_then(|note| note.touches);
        let more = self.branches.events.iter().find(|own| own.event == event);
        let more = more.into_iter().flat_map(|own| own.lines.iter().copied());
        let mut lines = Vec::new();
        for line in first.into_iter().chain(more) {
            if !lines.contains(&line) && self.has(line, is_line) {
                lines.push(line);
            }
        }
        lines
    }

    pub fn touch_lines(&mut self, event: u32, lines: &[u32]) -> bool {
        if !self.has(event, is_event) {
            return false;
        }
        let mut known: Vec<u32> = Vec::new();
        for line in lines {
            if !known.contains(line) && self.has(*line, is_line) {
                known.push(*line);
            }
        }
        known.truncate(MOST_TOUCHED);
        let first = known.first().copied();
        if let Some(note) = self.notes.iter_mut().find(|note| note.id == event) {
            note.touches = first;
        }
        let more = known.into_iter().skip(1).collect();
        self.branches.touch(event, more);
        true
    }

    pub fn touch_line(&mut self, event: u32, line: u32, is_in: bool) -> bool {
        let mut lines = self.touched(event);
        lines.retain(|own| *own != line);
        if is_in {
            lines.push(line);
        }
        self.make_own(event);
        self.touch_lines(event, &lines)
    }

    fn fork(&self, line: u32, event: u32, other: Option<u32>) -> Option<Fork> {
        let is_other = other.is_none_or(|other| other != line && self.has(other, is_line));
        let is_known = self.has(line, is_line) && self.has(event, is_event);
        (is_known && is_other).then(|| Fork {
            event,
            line: other,
            ..Fork::default()
        })
    }

    pub fn leave_at(&mut self, line: u32, event: u32, from: Option<u32>) -> bool {
        let fork = self.fork(line, event, from);
        let is_known = fork.is_some();
        if is_known {
            self.branches.change(line, |own| own.leaves = fork);
        }
        is_known
    }

    pub fn join_at(&mut self, line: u32, event: u32, to: Option<u32>) -> bool {
        let fork = self.fork(line, event, to);
        let is_known = fork.is_some();
        if is_known {
            self.branches.change(line, |own| own.joins = fork);
        }
        is_known
    }

    pub fn leave_nowhere(&mut self, line: u32) {
        self.branches.change(line, |own| own.leaves = None);
    }

    pub fn join_nowhere(&mut self, line: u32) {
        self.branches.change(line, |own| own.joins = None);
    }

    pub fn set_idea(&mut self, line: u32, is_idea: bool) {
        if self.has(line, is_line) {
            self.branches.change(line, |own| own.is_idea = is_idea);
        }
    }

    pub fn branch_off(&mut self, event: u32) -> Option<u32> {
        if !self.has(event, is_event) {
            return None;
        }
        let from = self.touched(event).first().copied();
        let line = self.note(Note {
            state: State::Open,
            is_own: true,
            ..Note::new(Kind::Side, NEW, "")
        });
        self.leave_at(line, event, from);
        Some(line)
    }

    pub fn order_event(&mut self, id: u32, other: u32, is_after: bool) -> bool {
        let known = self.notes.iter().find(|note| note.id == id);
        let Some((kind, section)) = known.map(|note| (note.kind, note.section.clone())) else {
            return false;
        };
        let is_moved = self.place_note(id, other, is_after);
        if let Some(note) = self.notes.iter_mut().find(|note| note.id == id) {
            (note.kind, note.section) = (kind, section);
        }
        is_moved
    }
}
