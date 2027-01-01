use crate::asked::Asked;
use crate::branches::Branches;
pub use crate::cast::{Card, Field, Owner, Pronoun, Stage, Tone};
pub use crate::chapters::Chapter;
pub use crate::chats::Chat;
use crate::cleared::Cleared;
use crate::files::{Loose, More};
use crate::front::Matter;
use crate::genre::Genre;
use crate::idea::{Idea, Thought};
use crate::notes::Note;
use crate::origins::Origin;
use crate::pads::Pad;
use crate::points::Point;
use crate::remarks::Remark;
use crate::spelling::Spelling;
use crate::spot::{Held, Spot};
use crate::way::Way;
use crate::words::{count, cut, is_ended, short};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::ops::Range;
use std::sync::Arc;

pub const RECENT: usize = 12;
pub const PIECE: usize = 24_000;
const WHOLE: usize = 5000;
const LEAST: usize = 4;
pub const STANDS: usize = 10;
const MOST_PIECES: usize = 500_000;
const MOST_HERE: usize = 80;
const MOST_KEPT: usize = 8;
const MOST_USED: usize = 120;
const MOST_WISHES: usize = 6;
const MOST_USES: usize = 8;
const MOST_TAKES: usize = 200;
const LINE: usize = 240;
const MOST_SECTIONS: usize = 400;
const KEY: usize = 40;
const TITLE: usize = 300;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum By {
    #[default]
    Writer,
    Mate,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Piece {
    pub id: u32,
    #[serde(skip)]
    pub chapter: u32,
    pub by: By,
    pub gap: String,
    pub text: String,
    pub wishes: Vec<String>,
    pub happened: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub now: Vec<String>,
    pub here: Vec<String>,
    pub mood: String,
    pub speakers: Vec<String>,
    pub takes: Vec<String>,
    pub take: usize,
    pub is_out: bool,
    pub is_read: bool,
    #[serde(skip_serializing_if = "is_none")]
    pub noted: u8,
    pub is_passed: bool,
    pub is_heard: bool,
    pub is_checked: bool,
    pub is_asking: bool,
    pub is_intimate: bool,
    pub is_taken: bool,
    pub who: String,
    pub is_local: bool,
    pub neutral: String,
    #[serde(flatten)]
    pub more: Loose,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Voices {
    pub writer: String,
    pub hers: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Writers {
    pub book: String,
    pub chats: String,
    pub memory: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Book {
    pub key: String,
    pub title: String,
    pub subtitle: String,
    pub author: String,
    pub language: String,
    pub made: u64,
    pub changed: u64,
    pub is_archived: bool,
    pub is_adult: bool,
    pub way: Way,
    pub writers: Writers,
    pub is_private: bool,
    pub genre: Genre,
    pub matter: Matter,
    pub sections: Vec<String>,
    pub dress: String,
    pub goal: u32,
    pub voices: Voices,
    pub uses: Vec<String>,
    pub chapters: Vec<Chapter>,
    pub now: u32,
    pub next: u32,
    pub stage: Stage,
    pub notes: Vec<Note>,
    pub refused: Vec<String>,
    pub kept: Vec<(u32, Stage)>,
    pub used: Vec<usize>,
    pub draft: String,
    pub has_open_secrets: bool,
    #[serde(skip)]
    pub export: Loose,
    #[serde(skip)]
    pub branches: Branches,
    #[serde(skip)]
    pub spelling: Spelling,
    pub cleared: Cleared,
    #[serde(skip)]
    pub asked: Asked,
    #[serde(skip)]
    pub taken: Loose,
    #[serde(skip)]
    pub idea: Idea,
    #[serde(skip)]
    pub thoughts: Vec<Thought>,
    #[serde(skip)]
    pub points: Vec<Point>,
    #[serde(skip)]
    pub remarks: Vec<Remark>,
    #[serde(skip)]
    pub origins: Vec<Origin>,
    #[serde(skip)]
    pub pads: Vec<Pad>,
    #[serde(skip)]
    pub chats: Vec<Chat>,
    #[serde(skip)]
    pub pieces: Vec<Arc<Piece>>,
    #[serde(skip)]
    pub play: Option<Spot>,
    #[serde(skip)]
    pub held: Option<Box<Held>>,
    #[serde(skip)]
    pub more: More,
    #[serde(skip)]
    pub state: Loose,
}

fn is_none(noted: &u8) -> bool {
    *noted == 0
}

fn drop_first<T>(all: &mut Vec<T>, most: usize) {
    all.drain(..all.len().saturating_sub(most));
}

impl Piece {
    pub fn checked(mut self) -> Self {
        let whole = std::mem::take(&mut self.text);
        let text = whole.trim();
        self.text = if text.len() > PIECE {
            cut(text, PIECE)
        } else {
            text.to_owned()
        };
        self.gap.retain(char::is_whitespace);
        self.happened = short(&self.happened, LINE);
        self.now.truncate(STANDS);
        self.now.iter_mut().for_each(|own| *own = short(own, LINE));
        self.wishes.truncate(MOST_WISHES);
        for wish in &mut self.wishes {
            *wish = short(wish, LINE);
        }
        self.here.truncate(MOST_HERE);
        self.takes.truncate(MOST_TAKES);
        for take in self.takes.iter_mut().filter(|take| take.len() > PIECE) {
            *take = cut(take, PIECE);
        }
        self.take = self.take.min(self.takes.len().saturating_sub(1));
        self
    }

    pub fn is_by_hand(&self) -> bool {
        self.takes
            .get(self.take)
            .is_some_and(|take| *take != self.text)
    }

    pub fn add_take(&mut self, text: &str) -> bool {
        if self.takes.is_empty() {
            (self.takes, self.take) = (vec![self.text.clone()], 0);
        }
        if self.takes.len() >= MOST_TAKES {
            let place = usize::from(self.take == 0);
            self.takes.remove(place);
            self.take = self.take.saturating_sub(1);
        }
        self.takes.push(text.to_owned());
        let is_free = !self.is_by_hand();
        if is_free {
            self.pick(self.takes.len() - 1);
        }
        is_free
    }

    pub fn keep_hand(&mut self) {
        if self.is_by_hand() {
            self.takes.push(self.text.clone());
            self.take = self.takes.len() - 1;
        }
    }

    pub fn pick(&mut self, take: usize) {
        let Some(text) = self.takes.get(take).cloned() else {
            return;
        };
        if self.is_by_hand() && !self.takes.contains(&self.text) {
            self.takes.push(self.text.clone());
        }
        self.take = take;
        if self.text != text {
            self.change(text);
        }
    }

    pub fn is_missed_by(&self, name: &str) -> bool {
        !self.here.is_empty() && !self.here.iter().any(|here| here == name)
    }

    pub fn is_waiting(&self) -> bool {
        !self.is_read && !self.is_passed
    }

    pub fn change(&mut self, text: String) {
        let old = std::mem::replace(&mut self.text, text);
        if self.by == By::Mate && self.takes.is_empty() {
            (self.takes, self.take) = (vec![old], 0);
        }
        (self.is_read, self.is_passed, self.is_heard) = (false, false, false);
        (self.is_checked, self.noted) = (false, 0);
        self.speakers.clear();
    }
}

impl Book {
    pub fn new(key: &str) -> Self {
        Self {
            key: key.to_owned(),
            ..Self::default()
        }
    }

    pub fn next_id(&mut self) -> u32 {
        self.next += 1;
        self.next
    }

    pub fn checked(mut self) -> Self {
        self.key = short(&self.key, KEY);
        self.title = short(&self.title, TITLE);
        self.draft = cut(&self.draft, PIECE);
        self.pieces.truncate(MOST_PIECES);
        self.pieces.retain(|piece| !piece.text.is_empty());
        self.check_chapters();
        self.check_chats();
        self.check_notes();
        self.check_points();
        self.find_remarks();
        self.check_origins();
        self.branches = std::mem::take(&mut self.branches).checked();
        self.spelling = std::mem::take(&mut self.spelling).checked();
        self.cleared = std::mem::take(&mut self.cleared).checked(&self);
        self.check_pads();
        self.genre = self.genre.checked();
        self.way.plan = self.way.plan.checked();
        self.is_adult &= self.genre.is_for_adults();
        self.sections.truncate(MOST_SECTIONS);
        self.stage = self.stage.checked();
        let ids: BTreeSet<u32> = self.pieces.iter().map(|piece| piece.id).collect();
        self.kept.retain(|(id, _)| ids.contains(id));
        drop_first(&mut self.kept, MOST_KEPT);
        for (_, stage) in &mut self.kept {
            *stage = std::mem::take(stage).checked();
        }
        self.used.truncate(MOST_USED);
        self.uses.truncate(MOST_USES);
        self
    }

    pub fn is_full(&self) -> bool {
        self.pieces.len() >= MOST_PIECES
    }

    pub fn piece_mut(&mut self, place: usize) -> Option<&mut Piece> {
        self.pieces.get_mut(place).map(Arc::make_mut)
    }

    pub fn set_neutral(&mut self, id: u32, line: &str) {
        let place = self.place_of(id);
        if let Some(piece) = place.and_then(|place| self.piece_mut(place)) {
            piece.neutral = short(line, LINE);
        }
    }

    pub fn place_of(&self, id: u32) -> Option<usize> {
        self.pieces.iter().position(|piece| piece.id == id)
    }

    fn joint(&mut self) -> String {
        let range = self.range(self.now);
        let last = self.pieces[range].iter().rfind(|piece| !piece.is_out);
        let joint = match last {
            None => "",
            Some(last) if is_ended(&last.text) => "\n\n",
            Some(_) => " ",
        };
        let joint = joint.to_owned();
        match self.chapter_mut(self.now).map(Chapter::take_tail) {
            Some(tail) if tail.contains('\n') => tail,
            _ => joint,
        }
    }

    pub fn add(&mut self, by: By, text: &str, wishes: Vec<String>) {
        if self.chapter(self.now).is_none() {
            self.new_chapter("");
        }
        let id = self.next_id();
        self.kept.push((id, self.stage.clone()));
        drop_first(&mut self.kept, MOST_KEPT);
        let here = self.stage.here().map(|card| card.name.clone()).collect();
        let gap = self.joint();
        self.pieces.push(Arc::new(Piece {
            id,
            chapter: self.now,
            by,
            gap,
            text: cut(text.trim(), PIECE),
            wishes,
            here,
            ..Piece::default()
        }));
    }

    pub fn take_back(&mut self) -> Option<Arc<Piece>> {
        if self.range(self.now).is_empty() {
            return None;
        }
        let piece = self.pieces.pop()?;
        self.go_back(std::slice::from_ref(&piece));
        self.cut_sums(self.now, self.range(self.now).len());
        Some(piece)
    }

    pub fn go_back(&mut self, gone: &[Arc<Piece>]) {
        let ids: BTreeSet<u32> = gone.iter().map(|piece| piece.id).collect();
        if let Some(place) = self.kept.iter().position(|(id, _)| ids.contains(id)) {
            let known = self.kept.drain(place..).next();
            if let Some((_, then)) = known {
                self.stage.back_to(&then, &self.pieces, gone);
            }
        }
        self.forget(&ids);
    }

    pub fn rename(&mut self, old: &str, new: &str) {
        self.cleared.rename(old, new);
        for piece in &mut self.pieces {
            let has = |names: &Vec<String>| names.iter().any(|name| name == old);
            if !has(&piece.here) && !has(&piece.speakers) {
                continue;
            }
            let piece = Arc::make_mut(piece);
            let names = piece.here.iter_mut().chain(&mut piece.speakers);
            let names = names.filter(|name| *name == old);
            names.for_each(|name| new.clone_into(name));
        }
    }

    pub fn change_cast(&mut self, change: impl Fn(&mut Stage)) {
        change(&mut self.stage);
        self.kept.iter_mut().for_each(|(_, stage)| change(stage));
    }

    pub fn recent(&self) -> usize {
        let mut long = 0;
        let is_before = |id: u32| self.order(id) <= self.order(self.now);
        let pieces = self.pieces.iter().rev().take(RECENT);
        let whole = pieces.enumerate().take_while(|(place, piece)| {
            long += piece.text.len();
            is_before(piece.chapter) && (*place < LEAST || long <= WHOLE)
        });
        self.pieces.len() - whole.count()
    }

    pub fn latest(&self) -> &[Arc<Piece>] {
        &self.pieces[self.recent()..]
    }

    pub fn words(&self) -> usize {
        let pieces = self.pieces.iter().filter(|piece| !piece.is_out);
        pieces.map(|piece| count(&piece.text)).sum()
    }

    pub fn last_by(&self, by: By) -> Option<&Arc<Piece>> {
        self.pieces.iter().rev().find(|piece| piece.by == by)
    }

    pub fn waiting(&self) -> usize {
        let is_waiting = |piece: &&Arc<Piece>| piece.is_waiting();
        self.pieces.iter().filter(is_waiting).count()
    }

    pub fn so_far(&self) -> String {
        let range = self.range(self.now);
        let own = self.pieces[range].iter().rev();
        let told = own.map(|piece| piece.happened.as_str());
        let mut told: Vec<&str> = told.filter(|text| !text.is_empty()).take(3).collect();
        told.reverse();
        told.join(" ")
    }

    pub fn seams(&self, chapter: u32) -> Vec<(Range<usize>, u32, By)> {
        let mut at = 0;
        let pieces = self.pieces[self.range(chapter)].iter();
        let pieces = pieces.filter(|piece| !piece.is_out);
        let seams = pieces.map(|piece| {
            let from = at + piece.gap.len();
            at = from + piece.text.len();
            (from..at, piece.id, piece.by)
        });
        seams.collect()
    }

    pub fn is_whole(&self, range: Range<usize>) -> bool {
        self.pieces[range].iter().all(|piece| !piece.is_waiting())
    }
}

pub fn prose(pieces: &[Arc<Piece>]) -> String {
    let mut prose = String::new();
    for (place, piece) in pieces.iter().enumerate() {
        if place > 0 {
            let is_new = pieces[place - 1].chapter != piece.chapter;
            prose.push_str(if is_new { "\n\n" } else { &piece.gap });
        }
        prose.push_str(&piece.text);
    }
    prose
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::samples::book;

    #[test]
    fn taking_back_a_piece_takes_back_what_it_changed() {
        let mut book = book();
        book.add(By::Writer, "Jem opens the door.", Vec::new());
        book.add(By::Mate, "Captain Rook stands there.", Vec::new());
        book.stage.add(Card::new("Captain Rook", Owner::Shared));
        book.stage.place = "the cellar".into();
        book.learn(Note::open("What does Rook want here?"), book.pieces[1].id);
        book.change_cast(|stage| {
            if let Some(card) = stage.card_mut("Mara") {
                card.set(Field::Look, "red hair");
            }
        });
        let piece = book.take_back().unwrap();
        assert_eq!(piece.text, "Captain Rook stands there.");
        assert!(book.stage.card("Rook").is_none() && book.notes.is_empty());
        assert_eq!(book.stage.place, "the old inn");
        assert_eq!(book.stage.card("Mara").unwrap().look, "red hair");
        book.take_back();
        assert!(book.take_back().is_none());
    }

    #[test]
    fn a_story_from_a_file_is_brought_into_its_limits() {
        let mut book = book();
        book.add(By::Mate, &"x".repeat(PIECE * 2), Vec::new());
        book.add(By::Mate, " ", Vec::new());
        book.kept.push((99, Stage::default()));
        for count in 0..490 {
            book.stage.cast.push(Card {
                is_here: false,
                ..Card::new(&format!("P{count}"), Owner::Shared)
            });
        }
        book.stage.cast[1].tone.pitch = 100;
        let book = book.checked();
        assert_eq!((book.pieces.len(), book.kept.len()), (1, 1));
        assert_eq!(book.pieces[0].text.chars().count(), PIECE);
        assert_eq!(book.stage.cast.len(), 400);
        assert!(book.stage.card("Mara").unwrap().tone.pitch == 6);
    }

    #[test]
    fn the_prose_goes_on_in_an_open_sentence() {
        let mut book = book();
        book.add(By::Writer, "Jem opens the door and", Vec::new());
        book.add(By::Mate, "the lamp goes out.", Vec::new());
        book.add(By::Writer, "\"Who is there?\"", Vec::new());
        let wanted = "Jem opens the door and the lamp goes out.\n\n\"Who is there?\"";
        assert_eq!(prose(&book.pieces), wanted);
        assert_eq!(book.text(book.now), wanted);
        assert_eq!(book.words(), 12);
    }

    #[test]
    fn every_answer_keeps_its_versions_and_the_hand_of_the_writer() {
        let mut piece = Piece {
            by: By::Mate,
            text: "One.".into(),
            ..Piece::default()
        };
        assert!(piece.add_take("Two.") && !piece.is_by_hand());
        assert_eq!(
            (piece.text.as_str(), piece.take, piece.takes.len()),
            ("Two.", 1, 2)
        );
        piece.change("Two and a half.".into());
        assert!(piece.is_by_hand() && !piece.add_take("Three."));
        assert_eq!((piece.text.as_str(), piece.take), ("Two and a half.", 1));
        piece.pick(2);
        assert_eq!((piece.text.as_str(), piece.take), ("Three.", 2));
        assert_eq!(piece.takes, ["One.", "Two.", "Three.", "Two and a half."]);
        let mut piece = Piece {
            by: By::Mate,
            text: "Old.".into(),
            ..Piece::default()
        };
        piece.change("New.".into());
        assert_eq!(piece.takes, ["Old."]);
        for count in 0..250 {
            piece.pick(0);
            piece.add_take(&format!("{count}"));
        }
        assert_eq!(
            (piece.takes.len(), piece.text.as_str()),
            (MOST_TAKES, "249")
        );
    }

    #[test]
    fn what_happened_last_is_told_in_three_sentences() {
        let mut book = book();
        for count in 0..5 {
            book.add(By::Writer, "x", Vec::new());
            let place = book.pieces.len() - 1;
            book.piece_mut(place).unwrap().happened = format!("Thing {count}.");
        }
        assert_eq!(book.so_far(), "Thing 2. Thing 3. Thing 4.");
    }
}
