use super::items::Item;
use super::{Lane, Row, What};
use crate::book::Book;
use crate::branches::is_line;
use crate::notes::{Kind, Note, State};
use crate::words::short;
use std::collections::{HashMap, HashSet};

const NAME: usize = 80;

pub struct Places {
    lanes: HashMap<u32, usize>,
    pub loose: usize,
}

impl Places {
    pub fn line(&self, id: u32) -> Option<usize> {
        self.lanes.get(&id).copied()
    }

    pub fn of(&self, item: &Item) -> Vec<usize> {
        if item.is_history {
            return vec![0];
        }
        let mut lanes: Vec<usize> = item.lines.iter().filter_map(|id| self.line(*id)).collect();
        if lanes.is_empty() {
            lanes.push(self.loose);
        }
        lanes
    }
}

struct Family<'a> {
    sides: Vec<&'a Note>,
    parents: HashMap<u32, (Option<u32>, usize)>,
    seen: HashSet<u32>,
}

impl<'a> Family<'a> {
    fn of(book: &'a Book, items: &[Item]) -> Self {
        let sides = book.notes.iter().filter(|own| is_line(own));
        let places = items.iter().enumerate();
        let places: HashMap<What, usize> = places.map(|(at, item)| (item.what, at)).collect();
        let parents = book.branches.lines.iter().filter_map(|own| {
            let fork = own.leaves.as_ref()?;
            let at = *places.get(&What::Event(fork.event))?;
            let home = fork.line.or(items[at].lines.first().copied());
            Some((own.line, (home, at)))
        });
        Self {
            sides: sides.filter(|own| own.kind == Kind::Side).collect(),
            parents: parents.collect(),
            seen: HashSet::new(),
        }
    }

    fn children(&self, parent: Option<u32>) -> Vec<&'a Note> {
        let own = self.sides.iter().copied().filter(|side| {
            let home = self.parents.get(&side.id).and_then(|(home, _)| *home);
            home == parent
        });
        let mut own: Vec<&Note> = own.collect();
        own.sort_by_key(|side| self.parents.get(&side.id).map_or(0, |(_, at)| *at));
        own
    }

    fn add(&mut self, side: &'a Note, all: &mut Vec<&'a Note>) {
        let mut waiting = vec![side];
        while let Some(own) = waiting.pop() {
            if self.seen.insert(own.id) {
                all.push(own);
                waiting.extend(self.children(Some(own.id)).into_iter().rev());
            }
        }
    }

    fn ordered(mut self, mains: &[&Note]) -> Vec<&'a Note> {
        let mut all = Vec::new();
        for main in mains.iter().rev() {
            for side in self.children(Some(main.id)) {
                self.add(side, &mut all);
            }
        }
        for side in self.children(None) {
            self.add(side, &mut all);
        }
        for side in self.sides.clone() {
            self.add(side, &mut all);
        }
        all
    }
}

fn plain(row: Row, name: &str) -> Lane {
    Lane {
        row,
        name: name.into(),
        state: State::Open,
        is_main: false,
        is_idea: false,
        colour: 0,
        stretch: None,
    }
}

pub fn rows(book: &Book, items: &[Item]) -> (Vec<Lane>, Places) {
    let mains = book.notes.iter().filter(|own| is_line(own));
    let mains: Vec<&Note> = mains.filter(|own| own.kind == Kind::Main).collect();
    let sides = Family::of(book, items).ordered(&mains);
    let mut ids: Vec<u32> = mains.iter().chain(&sides).map(|own| own.id).collect();
    ids.sort_unstable();
    let mut lanes = Vec::new();
    if items.iter().any(|item| item.is_history) {
        lanes.push(plain(Row::History, "History of the world"));
    }
    let mut places = HashMap::new();
    for own in mains.iter().chain(&sides) {
        places.insert(own.id, lanes.len());
        let name = if own.name.is_empty() {
            &own.text
        } else {
            &own.name
        };
        let name = short(name, NAME);
        lanes.push(Lane {
            row: Row::Line(own.id),
            name: if name.is_empty() {
                "Without a name".into()
            } else {
                name
            },
            state: own.state,
            is_main: own.kind == Kind::Main,
            is_idea: book.branches.is_idea(own.id),
            colour: ids.binary_search(&own.id).unwrap_or(0),
            stretch: None,
        });
    }
    let loose = lanes.len();
    lanes.push(plain(Row::Loose, "No storyline"));
    let places = Places {
        lanes: places,
        loose,
    };
    (lanes, places)
}
