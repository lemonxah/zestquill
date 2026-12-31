use super::{Order, What};
use crate::book::Book;
use crate::branches::{is_event, is_line};
use crate::notes::{Kind, Note};
use crate::points::{Point, Stand, walk};
use crate::words::{has_words, plain, short};
use std::collections::{HashMap, HashSet};

const NAME: usize = 90;
const ALIKE: usize = 4;

pub struct Item {
    pub what: What,
    pub name: String,
    pub when: String,
    pub chapter: Option<usize>,
    pub lines: Vec<u32>,
    pub is_history: bool,
    pub is_main: bool,
    pub is_written: bool,
    pub is_new: bool,
}

struct Facts<'a> {
    book: &'a Book,
    chapters: HashMap<u32, usize>,
    written: HashSet<u32>,
    passages: HashSet<u32>,
    lines: HashSet<u32>,
    more: HashMap<u32, &'a [u32]>,
}

struct Known {
    chapter: usize,
    name: Vec<String>,
    text: Vec<String>,
    stands: Option<Stand>,
}

fn is_same(one: &[String], two: &[String]) -> bool {
    let common = one.iter().filter(|word| two.contains(word)).count();
    let (least, most) = (one.len().min(two.len()), one.len().max(two.len()));
    !one.is_empty() && one == two || least >= ALIKE && common * 10 >= most * 8
}

impl Known {
    fn stands_for(&self, words: &[String]) -> bool {
        let is_part = self.name.len() > 1 && has_words(words, &self.name);
        is_part || is_same(&self.name, words) || is_same(&self.text, words)
    }
}

impl<'a> Facts<'a> {
    fn of(book: &'a Book) -> Self {
        let chapters = book.chapters.iter().enumerate();
        let chapters = chapters.map(|(place, own)| (own.id, place)).collect();
        let from: HashSet<u32> = book.notes.iter().filter_map(|note| note.from).collect();
        let shown = book.pieces.iter().filter(|piece| !piece.is_out);
        let shown = shown.filter(|piece| !piece.text.trim().is_empty());
        let passages = shown.clone().map(|piece| piece.id);
        let more = book.branches.events.iter();
        Self {
            book,
            chapters,
            written: shown.map(|piece| piece.chapter).collect(),
            passages: passages.filter(|id| from.contains(id)).collect(),
            lines: book
                .notes
                .iter()
                .filter(|own| is_line(own))
                .map(|own| own.id)
                .collect(),
            more: more.map(|own| (own.event, own.lines.as_slice())).collect(),
        }
    }

    fn lines_of(&self, own: impl Iterator<Item = u32>) -> Vec<u32> {
        let mut lines = Vec::new();
        for line in own.filter(|line| self.lines.contains(line)) {
            if !lines.contains(&line) {
                lines.push(line);
            }
        }
        lines
    }

    fn event(&self, note: &Note, stand: Option<Stand>) -> Item {
        let more = self.more.get(&note.id).copied().unwrap_or_default();
        let lines = note.touches.into_iter().chain(more.iter().copied());
        let has_passage = note.from.is_some_and(|id| self.passages.contains(&id));
        let has_text = note.chapter.is_some_and(|id| self.written.contains(&id));
        let is_history = note.kind == Kind::History;
        let name = if note.name.is_empty() {
            &note.text
        } else {
            &note.name
        };
        Item {
            what: What::Event(note.id),
            name: short(name, NAME),
            when: note.when.clone(),
            chapter: note.chapter.and_then(|id| self.chapters.get(&id).copied()),
            lines: if is_history {
                Vec::new()
            } else {
                self.lines_of(lines)
            },
            is_history,
            is_main: note.kind == Kind::Event,
            is_written: is_history
                || has_passage
                || stand.map_or(has_text, |stand| stand == Stand::Written),
            is_new: note.is_new,
        }
    }

    fn point(&self, point: &Point) -> Option<(usize, Vec<u32>)> {
        let chapter = *self.chapters.get(&point.chapter?)?;
        let lines = self.lines_of(point.lines.iter().copied());
        (!lines.is_empty()).then_some((chapter, lines))
    }

    fn known(&self) -> HashMap<u32, Known> {
        let events = self.book.notes.iter().filter(|note| is_event(note));
        let known = events.filter_map(|note| {
            let own = Known {
                chapter: *self.chapters.get(&note.chapter?)?,
                name: plain(&note.name),
                text: plain(&note.text),
                stands: None,
            };
            Some((note.id, own))
        });
        known.collect()
    }
}

fn mix(events: Vec<Item>, points: Vec<Item>) -> Vec<Item> {
    let after = |chapter: Option<usize>| {
        let place = |own: &dyn Fn(usize) -> bool| {
            let mut all = events.iter();
            all.rposition(|item| item.chapter.is_some_and(own))
        };
        let chapter = chapter.unwrap_or(usize::MAX);
        let last = place(&|own| own == chapter).or_else(|| place(&|own| own < chapter));
        let mut all = events.iter();
        let next = all.position(|item| item.chapter.is_some_and(|own| own > chapter));
        last.map(|last| last + 1).or(next).unwrap_or(events.len())
    };
    let mut points: Vec<(usize, Item)> = points
        .into_iter()
        .map(|point| (after(point.chapter), point))
        .collect();
    points.sort_by_key(|(place, _)| *place);
    let mut points = points.into_iter().peekable();
    let mut all = Vec::new();
    for (place, event) in events.into_iter().enumerate() {
        while let Some((_, point)) = points.next_if(|(own, _)| *own <= place) {
            all.push(point);
        }
        all.push(event);
    }
    all.extend(points.map(|(_, point)| point));
    all
}

pub fn items(book: &Book, order: Order) -> Vec<Item> {
    let facts = Facts::of(book);
    let planned = walk(&book.points).into_iter();
    let planned = planned.filter_map(|(_, point)| Some((point, facts.point(point)?)));
    let planned: Vec<_> = planned.collect();
    let mut known = if planned.is_empty() {
        HashMap::new()
    } else {
        facts.known()
    };
    let mut points = Vec::new();
    for (point, (chapter, lines)) in planned {
        let words = plain(&point.text);
        let own = known.values_mut().filter(|own| own.chapter == chapter);
        let own = own
            .filter(|own| own.stands_for(&words))
            .min_by_key(|own| own.name.len());
        if let Some(own) = own {
            own.stands = own.stands.or(Some(point.stand));
            continue;
        }
        points.push(Item {
            what: What::Point(point.id),
            name: short(&point.text, NAME),
            when: String::new(),
            chapter: Some(chapter),
            lines,
            is_history: false,
            is_main: false,
            is_written: point.stand == Stand::Written,
            is_new: false,
        });
    }
    let events = book.notes.iter().filter(|note| is_event(note));
    let stand = |id: u32| known.get(&id).and_then(|own| own.stands);
    let mut events: Vec<Item> = events
        .map(|note| facts.event(note, stand(note.id)))
        .collect();
    if order == Order::Happened {
        return mix(events, points);
    }
    events.append(&mut points);
    events
}
