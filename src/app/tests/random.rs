use super::play::{GOOSE, RAIN, own};
use super::*;
use crate::app::carry::{Goal, Thing};
use crate::app::popup::Named;
use crate::lanes::{Act as LaneAct, menu::Deed};
use crate::pads::Take;
use crate::play::{Message as Own, Tab};
use crate::spelling::Act as Spell;
use fields::Leaf;
use iced::widget::text_editor::{Action, Edit};
use quill_book::pages::{Place, Step as Way};
use quill_book::places::Side;
use quill_book::{By, Part, Piece, Point as Told, Shift};
use quill_local::News as Heard;
use quill_mate::Question;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

const MARK: &str = "zq";
const TEXT: &str = "text ";

mod more;
mod steps;

use steps::FIELDS;

type Typed = BTreeMap<String, String>;

#[derive(Clone, Debug)]
struct Entry {
    name: String,
    count: usize,
    before: Typed,
    after: Typed,
}

#[derive(Default)]
struct May {
    spots: Vec<String>,
    lost: BTreeSet<String>,
    ends: BTreeSet<String>,
    touched: Vec<u32>,
    swapped: Option<String>,
    stays: Vec<&'static str>,
    is_quiet: bool,
    is_told: bool,
    is_only_dress: bool,
}

struct Before {
    typed: Typed,
    text: BTreeSet<String>,
    pieces: Vec<Arc<Piece>>,
    facts: BTreeSet<(u32, String)>,
    depth: usize,
}

struct Walk {
    rig: Rig,
    chance: u64,
    number: usize,
    asked: Option<Question>,
    entries: Vec<Entry>,
    undone: Vec<Entry>,
    told: Vec<String>,
}

fn marks(text: &str) -> BTreeSet<String> {
    let own = text.split(MARK).skip(1).filter_map(|rest| {
        let (number, _) = rest.split_once('x')?;
        number.parse::<u32>().ok()?;
        Some(format!("{MARK}{number}x"))
    });
    own.collect()
}

fn each_point(points: &[Told], each: &mut impl FnMut(&Told)) {
    for point in points {
        each(point);
        each_point(&point.points, each);
    }
}

fn typed(book: &quill_book::Book) -> Typed {
    let mut all = Typed::new();
    let mut add = |spot: String, text: &str| {
        let is_pad = spot.starts_with("pad ");
        if text.contains(MARK) || is_pad && !text.is_empty() {
            all.insert(spot, text.to_owned());
        }
    };
    add("book title".into(), &book.title);
    for leaf in Leaf::ALL {
        let text = fields::read(book, &Chosen::Nothing, &Key::Leaf(leaf));
        add(format!("leaf {leaf:?}"), &text.unwrap_or_default());
    }
    for part in Part::ALL {
        add(format!("idea {part:?}"), book.idea.part(part));
    }
    for chapter in &book.chapters {
        let words: Vec<&str> = chapter.title.split_whitespace().collect();
        add(format!("title {}", chapter.id), &words.join(" "));
        add(format!("{TEXT}{}", chapter.id), &book.text(chapter.id));
    }
    each_point(&book.points, &mut |point| {
        add(format!("point {}", point.id), point.text.trim());
    });
    for thought in &book.thoughts {
        add(format!("thought {}", thought.id), &thought.text);
    }
    for card in &book.stage.cast {
        for field in FIELDS {
            let spot = format!("card {} {field:?}", card.name);
            add(spot, &card.field(field));
        }
        add(format!("card {} page", card.name), &card.page);
        for tie in &card.relations {
            add(format!("card {} to {}", card.name, tie.to), &tie.text);
        }
    }
    for note in &book.notes {
        for (name, text) in [
            ("name", &note.name),
            ("text", &note.text),
            ("page", &note.page),
        ] {
            add(format!("note {} {name}", note.id), text);
        }
        for (name, text) in &note.extra {
            add(format!("note {} {name}", note.id), text);
        }
    }
    for pad in &book.pads {
        add(format!("pad {} name", pad.id), &pad.name);
        add(format!("pad {} text", pad.id), &pad.text);
    }
    for chat in &book.chats {
        for piece in chat.pieces.iter().filter(|piece| piece.by == By::Writer) {
            add(format!("chat {} {}", chat.id, piece.id), &piece.text);
        }
    }
    for word in &book.spelling.words {
        add(format!("word {word}"), word);
    }
    for note in &book.notes {
        for line in book.touched(note.id) {
            all.insert(format!("link {} {line}", note.id), "touches".into());
        }
    }
    for own in &book.branches.lines {
        for (name, fork) in [("leaves", &own.leaves), ("joins", &own.joins)] {
            if let Some(fork) = fork {
                let way = format!("{} {:?}", fork.event, fork.line);
                all.insert(format!("link {} {name}", own.line), way);
            }
        }
    }
    all
}

fn facts(book: &quill_book::Book) -> BTreeSet<(u32, String)> {
    let mut all = BTreeSet::new();
    for card in &book.stage.cast {
        let ties = card.relations.iter().flat_map(|own| &own.steps);
        for step in card.steps.iter().chain(ties) {
            all.insert((step.from, format!("{}: {}", card.name, step.text)));
        }
    }
    for note in &book.notes {
        for step in &note.steps {
            all.insert((step.from, format!("{}: {}", note.id, step.text)));
        }
        if let Some(from) = note.from {
            all.insert((from, format!("{} {}", note.id, note.name)));
        }
    }
    all
}

fn owners(pieces: &[Arc<Piece>], without: &str) -> Vec<(char, By)> {
    let mut all = Vec::new();
    for piece in pieces.iter().filter(|piece| !piece.is_out) {
        let text = piece.text.to_lowercase().replace(without, "");
        let letters = text.chars();
        let letters = letters.filter(|own| own.is_alphabetic() && *own != 'q');
        all.extend(letters.map(|own| (own, piece.by)));
    }
    all
}

fn show(pieces: &[Arc<Piece>]) -> Vec<String> {
    let rows = pieces.iter().map(|own| {
        let text = format!("{:?}{:?}", own.gap, own.text);
        format!("{} in {} {:?} {text}", own.id, own.chapter, own.by)
    });
    rows.collect()
}

fn in_text(book: &quill_book::Book) -> BTreeSet<String> {
    let pieces = book.pieces.iter();
    let texts = pieces.flat_map(|piece| piece.takes.iter().chain([&piece.text]));
    texts.flat_map(|text| marks(text)).collect()
}

fn changed(before: &Typed, after: &Typed) -> BTreeSet<String> {
    let keys = before.keys().chain(after.keys());
    let is_other = |key: &&String| before.get(*key) != after.get(*key);
    keys.filter(is_other).cloned().collect()
}

fn put(typed: &mut Typed, spot: &str, text: Option<&String>) {
    match text {
        Some(text) => drop(typed.insert(spot.into(), text.clone())),
        None => drop(typed.remove(spot)),
    }
}

impl May {
    fn change(spots: &[&str]) -> Self {
        Self {
            spots: spots.iter().map(|spot| (*spot).to_owned()).collect(),
            ..Self::default()
        }
    }

    fn quiet(spots: &[&str]) -> Self {
        Self {
            is_quiet: true,
            ..Self::change(spots)
        }
    }

    fn at(self, touched: Vec<u32>) -> Self {
        Self { touched, ..self }
    }

    fn told(self) -> Self {
        Self {
            is_told: true,
            ..self
        }
    }

    fn has(&self, spot: &str) -> bool {
        self.spots.iter().any(|own| spot.starts_with(own.as_str()))
    }
}

impl Walk {
    fn new(seed: u32) -> Self {
        let mut rig = Rig::at_play();
        rig.answer(GOOSE);
        Self {
            rig,
            chance: u64::from(seed),
            asked: None,
            number: 0,
            entries: Vec::new(),
            undone: Vec::new(),
            told: Vec::new(),
        }
    }

    fn one(&mut self, count: usize) -> Option<usize> {
        self.chance = self.chance.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut mixed = self.chance;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        let number = usize::try_from(mixed ^ (mixed >> 31)).unwrap_or(0);
        (count > 0).then(|| number % count)
    }

    fn pick<T: Clone>(&mut self, all: &[T]) -> Option<T> {
        self.one(all.len()).map(|place| all[place].clone())
    }

    fn word(&mut self) -> String {
        self.number += 1;
        format!("{MARK}{}x", self.number)
    }

    fn fail(&self, what: &str) -> ! {
        let from = self.told.len().saturating_sub(12);
        panic!("{what}\nafter {:#?}", &self.told[from..]);
    }

    fn before(&mut self) -> Before {
        let depth = self.rig.project().depth();
        let book = self.rig.book();
        Before {
            typed: typed(book),
            text: in_text(book),
            pieces: book.pieces.clone(),
            facts: facts(book),
            depth,
        }
    }

    fn check_turns(&self, before: &Before, may: &May) {
        let book = self.rig.book();
        let (known, now) = (&before.pieces, &book.pieces);
        for chapter in &book.chapters {
            let own = now.iter().filter(|piece| piece.chapter == chapter.id);
            if own.count() != book.range(chapter.id).len() {
                self.fail(&format!(
                    "the chapter {} is torn: {:#?}",
                    chapter.id,
                    show(now)
                ));
            }
        }
        let is_mark = |letter: char| letter.is_whitespace() || "*\\".contains(letter);
        let bare = |text: &str| text.replace(is_mark, "");
        for old in known.iter().filter(|old| !may.touched.contains(&old.id)) {
            let Some(new) = now.iter().find(|new| new.id == old.id) else {
                if bare(&old.text).is_empty() {
                    continue;
                }
                let (from, to) = (show(known), show(now));
                self.fail(&format!(
                    "the turn {} is gone: {from:#?} became {to:#?}, touched {:?}",
                    old.id, may.touched
                ));
            };
            if may.is_told && known.last().is_some_and(|last| last.id == old.id) {
                continue;
            }
            let is_same = bare(&new.text) == bare(&old.text);
            if !is_same || (new.by, &new.takes) != (old.by, &old.takes) {
                let (from, to) = (show(known), show(now));
                self.fail(&format!(
                    "the turn {} is not touched: {from:#?} became {to:#?}, {:?}",
                    old.id, may.swapped
                ));
            }
        }
        if may.is_only_dress || may.swapped.is_some() {
            let word = may.swapped.clone().unwrap_or_else(|| "*".into());
            let (old, new) = (owners(known, &word), owners(now, &word));
            if old != new {
                let place = old.iter().zip(&new).position(|(old, new)| old != new);
                let (known, now) = (show(known), show(now));
                self.fail(&format!(
                    "another owner at letter {place:?} after {word:?}: {known:#?} became {now:#?}"
                ));
            }
        }
        if may.is_told {
            return;
        }
        let now = facts(book);
        for fact in before.facts.difference(&now) {
            let is_other = |spot: &String| spot.starts_with("note ") || spot.starts_with("card ");
            let is_free = may.touched.contains(&fact.0) || may.spots.iter().any(is_other);
            if !is_free {
                self.fail(&format!("the fact {fact:?} is lost"));
            }
        }
    }

    fn check(&mut self, before: &Before, may: &May) {
        self.check_turns(before, may);
        let depth = before.depth;
        let after = typed(self.rig.book());
        for spot in changed(&before.typed, &after) {
            let is_free = may.has(&spot) || !before.typed.contains_key(&spot);
            if !is_free {
                let (old, new) = (before.typed.get(&spot), after.get(&spot));
                self.fail(&format!("{spot}: {old:?} became {new:?}"));
            }
        }
        let now = in_text(self.rig.book());
        let gone = before.text.difference(&now);
        let gone: Vec<&String> = gone
            .filter(|word| !may.lost.contains(*word) && !may.ends.contains(*word))
            .collect();
        if !gone.is_empty() {
            let (old, new) = (show(&before.pieces), show(&self.rig.book().pieces));
            self.fail(&format!("lost {gone:?}: {old:#?} became {new:#?}"));
        }
        let new = self.rig.project().depth();
        if new > depth {
            self.undone.clear();
            let name = self.told.last().cloned().unwrap_or_default();
            let mut old = before.typed.clone();
            for (spot, text) in &after {
                if may.stays.iter().any(|own| spot.starts_with(own)) {
                    old.entry(spot.clone()).or_insert_with(|| text.clone());
                }
            }
            self.entries.push(Entry {
                name,
                count: new - depth,
                before: old,
                after,
            });
            return;
        }
        let spots = changed(&before.typed, &after);
        if spots.is_empty() {
            return;
        }
        if may.is_quiet {
            for entry in self.entries.iter_mut().chain(&mut self.undone) {
                for spot in &spots {
                    let is_same = entry.before.get(spot) == entry.after.get(spot);
                    for side in [&mut entry.before, &mut entry.after] {
                        if is_same || side.contains_key(spot) {
                            put(side, spot, after.get(spot));
                        }
                    }
                }
            }
        } else if let Some(entry) = self.entries.last_mut() {
            entry.after = after;
        }
    }

    fn turn_back(&mut self, is_undo: bool) {
        let from = if is_undo {
            &mut self.entries
        } else {
            &mut self.undone
        };
        let Some(mut entry) = from.pop() else {
            return;
        };
        let way = if is_undo { "undo" } else { "redo" };
        self.told
            .push(format!("{way}: {} {}", entry.name, entry.count));
        let mut wanted = typed(self.rig.book());
        if is_undo && ["deletes a pad", "deletes a side chat"].contains(&entry.name.as_str()) {
            entry.before.retain(|spot, _| !wanted.contains_key(spot));
            entry.after.retain(|spot, _| !wanted.contains_key(spot));
        }
        let to = if is_undo { &entry.before } else { &entry.after };
        for spot in changed(&entry.before, &entry.after) {
            put(&mut wanted, &spot, to.get(&spot));
        }
        let chats =
            |rig: &Rig| -> BTreeSet<u32> { rig.book().chats.iter().map(|own| own.id).collect() };
        let known = chats(&self.rig);
        for _ in 0..entry.count {
            self.rig.follow(if is_undo {
                Command::Undo
            } else {
                Command::Redo
            });
        }
        for id in known.difference(&chats(&self.rig)) {
            let own = format!("chat {id} ");
            wanted.retain(|spot, _| !spot.starts_with(&own));
            entry.after.retain(|spot, _| !spot.starts_with(&own));
        }
        let now = typed(self.rig.book());
        if let Some(spot) = changed(&wanted, &now).first() {
            let (old, new) = (wanted.get(spot), now.get(spot));
            let (one, two) = (entry.before.get(spot), entry.after.get(spot));
            self.fail(&format!(
                "{spot}: wanted {old:?}, there is {new:?}, step {one:?} {two:?}"
            ));
        }
        let to = if is_undo {
            &mut self.undone
        } else {
            &mut self.entries
        };
        to.push(entry);
    }

    fn reopen(mut self) -> Self {
        self.told.push("closes and opens the book".into());
        if self.one(2) == Some(0) {
            self.rig.tell(own(Own::Tab(Tab::Story)));
            let word = self.word();
            self.rig.say(&format!("Jem waits and says {word}."));
            if let Some(question) = self.rig.app.play_asked() {
                let part = Heard::Piece("The lamp ".into());
                self.rig.app.play_heard(question.number, part);
            }
        }
        let before = typed(self.rig.book());
        self.rig.settle();
        let folder = self.rig.project().folder.clone();
        self.rig = self.rig.again();
        self.rig.app.play_on_paper();
        self.rig.follow(Command::Open(folder));
        let after = typed(self.rig.book());
        if let Some(spot) = changed(&before, &after).first() {
            let (old, new) = (before.get(spot), after.get(spot));
            self.fail(&format!("{spot}: {old:?} was read as {new:?}"));
        }
        self.entries.clear();
        self.undone.clear();
        self
    }

    fn go(mut self, count: usize, done: &mut BTreeMap<String, usize>) {
        for _ in 0..count {
            match self.one(12) {
                Some(0 | 1) => self.turn_back(true),
                Some(2) => self.turn_back(false),
                Some(3) if self.one(4) == Some(0) => self = self.reopen(),
                _ => {
                    let before = self.before();
                    let may = self.step();
                    let section = self.rig.project().section;
                    self.rig.project().show(section);
                    if may.is_some()
                        && let Some(name) = self.told.last()
                    {
                        *done.entry(name.clone()).or_default() += 1;
                    }
                    self.check(&before, &may.unwrap_or_default());
                }
            }
        }
        while !self.entries.is_empty() {
            self.turn_back(true);
        }
    }
}

#[test]
fn nothing_typed_by_hand_gets_lost_in_many_random_steps() {
    let number = |name: &str| std::env::var(name).ok()?.parse::<u32>().ok();
    let from = number("QUILL_SEED").unwrap_or(0);
    let count = number("QUILL_SEEDS").unwrap_or(12);
    let mut done = BTreeMap::new();
    for seed in from..from + count {
        println!("seed {seed}");
        Walk::new(seed).go(120, &mut done);
    }
    println!("{done:#?}");
}
