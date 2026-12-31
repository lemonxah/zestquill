use crate::book::{Book, Piece};
use crate::branches::Branches;
use crate::cast::{Card, Owner, Stage};
use crate::notes::{Kind, Note};
use crate::points::{Point, Stand};
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Until {
    Start,
    Piece(u32),
    End,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Moment {
    pub chapter: u32,
    pub until: Until,
}

struct Line {
    orders: BTreeMap<u32, usize>,
    now: usize,
    count: usize,
}

impl Moment {
    pub fn end_of(chapter: u32) -> Self {
        Self {
            chapter,
            until: Until::End,
        }
    }
}

impl Line {
    fn of(book: &Book, moment: Moment) -> Self {
        let orders = book.chapters.iter().enumerate();
        let orders: BTreeMap<u32, usize> = orders.map(|(place, own)| (own.id, place)).collect();
        let now = orders.get(&moment.chapter).copied();
        let count = match moment.until {
            Until::Start => 0,
            Until::End => usize::MAX,
            Until::Piece(id) => {
                let own = book.pieces[book.range(moment.chapter)].iter();
                let place = own.clone().position(|piece| piece.id == id);
                place.map_or(usize::MAX, |place| place + 1)
            }
        };
        Self {
            now: now.unwrap_or(orders.len()),
            orders,
            count,
        }
    }

    fn has_reached(&self, chapter: u32) -> bool {
        let order = self.orders.get(&chapter);
        order.is_some_and(|order| *order <= self.now)
    }
}

fn points(points: &[Point], line: &Line) -> Vec<Point> {
    let known = points.iter().filter_map(|point| {
        let inside = self::points(&point.points, line);
        let is_told = match point.chapter {
            Some(chapter) => line.has_reached(chapter),
            None => false,
        };
        (is_told || !inside.is_empty()).then(|| Point {
            stand: if is_told { point.stand } else { Stand::Open },
            points: inside,
            ..point.clone()
        })
    });
    known.collect()
}

fn is_known(note: &Note, line: &Line, told: &BTreeSet<u32>) -> bool {
    if let Some(from) = note.from {
        return told.contains(&from);
    }
    match (note.kind, note.chapter) {
        (_, Some(chapter)) => line.has_reached(chapter),
        (Kind::Event | Kind::Minor, None) => false,
        _ => true,
    }
}

fn stage(book: &Book, before: &[Arc<Piece>], after: &[Arc<Piece>], moment: Moment) -> Stage {
    let is_live = moment == Moment::end_of(book.now);
    let next = after.iter().find(|piece| piece.chapter == moment.chapter);
    let next = next.filter(|_| !is_live);
    let kept = next.and_then(|piece| book.kept.iter().find(|(id, _)| *id == piece.id));
    let mut stage = book.stage.clone();
    if let Some((_, then)) = kept {
        stage.back_to(then, before, after);
        return stage;
    }
    if moment.chapter != book.now || next.is_some() {
        let here = before.last().map(|piece| piece.here.as_slice());
        let here = here.unwrap_or_default();
        for card in &mut stage.cast {
            card.is_here = card.owner == Owner::Writer || here.contains(&card.name);
        }
        stage.place.clear();
    }
    let names = |pieces: &[Arc<Piece>]| -> BTreeSet<String> {
        let names = pieces
            .iter()
            .flat_map(|piece| piece.here.iter().chain(&piece.speakers));
        names.cloned().collect()
    };
    let (known, later) = (names(before), names(after));
    let is_known = |card: &Card| {
        let is_hers = card.is_kept || card.owner != Owner::Shared;
        is_hers || known.contains(&card.name) || !later.contains(&card.name)
    };
    stage.cast.retain(is_known);
    let own = before
        .iter()
        .filter(|piece| piece.chapter == moment.chapter);
    let own: Vec<Arc<Piece>> = own.cloned().collect();
    let near = names(&own);
    for card in stage
        .cast
        .iter_mut()
        .filter(|own| !near.contains(&own.name))
    {
        card.place.clear();
    }
    stage
}

impl Book {
    pub fn moment(&self) -> Moment {
        Moment::end_of(self.now)
    }

    pub fn play_in(&mut self, chapter: u32) -> bool {
        if self.chapter(chapter).is_none() || self.now == chapter && self.play.is_none() {
            return false;
        }
        self.go_to(chapter);
        self.play = None;
        self.kept.clear();
        self.meet_here();
        self.stage.place.clear();
        true
    }

    pub fn moment_before(&self, id: u32) -> Option<Moment> {
        let place = self.place_of(id)?;
        let chapter = self.pieces[place].chapter;
        let before = place.checked_sub(1).map(|before| &self.pieces[before]);
        let before = before.filter(|piece| piece.chapter == chapter);
        Some(Moment {
            chapter,
            until: before.map_or(Until::Start, |piece| Until::Piece(piece.id)),
        })
    }

    pub fn at(&self, moment: Moment) -> Cow<'_, Self> {
        let line = Line::of(self, moment);
        let own = self.range(moment.chapter);
        let is_told = |place: usize, piece: &Piece| {
            let order = line.orders.get(&piece.chapter);
            order.is_some_and(|order| match order.cmp(&line.now) {
                std::cmp::Ordering::Less => true,
                std::cmp::Ordering::Equal => place - own.start < line.count,
                std::cmp::Ordering::Greater => false,
            })
        };
        let pieces = self.pieces.iter().enumerate();
        let (before, after): (Vec<_>, Vec<_>) =
            pieces.partition(|(place, piece)| is_told(*place, piece));
        let is_inside = !self.later().is_empty();
        let is_end = after.is_empty() && !is_inside && line.now + 1 >= self.chapters.len();
        if is_end && moment.chapter == self.now {
            return Cow::Borrowed(self);
        }
        let bare = |pieces: Vec<(usize, &Arc<Piece>)>| -> Vec<Arc<Piece>> {
            pieces.into_iter().map(|(_, piece)| piece.clone()).collect()
        };
        let (mut before, mut after) = (bare(before), bare(after));
        after.extend(self.later().iter().cloned());
        before.sort_by_key(|piece| line.orders.get(&piece.chapter).copied());
        let ids: BTreeSet<u32> = before.iter().map(|piece| piece.id).collect();
        let mut book = self.clone();
        (book.now, book.chats, book.kept) = (moment.chapter, Vec::new(), Vec::new());
        (book.pads, book.held, book.play) = (Vec::new(), None, None);
        book.stage = stage(self, &before, &after, moment);
        book.stage
            .grow_like(&self.stage, |from| ids.contains(&from));
        book.pieces = before;
        if is_end {
            return Cow::Owned(book);
        }
        book.chapters.truncate(line.now + 1);
        let count = book.range(book.now).len();
        book.cut_sums(book.now, count);
        if let Some(chapter) = book
            .chapter_mut(moment.chapter)
            .filter(|_| count < own.len())
        {
            chapter.tail.clear();
        }
        book.notes.retain(|note| is_known(note, &line, &ids));
        for note in &mut book.notes {
            note.over = note.over.filter(|by| ids.contains(by));
            note.steps.retain(|step| ids.contains(&step.from));
        }
        book.points = points(&self.points, &line);
        (book.idea.middle, book.idea.end) = (String::new(), String::new());
        (book.thoughts, book.remarks) = (Vec::new(), Vec::new());
        book.branches = Branches::default();
        Cow::Owned(book)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::samples::{LATER, long};

    fn shown(book: &Book) -> String {
        format!(
            "{:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?}",
            book.pieces,
            book.chapters,
            book.notes
                .iter()
                .filter(|note| !note.is_over())
                .collect::<Vec<_>>(),
            book.points,
            book.idea,
            book.stage,
            book.thoughts,
            book.chats
        )
    }

    #[test]
    fn at_a_place_nothing_later_is_known() {
        let mut book = long();
        for now in [20, 1] {
            let id = book.chapters[now - 1].id;
            book.go_to(id);
            for at in 1..=20 {
                let then = book.at(Moment::end_of(book.chapters[at - 1].id));
                assert_eq!(then.chapters.len(), at);
                let text = shown(&then);
                for (chapter, words) in LATER {
                    let is_told = text.contains(words);
                    assert_eq!(is_told, at >= chapter, "{words} at {at}, now {now}");
                }
            }
        }
    }

    #[test]
    fn the_end_of_the_book_is_the_book_itself() {
        let book = long();
        assert!(matches!(book.at(book.moment()), Cow::Borrowed(_)));
        let first = book.chapters[0].id;
        let then = book.at(Moment::end_of(first));
        assert_eq!(
            (then.now, then.pieces.len()),
            (first, book.range(first).len())
        );
        let here: Vec<&str> = then.stage.here().map(|card| card.name.as_str()).collect();
        assert_eq!(here, ["Jem", "Mara", "Tobin"]);
        assert_eq!(then.stage.place, "");
    }

    #[test]
    fn who_plays_in_an_earlier_chapter_meets_the_people_of_that_time() {
        let mut book = long();
        let ids: Vec<u32> = book.chapters.iter().map(|own| own.id).collect();
        let here = |book: &Book| -> Vec<String> {
            let here = book.stage.here().map(|card| card.name.clone());
            here.collect()
        };
        let last = here(&book);
        assert!(!last.contains(&"Tobin".to_owned()));
        assert!(book.play_in(ids[0]) && !book.play_in(ids[0]));
        assert_eq!(here(&book), ["Jem", "Mara", "Tobin"]);
        assert_eq!(book.stage.place, "");
        assert!(book.play_in(ids[19]));
        assert_eq!(here(&book), last);
    }

    #[test]
    fn a_place_can_lie_inside_a_chapter() {
        let mut book = crate::samples::book();
        for (place, text) in ["Jem opens the door.", "Rook comes in.", "Rook leaves."]
            .into_iter()
            .enumerate()
        {
            book.add(crate::By::Writer, text, Vec::new());
            book.stage.place = format!("room {place}");
        }
        let id = book.pieces[2].id;
        let then = book.at(book.moment_before(id).unwrap());
        assert_eq!(
            (then.pieces.len(), then.stage.place.as_str()),
            (2, "room 1")
        );
        let id = book.pieces[0].id;
        let then = book.at(book.moment_before(id).unwrap());
        assert_eq!(
            (then.pieces.len(), then.stage.place.as_str()),
            (0, "the old inn")
        );
    }
}
