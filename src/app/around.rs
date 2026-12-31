use super::fields::{Chosen, card, note};
use super::project::Project;
use quill_book::Entry;
use quill_book::find::How;
use quill_book::pages::Place;
use quill_book::ties::{Ties, spread};
use std::cell::RefCell;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Named {
    pub chapter: u32,
    pub count: usize,
    pub first: Place,
}

#[derive(Default)]
pub struct Around {
    pub places: Vec<Named>,
    pub links: Vec<Entry>,
    pub named_by: Vec<Entry>,
    web: RefCell<Web>,
}

#[derive(Clone, Default)]
pub struct Web {
    pub ties: Ties,
    pub places: Vec<(f32, f32)>,
}

pub fn entry(chosen: &Chosen) -> Option<Entry> {
    match chosen {
        Chosen::Nothing => None,
        Chosen::Card(name) => Some(Entry::Card(name.clone())),
        Chosen::Note(id) => Some(Entry::Note(*id)),
        Chosen::Point(id) => Some(Entry::Point(*id)),
    }
}

impl Project {
    fn names(&self) -> Vec<String> {
        match &self.chosen {
            Chosen::Nothing | Chosen::Point(_) => Vec::new(),
            Chosen::Card(name) => {
                let own = card(&self.book, name);
                own.map(|card| card.names()).unwrap_or_default()
            }
            Chosen::Note(id) => {
                let own = note(&self.book, *id).map(|note| note.name.clone());
                own.into_iter().filter(|name| !name.is_empty()).collect()
            }
        }
    }

    pub fn look_around(&mut self) {
        let how = How {
            is_whole: true,
            ..How::default()
        };
        let mut places: Vec<Named> = Vec::new();
        for name in &self.names() {
            for (from, _) in self.page.pages.find(name, how) {
                let chapter = self.page.pages.sheets[from.sheet].id;
                match places.iter_mut().find(|own| own.chapter == chapter) {
                    Some(own) => (own.count, own.first) = (own.count + 1, own.first.min(from)),
                    None => places.push(Named {
                        chapter,
                        count: 1,
                        first: from,
                    }),
                }
            }
        }
        places.sort_by_key(|own| own.first);
        self.around.places = places;
        let named_by = entry(&self.chosen).map(|own| self.book.named_by(&own));
        self.around.named_by = named_by.unwrap_or_default();
        self.look_for_links();
    }

    pub fn look_for_links(&mut self) {
        let links = entry(&self.chosen).map(|own| self.book.links_of(&own));
        self.around.links = links.unwrap_or_default();
    }

    pub fn web(&self) -> Web {
        let ties = self.book.ties();
        let mut web = self.around.web.borrow_mut();
        let pairs = |ties: &Ties| -> Vec<(usize, usize)> {
            ties.ties.iter().map(|tie| (tie.from, tie.to)).collect()
        };
        let is_same = web.places.len() == ties.names.len() && pairs(&web.ties) == pairs(&ties);
        if !is_same {
            web.places = spread(&ties);
        }
        web.ties = ties;
        web.clone()
    }
}
