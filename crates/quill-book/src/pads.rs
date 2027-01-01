use crate::book::Book;
use crate::files::More;
use crate::pins::Pin;
use crate::splice::Cut;
use crate::spot::Spot;
use crate::taken::Passage;
use crate::words::{cut, short};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const MOST: usize = 2000;
const NAME: usize = 200;
const LONGEST: usize = 4_000_000;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Pad {
    pub id: u32,
    pub name: String,
    pub is_used: bool,
    pub is_moved: bool,
    pub made: u64,
    pub changed: u64,
    pub pin: Option<Pin>,
    #[serde(skip)]
    pub passage: Option<Passage>,
    #[serde(skip)]
    pub text: String,
    #[serde(skip)]
    pub more: More,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Tie {
    id: u32,
    pin: Option<Pin>,
    passage: Option<Passage>,
    is_used: bool,
    is_moved: bool,
}

impl Pad {
    pub fn is_empty(&self) -> bool {
        self.text.trim().is_empty()
    }

    fn checked(mut self) -> Self {
        self.name = short(&self.name, NAME);
        if self.text.len() > LONGEST {
            self.text = cut(&self.text, LONGEST);
        }
        self
    }
}

impl Book {
    pub fn pad(&self, id: u32) -> Option<&Pad> {
        self.pads.iter().find(|pad| pad.id == id)
    }

    pub fn pad_mut(&mut self, id: u32) -> Option<&mut Pad> {
        self.pads.iter_mut().find(|pad| pad.id == id)
    }

    pub fn new_pad(&mut self, pin: Option<Pin>, now: u64) -> Option<u32> {
        if self.pads.len() >= MOST {
            return None;
        }
        let id = self.next_id();
        let is_taken = |name: &str| self.pads.iter().any(|pad| pad.name == name);
        let mut names = (1..).map(|count| format!("Pad {count}"));
        let name = names.find(|name| !is_taken(name)).unwrap_or_default();
        self.pads.push(Pad {
            id,
            name,
            pin,
            made: now,
            changed: now,
            ..Pad::default()
        });
        Some(id)
    }

    pub fn drop_pad(&mut self, id: u32) {
        self.pads.retain(|pad| pad.id != id);
    }

    pub fn put_pad(&mut self, id: u32) -> Option<Pin> {
        let pad = self.pad(id)?;
        let (text, pin) = (pad.text.clone(), pad.pin.clone());
        let next = self.put_at(pin.as_ref(), &text)?;
        if let Some(pad) = self.pad_mut(id) {
            (pad.is_used, pad.is_moved) = (true, false);
            pad.pin = pin.map(|_| next.clone());
        }
        Some(next)
    }

    pub(crate) fn carry_pads(&mut self, chapter: u32, old: &str, new: &str, cut: &Cut) {
        for pad in &mut self.pads {
            if let Some(pin) = pad.pin.as_mut().filter(|pin| pin.chapter == chapter) {
                pad.is_moved |= pin.carry(old, new, cut);
            }
            let own = pad.passage.as_mut();
            if let Some(own) = own.filter(|own| own.first.chapter == chapter) {
                own.first.carry(old, new, cut);
                own.last.carry_end(old, new, cut);
            }
        }
        if let Some(spot) = self.play.as_mut().filter(|own| own.pin.chapter == chapter) {
            spot.pin.carry(old, new, cut);
        }
    }

    pub fn find_pads(&mut self) {
        let mut pads = std::mem::take(&mut self.pads);
        for pad in &mut pads {
            pad.passage = pad.passage.take().and_then(|own| self.found_passage(own));
            let Some(pin) = &mut pad.pin else {
                continue;
            };
            if self.chapter(pin.chapter).is_some() {
                pad.is_moved |= pin.find(&self.text(pin.chapter));
            } else {
                (pad.pin, pad.is_moved) = (None, true);
            }
        }
        self.pads = pads;
        let spot = self.play.take();
        let is_known =
            |own: &Spot| own.pin.chapter == self.now && self.order(self.now) < self.chapters.len();
        self.play = spot.filter(is_known).map(|mut own| {
            own.pin.find(&self.text(self.now));
            own
        });
    }

    fn found_passage(&self, mut own: Passage) -> Option<Passage> {
        self.chapter(own.first.chapter)?;
        let text = self.text(own.first.chapter);
        for pin in own.pins() {
            pin.find(&text);
        }
        own.is_in_one_chapter().then_some(own)
    }

    fn all_pins(&mut self) -> impl Iterator<Item = &mut Pin> {
        let pads = self.pads.iter_mut().flat_map(|pad| {
            let own = pad.passage.iter_mut().flat_map(Passage::pins);
            own.chain(&mut pad.pin)
        });
        pads.chain(self.play.as_mut().map(|own| &mut own.pin))
    }

    pub(crate) fn split_pads(&mut self, id: u32, at: usize, new: u32) {
        let own = self.all_pins();
        for pin in own.filter(|pin| pin.chapter == id && pin.at >= at) {
            (pin.chapter, pin.at) = (new, pin.at - at);
        }
        for pad in &mut self.pads {
            pad.passage = pad.passage.take().filter(Passage::is_in_one_chapter);
        }
        if self.play.as_ref().is_some_and(|own| own.pin.chapter == new) {
            self.now = new;
        }
    }

    pub(crate) fn join_pads(&mut self, gone: u32, into: u32, long: usize) {
        for pin in self.all_pins().filter(|pin| pin.chapter == gone) {
            (pin.chapter, pin.at) = (into, pin.at + long);
        }
    }

    pub(crate) fn leave_chapter(&mut self, id: u32) {
        let place = self.order(id);
        let known = |place: usize| self.chapters.get(place).map(|own| own.id);
        let pin = match place.checked_sub(1).and_then(known) {
            Some(before) => self.pin_end(before),
            None => known(place + 1).and_then(|next| self.pin(next, 0, false)),
        };
        let own = |pad: &&mut Pad| pad.pin.as_ref().is_some_and(|own| own.chapter == id);
        for pad in self.pads.iter_mut().filter(own) {
            (pad.pin, pad.is_moved) = (pin.clone(), true);
        }
        for pad in &mut self.pads {
            let own = pad.passage.take();
            pad.passage = own.filter(|own| own.first.chapter != id);
        }
        self.play = self.play.take().filter(|own| own.pin.chapter != id);
    }

    pub(crate) fn pad_ties(&self) -> Vec<Tie> {
        let ties = self.pads.iter().map(|pad| Tie {
            id: pad.id,
            pin: pad.pin.clone(),
            passage: pad.passage.clone(),
            is_used: pad.is_used,
            is_moved: pad.is_moved,
        });
        ties.collect()
    }

    pub(crate) fn tie_again(&mut self, ties: Vec<Tie>) {
        for tie in ties {
            if let Some(pad) = self.pad_mut(tie.id) {
                (pad.pin, pad.passage) = (tie.pin, tie.passage);
                (pad.is_used, pad.is_moved) = (tie.is_used, tie.is_moved);
            }
        }
        self.find_pads();
    }

    pub(crate) fn check_pads(&mut self) {
        let mut pads = std::mem::take(&mut self.pads);
        pads.truncate(MOST);
        let mut seen = BTreeSet::new();
        for mut pad in pads {
            if pad.id == 0 || !seen.insert(pad.id) {
                pad.id = self.next_id();
            }
            self.pads.push(pad.checked());
        }
        self.pads.sort_by_key(|pad| pad.id);
        self.find_pads();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::steps::Steps;

    const TEXT: &str = "Rain fell.\n\nMara opens.\n\nNobody asked.";

    fn book() -> (Book, u32, u32) {
        let mut book = Book::new("a");
        let id = book.new_chapter("One");
        book.rewrite(id, TEXT);
        let pin = book.pin(id, TEXT.find("Mara").unwrap(), false);
        let pad = book.new_pad(pin, 5).unwrap();
        book.pad_mut(pad).unwrap().text = "Jem knocks.\n\nTwice.".into();
        (book, id, pad)
    }

    fn pinned(book: &Book, pad: u32) -> (u32, String, bool, bool) {
        let pad = book.pad(pad).unwrap();
        let pin = pad.pin.clone().unwrap();
        (pin.chapter, pin.words, pin.is_after, pad.is_moved)
    }

    #[test]
    fn the_text_of_a_pad_goes_in_at_its_pin_and_the_pin_moves_behind_it() {
        let (mut book, id, pad) = book();
        let mut steps = Steps::default();
        steps.note(&book);
        book.put_pad(pad).unwrap();
        let text = "Rain fell.\n\nJem knocks.\n\nTwice.\n\nMara opens.\n\nNobody asked.";
        assert_eq!(book.text(id), text);
        assert_eq!(pinned(&book, pad), (id, "Twice.".into(), true, false));
        let own = book.pad(pad).unwrap();
        assert!(own.is_used && own.text == "Jem knocks.\n\nTwice.");
        steps.back(&mut book);
        assert_eq!(book.text(id), TEXT);
        assert_eq!(pinned(&book, pad), (id, "Mara opens.".into(), false, false));
        assert!(!book.pad(pad).unwrap().is_used);
        steps.ahead(&mut book);
        assert_eq!(pinned(&book, pad), (id, "Twice.".into(), true, false));
        let free = book.new_pad(None, 6).unwrap();
        assert_eq!(book.pad(free).unwrap().name, "Pad 2");
        assert!(book.put_pad(free).is_none());
        book.pad_mut(free).unwrap().text = "The end.".into();
        book.put_pad(free).unwrap();
        assert!(book.text(id).ends_with("Nobody asked.\n\nThe end."));
        assert!(book.pad(free).unwrap().pin.is_none());
    }

    #[test]
    fn a_pin_goes_along_when_chapters_are_split_joined_moved_and_removed() {
        let (mut book, id, pad) = book();
        let new = book.split_chapter(id, TEXT.find("Mara").unwrap()).unwrap();
        assert_eq!(
            pinned(&book, pad),
            (new, "Mara opens.".into(), false, false)
        );
        book.move_chapter(new, false);
        assert_eq!(
            pinned(&book, pad),
            (new, "Mara opens.".into(), false, false)
        );
        book.move_chapter(new, true);
        book.join_chapter(id);
        assert_eq!(
            (book.text(id).as_str(), pinned(&book, pad)),
            (TEXT, (id, "Mara opens.".into(), false, false))
        );
        let next = book.new_chapter("Two");
        book.rewrite(next, "Later.");
        let mut steps = Steps::default();
        steps.note(&book);
        book.remove_chapter(id);
        assert_eq!(pinned(&book, pad), (next, "Later.".into(), false, true));
        steps.back(&mut book);
        assert_eq!(pinned(&book, pad), (id, "Mara opens.".into(), false, false));
        book.remove_chapter(next);
        book.remove_chapter(id);
        let own = book.pad(pad).unwrap();
        assert!(own.pin.is_none() && own.is_moved && !own.is_empty());
    }

    #[test]
    fn a_dropped_pad_comes_back_and_leaves_the_text_alone() {
        let (mut book, id, pad) = book();
        let mut steps = Steps::default();
        steps.note_pad(&book, pad);
        book.drop_pad(pad);
        assert!(book.pads.is_empty());
        book.rewrite(id, &TEXT.replace("Rain", "Heavy rain"));
        steps.back(&mut book);
        assert_eq!(pinned(&book, pad).1, "Mara opens.");
        assert!(book.text(id).starts_with("Heavy rain"));
        steps.ahead(&mut book);
        assert!(book.pads.is_empty());
        steps.back(&mut book);
        assert_eq!(pinned(&book, pad).1, "Mara opens.");
    }

    #[test]
    fn a_dropped_pad_is_never_put_over_one_that_came_back() {
        let (mut book, _, pad) = book();
        let mut steps = Steps::default();
        let old = book.clone();
        book.pad_mut(pad).unwrap().text.clear();
        steps.note_pad(&book, pad);
        book.drop_pad(pad);
        book = book.with_older(&old);
        book.pad_mut(pad).unwrap().text = "Typed since.".into();
        steps.back(&mut book);
        assert_eq!(book.pad(pad).unwrap().text, "Typed since.");
        steps.ahead(&mut book);
        assert_eq!(book.pad(pad).unwrap().text, "Typed since.");
    }

    #[test]
    fn an_older_book_gets_the_pads_of_today() {
        let (mut book, _, pad) = book();
        let gone = book.new_pad(None, 6).unwrap();
        let old = book.clone();
        book.drop_pad(gone);
        book.pad_mut(pad).unwrap().text = "New.".into();
        let back = book.with_older(&old);
        let texts: Vec<&str> = back.pads.iter().map(|pad| pad.text.as_str()).collect();
        assert_eq!(texts, ["New.", ""]);
    }
}
