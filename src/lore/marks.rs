use super::{Phase, Reader};
use crate::app::project::Project;
use quill_mate::lore::{Clash, Found, Lore, Sort, Spot, Target};
use std::collections::HashMap;

pub struct Group {
    pub name: &'static str,
    pub sorts: &'static [Sort],
}

pub const UNSORTED: usize = GROUPS.len();
pub const GROUPS: [Group; 13] = [
    Group {
        name: "The book itself",
        sorts: &[Sort::Genre, Sort::Idea, Sort::About, Sort::Tone],
    },
    Group {
        name: "Characters",
        sorts: &[Sort::Person],
    },
    Group {
        name: "Places",
        sorts: &[Sort::Place],
    },
    Group {
        name: "Peoples and groups",
        sorts: &[Sort::Group],
    },
    Group {
        name: "Magic systems",
        sorts: &[Sort::Magic],
    },
    Group {
        name: "Things",
        sorts: &[Sort::Thing],
    },
    Group {
        name: "Rules of the world",
        sorts: &[Sort::Rule, Sort::World],
    },
    Group {
        name: "History and legends",
        sorts: &[Sort::History],
    },
    Group {
        name: "Languages and names",
        sorts: &[Sort::Language],
    },
    Group {
        name: "Story lines",
        sorts: &[Sort::Main, Sort::Side],
    },
    Group {
        name: "What happens",
        sorts: &[Sort::Point],
    },
    Group {
        name: "Open questions",
        sorts: &[Sort::Promise],
    },
    Group {
        name: "Ideas",
        sorts: &[Sort::Thought],
    },
];

pub struct Mark {
    pub target: Target,
    pub clashes: Vec<Clash>,
}

impl Mark {
    fn of((target, clashes): (Target, Vec<Clash>)) -> Self {
        Self { target, clashes }
    }

    pub fn is_old(&self) -> bool {
        matches!(self.target, Target::Card(_) | Target::Note(_))
    }
}

#[derive(Default)]
pub struct Marks {
    pub all: HashMap<u32, Mark>,
    pub unsorted: Vec<Spot>,
    pub ticked: usize,
    pub adds: usize,
    pub open: usize,
    pub one: Option<u32>,
    seen: Option<(u64, u64)>,
}

impl Marks {
    fn sum(&mut self, lore: &Lore) {
        let ticked = || lore.found().iter().filter(|found| !found.is_out);
        let is_old = |found: &&Found| self.all.get(&found.id).is_some_and(Mark::is_old);
        let fields = ticked().flat_map(|found| &found.fields);
        let open = fields.filter(|field| field.is_open() && !field.is_out);
        (self.ticked, self.open) = (ticked().count(), open.count());
        self.adds = ticked().filter(is_old).count();
    }
}

pub fn group_of(sort: Sort) -> usize {
    let place = GROUPS.iter().position(|group| group.sorts.contains(&sort));
    place.unwrap_or_default()
}

pub fn of_group(lore: &Lore, group: usize) -> impl Iterator<Item = &Found> {
    let sorts = GROUPS.get(group).map_or(&[][..], |group| group.sorts);
    lore.found()
        .iter()
        .filter(move |found| sorts.contains(&found.sort))
}

impl Reader {
    pub fn look(&mut self, project: &Project) {
        let now = Some((project.number(), self.changes));
        let is_shown = self.is_open && self.phase() == Phase::Review;
        let Some(lore) = self.lore.as_ref().filter(|_| is_shown) else {
            return;
        };
        let one = self.marks.one.take();
        if self.marks.seen == now && one.is_none() {
            return;
        }
        let view = lore.view(&project.book);
        let own = one.filter(|_| self.marks.seen == now);
        let mut is_first = false;
        if let Some(found) = own.and_then(|id| lore.entry(id)) {
            let mark = Mark::of(view.look(found));
            self.marks.all.insert(found.id, mark);
        } else {
            is_first = self.marks.seen.is_none();
            let all = lore.found().iter();
            let all = all.map(|found| (found.id, Mark::of(view.look(found))));
            self.marks.all = all.collect();
            self.marks.unsorted = lore.unsorted(lore.found());
            self.marks.seen = now;
        }
        self.marks.sum(lore);
        if is_first && self.open.is_empty() {
            self.open_page();
        }
    }

    pub(super) fn open_first(&mut self) {
        let Some(lore) = &self.lore else {
            return;
        };
        let first = of_group(lore, self.group).next().map(|found| found.id);
        if let Some(id) = first.filter(|_| self.open.is_empty()) {
            self.open_entry(id);
        }
    }

    fn open_page(&mut self) {
        let Some(lore) = &self.lore else {
            return;
        };
        let mut groups = 0..UNSORTED;
        let first = groups.find(|group| of_group(lore, *group).next().is_some());
        self.group = first.unwrap_or(UNSORTED);
        self.open_first();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_has_one_group() {
        for sort in Sort::ALL {
            let own = GROUPS.iter().filter(|group| group.sorts.contains(&sort));
            assert_eq!(own.count(), 1, "{sort:?}");
        }
    }
}
