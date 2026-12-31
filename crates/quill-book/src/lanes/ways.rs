use super::items::Item;
use super::rows::Places;
use super::{BEND, Bend, End, Lane, Mark, Stretch, What};
use crate::book::Book;
use crate::branches::Fork;
use crate::notes::State;
use std::collections::HashMap;

const STUB: f32 = 70.0;
pub const TAIL: f32 = 22.0;

pub struct Joint {
    pub own: usize,
    pub other: usize,
    pub event: u32,
    pub is_start: bool,
}

pub fn joints(book: &Book, items: &[Item], places: &Places) -> Vec<Joint> {
    let homes = items.iter().map(|item| (item.what, places.of(item)[0]));
    let homes: HashMap<What, usize> = homes.collect();
    let joint = |line: u32, fork: &Fork, is_start: bool| {
        let own = places.line(line)?;
        let home = *homes.get(&What::Event(fork.event))?;
        let other = match fork.line {
            Some(line) => places.line(line)?,
            None => home,
        };
        (other != own).then_some(Joint {
            own,
            other,
            event: fork.event,
            is_start,
        })
    };
    let mut all = Vec::new();
    for own in &book.branches.lines {
        let leaves = own.leaves.as_ref();
        all.extend(leaves.and_then(|fork| joint(own.line, fork, true)));
        let joins = own.joins.as_ref();
        all.extend(joins.and_then(|fork| joint(own.line, fork, false)));
    }
    all
}

pub fn make_room(marks: &mut [Mark], lanes: usize, wide: f32) {
    let mut next = vec![wide; lanes];
    let mut order: Vec<usize> = (0..marks.len()).collect();
    order.sort_by(|one, two| marks[*two].x.total_cmp(&marks[*one].x));
    for place in order {
        let mark = &mut marks[place];
        mark.room = next[mark.lane] - mark.x;
        for lane in mark.others.iter().chain([&mark.lane]) {
            next[*lane] = mark.x;
        }
    }
}

pub fn bends(joints: &[Joint], marks: &[Mark]) -> Vec<Bend> {
    let at: HashMap<What, &Mark> = marks.iter().map(|mark| (mark.what, mark)).collect();
    let mut bends: Vec<Bend> = Vec::new();
    for joint in joints {
        let Some(mark) = at.get(&What::Event(joint.event)) else {
            continue;
        };
        let own = marks.iter();
        let own = own.filter(|own| own.lane == joint.own || own.others.contains(&joint.own));
        let far = joint.own.abs_diff(joint.other).saturating_sub(1) as f32;
        let long = BEND * (1.0 + 0.3 * far).min(2.4);
        let is_before = (mark.lane == joint.own) == joint.is_start;
        let x = if is_before {
            let last = own.map(|own| own.x).filter(|x| *x < mark.x);
            let last = last.max_by(f32::total_cmp).unwrap_or(0.0);
            (last.max(mark.x - long), mark.x)
        } else {
            let next = own.map(|own| own.x).filter(|x| *x > mark.x);
            let next = next.min_by(f32::total_cmp).unwrap_or(f32::MAX);
            (mark.x, next.min(mark.x + long))
        };
        let (from, until) = if joint.is_start {
            (joint.other, joint.own)
        } else {
            (joint.own, joint.other)
        };
        let mut bend = Bend {
            own: joint.own,
            other: joint.other,
            event: joint.event,
            from: (x.0, from),
            until: (x.1, until),
            is_start: joint.is_start,
        };
        let start = bends.last_mut();
        let start = start.filter(|start| start.own == bend.own && !bend.is_start);
        if let Some(start) = start
            && start.until.0 > bend.from.0
            && start.from.0 < bend.until.0
        {
            let middle = f32::midpoint(start.from.0, bend.until.0);
            (start.until.0, bend.from.0) = (middle, middle);
        }
        bends.push(bend);
    }
    bends
}

pub fn stretch(lanes: &mut [Lane], marks: &[Mark], bends: &[Bend]) {
    let mut ends: Vec<Option<(f32, f32)>> = vec![None; lanes.len()];
    let mut reach = |lane: usize, x: f32| {
        let (from, until) = ends[lane].unwrap_or((x, x));
        ends[lane] = Some((from.min(x), until.max(x)));
    };
    for mark in marks {
        reach(mark.lane, mark.x);
        mark.others.iter().for_each(|lane| reach(*lane, mark.x));
    }
    for bend in bends {
        reach(bend.from.1, bend.from.0);
        reach(bend.until.1, bend.until.0);
    }
    for (place, lane) in lanes.iter_mut().enumerate() {
        let (super::Row::Line(_), Some((from, until))) = (lane.row, ends[place]) else {
            continue;
        };
        let has_joined = bends.iter().any(|bend| bend.own == place && !bend.is_start);
        let is_bare = from >= until;
        let (until, end) = match lane.state {
            _ if has_joined => (until, End::Joined),
            State::Closed => (until + TAIL, End::Closed),
            _ if is_bare => (until + STUB, End::Open),
            _ => (until, End::Open),
        };
        lane.stretch = Some(Stretch { from, until, end });
    }
}
