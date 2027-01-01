use crate::book::{Book, Chat, Piece};
use crate::branches::Branches;
use crate::cast::Stage;
use crate::chapters::Chapter;
use crate::files::Loose;
use crate::front::Matter;
use crate::genre::Genre;
use crate::idea::{Idea, Thought};
use crate::notes::Note;
use crate::origins::Origin;
use crate::pads::{Pad, Tie};
use crate::points::Point;
use crate::remarks::Remark;
use crate::spot::Spot;
use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

const MOST: usize = 200;
const PAUSE: Duration = Duration::from_secs(2);

#[derive(Clone, Debug)]
struct Step {
    pieces: Vec<Arc<Piece>>,
    chapters: Vec<Chapter>,
    points: Vec<Point>,
    thoughts: Vec<Thought>,
    idea: Idea,
    remarks: Vec<Remark>,
    ties: Vec<Tie>,
    play: Option<Spot>,
    now: u32,
}

#[derive(Clone, Debug)]
struct Things {
    stage: Stage,
    notes: Vec<Note>,
    sections: Vec<String>,
    names: [String; 3],
    matter: Matter,
    export: Loose,
    genre: Genre,
    origins: Vec<Origin>,
    branches: Branches,
}

#[derive(Clone, Debug)]
enum Kept {
    Text(Box<Step>),
    Things(Things),
    All(Box<Step>, Things),
    Many(Vec<Kept>),
    Chat(u32, Option<Box<Chat>>),
    Leaf(u32, u32, Option<Arc<Piece>>),
    Pad(u32, Option<Box<Pad>>),
    PadBack(Box<Pad>),
    ChatBack(Box<Chat>),
}

const NOTHING: Kept = Kept::Many(Vec::new());

#[derive(Clone, Debug, Default)]
pub struct Steps {
    back: Vec<Kept>,
    ahead: Vec<Kept>,
    typed: Option<(Instant, usize)>,
    filled: Option<(Instant, String)>,
}

impl Things {
    fn of(book: &Book) -> Self {
        Self {
            stage: book.stage.clone(),
            notes: book.notes.clone(),
            sections: book.sections.clone(),
            names: [&book.subtitle, &book.author, &book.language].map(String::clone),
            matter: book.matter.clone(),
            export: book.export.clone(),
            genre: book.genre.clone(),
            origins: book.origins.clone(),
            branches: book.branches.clone(),
        }
    }

    fn put(self, book: &mut Book) {
        (book.stage, book.notes, book.sections) = (self.stage, self.notes, self.sections);
        [book.subtitle, book.author, book.language] = self.names;
        (book.matter, book.export) = (self.matter, self.export);
        (book.genre, book.origins) = (self.genre, self.origins);
        book.branches = self.branches;
    }
}

impl Kept {
    fn like(&self, book: &Book) -> Self {
        match self {
            Self::Text(_) => Self::Text(Box::new(Step::of(book))),
            Self::Things(_) => Self::Things(Things::of(book)),
            Self::All(..) => Self::All(Box::new(Step::of(book)), Things::of(book)),
            Self::Many(all) => Self::Many(all.iter().map(|own| own.like(book)).collect()),
            Self::Chat(id, None) => chat_back(book, *id),
            Self::Chat(id, _) => Self::Chat(*id, book.chat(*id).cloned().map(Box::new)),
            Self::Leaf(chat, id, _) => Self::Leaf(*chat, *id, leaf(book, *chat, *id)),
            Self::Pad(id, None) => pad_back(book, *id),
            Self::Pad(id, _) => Self::Pad(*id, book.pad(*id).cloned().map(Box::new)),
            Self::PadBack(pad) if book.pad(pad.id).is_none() => Self::Pad(pad.id, None),
            Self::ChatBack(chat) if book.chat(chat.id).is_none() => Self::Chat(chat.id, None),
            Self::PadBack(_) | Self::ChatBack(_) => NOTHING,
        }
    }

    fn put(self, book: &mut Book) {
        match self {
            Self::Text(step) => step.put(book),
            Self::Things(things) => things.put(book),
            Self::All(step, things) => {
                step.put(book);
                things.put(book);
            }
            Self::Many(all) => all.into_iter().for_each(|own| own.put(book)),
            Self::Chat(id, chat) => match chat {
                Some(chat) => put_chat(book, *chat),
                None => drop(book.remove_chat(id)),
            },
            Self::Leaf(chat, id, piece) => {
                if let Some(chat) = book.chat_mut(chat) {
                    chat.pieces.retain(|known| known.id != id);
                    let place = chat.pieces.partition_point(|known| known.id < id);
                    piece
                        .into_iter()
                        .for_each(|piece| chat.pieces.insert(place, piece));
                }
            }
            Self::Pad(id, pad) => {
                match pad {
                    Some(pad) => put_pad(book, *pad),
                    None => book.drop_pad(id),
                }
                book.find_pads();
            }
            Self::PadBack(pad) if book.pad(pad.id).is_none() => {
                put_pad(book, *pad);
                book.find_pads();
            }
            Self::ChatBack(chat) if book.chat(chat.id).is_none() => put_chat(book, *chat),
            Self::PadBack(_) | Self::ChatBack(_) => {}
        }
    }
}

fn pad_back(book: &Book, id: u32) -> Kept {
    let pad = book.pad(id).cloned().map(Box::new);
    pad.map_or(NOTHING, Kept::PadBack)
}

fn chat_back(book: &Book, id: u32) -> Kept {
    let chat = book.chat(id).cloned().map(Box::new);
    chat.map_or(NOTHING, Kept::ChatBack)
}

fn put_chat(book: &mut Book, chat: Chat) {
    book.remove_chat(chat.id);
    let place = book.chats.partition_point(|known| known.id < chat.id);
    book.chats.insert(place, chat);
}

fn put_pad(book: &mut Book, pad: Pad) {
    book.drop_pad(pad.id);
    let place = book.pads.partition_point(|known| known.id < pad.id);
    book.pads.insert(place, pad);
}

fn leaf(book: &Book, chat: u32, id: u32) -> Option<Arc<Piece>> {
    let pieces = &book.chat(chat)?.pieces;
    pieces.iter().find(|piece| piece.id == id).cloned()
}

impl Step {
    fn of(book: &Book) -> Self {
        let chapters = book.chapters.iter().map(|own| Chapter {
            sums: Vec::new(),
            ..own.clone()
        });
        Self {
            pieces: book.pieces.clone(),
            chapters: chapters.collect(),
            points: book.points.clone(),
            thoughts: book.thoughts.clone(),
            idea: book.idea.clone(),
            remarks: book.remarks.clone(),
            ties: book.pad_ties(),
            play: book.play.clone(),
            now: book.now,
        }
    }

    fn put(self, book: &mut Book) {
        let new: BTreeSet<u32> = self.pieces.iter().map(|piece| piece.id).collect();
        let gone = book.pieces.iter().filter(|piece| !new.contains(&piece.id));
        let gone: Vec<Arc<Piece>> = gone.cloned().collect();
        let mut before = std::mem::replace(&mut book.pieces, self.pieces);
        before.sort_by_key(|piece| piece.id);
        for piece in &mut book.pieces {
            let known = before.binary_search_by_key(&piece.id, |piece| piece.id);
            let known = known.ok().map(|place| &before[place]);
            if known.is_none_or(|known| known.text != piece.text) {
                let piece = Arc::make_mut(piece);
                (piece.is_read, piece.is_passed) = (false, false);
            }
        }
        let mut chapters = std::mem::take(&mut book.chapters);
        for mut chapter in self.chapters {
            let known = chapters.iter_mut().find(|known| known.id == chapter.id);
            if let Some(known) = known {
                chapter.sums = std::mem::take(&mut known.sums);
            }
            book.chapters.push(chapter);
        }
        book.now = self.now;
        (book.points, book.thoughts) = (self.points, self.thoughts);
        (book.idea, book.remarks) = (self.idea, self.remarks);
        for id in book
            .chapters
            .iter()
            .map(|chapter| chapter.id)
            .collect::<Vec<_>>()
        {
            let own = &book.pieces[book.range(id)];
            let same = own.iter().take_while(|piece| !piece.is_waiting()).count();
            book.cut_sums(id, same);
        }
        book.go_back(&gone);
        book.kept.retain(|(id, _)| new.contains(id));
        book.arrange();
        book.play = self.play;
        book.tie_again(self.ties);
    }
}

impl Book {
    pub fn with_older(&self, older: &Self) -> Self {
        let mut new = self.clone();
        new.next = new.next.max(older.next);
        Step::of(older).put(&mut new);
        Things::of(older).put(&mut new);
        new.kept.clone_from(&older.kept);
        new.pieces.clone_from(&older.pieces);
        new.play.clone_from(&self.play);
        new.chapters.clone_from(&older.chapters);
        let chats = older.chats.iter().filter(|own| self.chat(own.id).is_none());
        chats.for_each(|own| put_chat(&mut new, own.clone()));
        let pads = older.pads.iter().filter(|own| self.pad(own.id).is_none());
        pads.for_each(|own| put_pad(&mut new, own.clone()));
        new.find_pads();
        new
    }
}

impl Steps {
    pub fn note_pad(&mut self, book: &Book, id: u32) {
        (self.typed, self.filled) = (None, None);
        self.push(pad_back(book, id));
    }

    pub fn note(&mut self, book: &Book) {
        (self.typed, self.filled) = (None, None);
        self.push(Kept::Text(Box::new(Step::of(book))));
    }

    pub fn note_things(&mut self, book: &Book) {
        (self.typed, self.filled) = (None, None);
        self.push(Kept::Things(Things::of(book)));
    }

    pub fn note_all(&mut self, book: &Book) {
        (self.typed, self.filled) = (None, None);
        self.push(Kept::All(Box::new(Step::of(book)), Things::of(book)));
    }

    pub fn note_whole(&mut self, book: &Book, new: &Book) {
        (self.typed, self.filled) = (None, None);
        let mut all = vec![Kept::All(Box::new(Step::of(book)), Things::of(book))];
        for chat in &book.chats {
            if new.chat(chat.id) != Some(chat) {
                all.push(Kept::Chat(chat.id, Some(Box::new(chat.clone()))));
            }
        }
        for pad in &book.pads {
            let is_same = |own: &Pad| (&own.name, &own.text) == (&pad.name, &pad.text);
            if !new.pad(pad.id).is_some_and(is_same) {
                all.push(Kept::Pad(pad.id, Some(Box::new(pad.clone()))));
            }
        }
        self.push(Kept::Many(all));
    }

    pub fn note_chat(&mut self, book: &Book, id: u32) {
        (self.typed, self.filled) = (None, None);
        self.push(chat_back(book, id));
    }

    pub fn note_leaf(&mut self, book: &Book, chat: u32, id: u32) {
        (self.typed, self.filled) = (None, None);
        self.push(Kept::Leaf(chat, id, leaf(book, chat, id)));
    }

    pub fn note_field(&mut self, book: &Book, field: &str, is_text: bool, now: Instant) {
        let is_going_on = self.filled.as_ref().is_some_and(|(since, own)| {
            now.saturating_duration_since(*since) < PAUSE && own == field
        });
        self.typed = None;
        self.filled = Some((now, field.to_owned()));
        if is_going_on {
            return;
        }
        self.push(if is_text {
            Kept::Text(Box::new(Step::of(book)))
        } else {
            Kept::Things(Things::of(book))
        });
    }

    pub fn rest(&mut self) {
        (self.typed, self.filled) = (None, None);
    }

    pub fn note_typing(&mut self, book: &Book, at: usize, now: Instant) {
        let is_going_on = self.typed.is_some_and(|(since, place)| {
            now.saturating_duration_since(since) < PAUSE && place.abs_diff(at) <= 1
        });
        (self.typed, self.filled) = (Some((now, at)), None);
        if !is_going_on {
            self.push(Kept::Text(Box::new(Step::of(book))));
        }
    }

    fn push(&mut self, kept: Kept) {
        self.ahead.clear();
        self.back.push(kept);
        let many = self.back.len().saturating_sub(MOST);
        self.back.drain(..many);
    }

    pub fn depth(&self) -> usize {
        self.back.len()
    }

    pub fn has_back(&self) -> bool {
        !self.back.is_empty()
    }

    pub fn is_talk_last(&self) -> bool {
        matches!(self.back.last(), Some(Kept::Chat(..) | Kept::Leaf(..)))
    }

    pub fn has_ahead(&self) -> bool {
        !self.ahead.is_empty()
    }

    pub fn back(&mut self, book: &mut Book) -> bool {
        let Some(step) = self.back.pop() else {
            return false;
        };
        (self.typed, self.filled) = (None, None);
        self.ahead.push(step.like(book));
        step.put(book);
        true
    }

    pub fn ahead(&mut self, book: &mut Book) -> bool {
        let Some(step) = self.ahead.pop() else {
            return false;
        };
        (self.typed, self.filled) = (None, None);
        self.back.push(step.like(book));
        step.put(book);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::book::By;
    use crate::chats::Desk;
    use crate::samples::book;

    fn told() -> Book {
        let mut book = book();
        book.add(By::Writer, "Jem opens the door.", Vec::new());
        book.add(By::Mate, "Mara looks up.", Vec::new());
        for place in 0..2 {
            book.piece_mut(place).unwrap().is_read = true;
        }
        book
    }

    #[test]
    fn typing_is_one_step_until_a_pause_or_another_place() {
        let mut book = told();
        let mut steps = Steps::default();
        let start = Instant::now();
        let first = book.text(book.now);
        let mut text = first.clone();
        for count in 0..5 {
            steps.note_typing(&book, text.len(), start + PAUSE / 5 * count);
            text.push('!');
            book.rewrite(book.now, &text);
        }
        steps.note_typing(&book, 0, start + PAUSE);
        book.rewrite(book.now, &format!("A {text}"));
        assert!(steps.back(&mut book));
        assert_eq!(book.text(book.now), text);
        assert!(steps.back(&mut book) && !steps.back(&mut book));
        assert_eq!(book.text(book.now), first);
        assert!(steps.ahead(&mut book) && steps.ahead(&mut book));
        assert_eq!(book.text(book.now), format!("A {text}"));
        assert!(!steps.has_ahead() && steps.has_back());
    }

    #[test]
    fn a_turn_can_be_undone_and_done_again() {
        let mut book = told();
        let mut steps = Steps::default();
        steps.note(&book);
        book.add(By::Writer, "Rook comes in.", Vec::new());
        book.stage.place = "the cellar".into();
        steps.back(&mut book);
        assert_eq!(
            (book.pieces.len(), book.stage.place.as_str()),
            (2, "the old inn")
        );
        assert!(book.is_whole(0..2));
        steps.ahead(&mut book);
        assert_eq!(book.pieces[2].text, "Rook comes in.");
        assert!(!book.pieces[2].is_read);
    }

    #[test]
    fn a_deleted_chapter_comes_back_with_its_place() {
        let mut book = told();
        let first = book.now;
        let second = book.new_chapter("Two");
        book.add(By::Writer, "Rain.", Vec::new());
        book.sum_up(first, 2, "Jem met Mara.");
        let mut steps = Steps::default();
        steps.note(&book);
        book.remove_chapter(first);
        steps.back(&mut book);
        assert_eq!(book.chapters[0].id, first);
        assert_eq!((book.now, book.range(second)), (second, 2..3));
        assert_eq!(book.text(first), "Jem opens the door.\n\nMara looks up.");
    }

    #[test]
    fn a_change_of_a_card_is_taken_back_without_touching_the_text() {
        let mut book = crate::samples::book();
        let mut steps = Steps::default();
        let now = Instant::now();
        let who = book.stage.card("Mara").unwrap().who.clone();
        for text in ["a", "an", "an innkeeper"] {
            steps.note_field(&book, "Mara who", false, now);
            book.stage.card_mut("Mara").unwrap().who = text.into();
        }
        steps.note(&book);
        book.add(By::Writer, "Jem leaves.", Vec::new());
        assert!(steps.back(&mut book));
        assert_eq!(book.stage.card("Mara").unwrap().who, "an innkeeper");
        assert!(steps.back(&mut book));
        assert_eq!(book.stage.card("Mara").unwrap().who, who);
        assert!(!steps.has_back());
        steps.ahead(&mut book);
        assert_eq!(book.stage.card("Mara").unwrap().who, "an innkeeper");
        steps.ahead(&mut book);
        assert!(book.pieces.last().unwrap().text.contains("Jem leaves."));
    }

    #[test]
    fn a_side_chat_stays_as_it_is_when_the_text_is_undone() {
        let mut book = told();
        let mut steps = Steps::default();
        let first = book.new_chat("One");
        steps.note(&book);
        book.add(By::Writer, "Rook comes in.", Vec::new());
        let ask = book.say(first, By::Writer, "Who is Rook?").unwrap();
        let said = book.say(first, By::Mate, "A captain.").unwrap();
        let second = book.new_chat("Two");
        steps.back(&mut book);
        assert_eq!((book.pieces.len(), book.chats.len()), (2, 2));
        steps.note_leaf(&book, first, ask);
        book.take_from_chat(first, ask);
        steps.note_leaf(&book, first, said);
        let piece = book.leaf_mut(Desk::Chat(first), said).unwrap();
        piece.change("A sailor.".into());
        let later = book.say(first, By::Writer, "And now?").unwrap();
        steps.note_chat(&book, first);
        book.remove_chat(first);
        assert_eq!(book.chats.len(), 1);
        steps.back(&mut book);
        assert_eq!((book.chats[0].id, book.chats[1].id), (first, second));
        let told = |book: &Book| -> Vec<(u32, String)> {
            let pieces = book.chat(first).unwrap().pieces.iter();
            pieces.map(|piece| (piece.id, piece.text.clone())).collect()
        };
        steps.back(&mut book);
        assert_eq!(told(&book)[0], (said, "A captain.".into()));
        steps.back(&mut book);
        let all: Vec<u32> = told(&book).into_iter().map(|(id, _)| id).collect();
        assert_eq!(all, [ask, said, later]);
        steps.ahead(&mut book);
        steps.ahead(&mut book);
        assert_eq!(told(&book)[0], (said, "A sailor.".into()));
        assert_eq!(told(&book).len(), 2);
    }

    #[test]
    fn a_change_of_text_and_cards_is_one_step() {
        let mut book = told();
        let mut steps = Steps::default();
        let id = book.think("A lamp").unwrap();
        steps.note_all(&book);
        book.drop_thought(id);
        book.stage.card_mut("Mara").unwrap().who = "Has a lamp".into();
        book.sections.push("Food".into());
        steps.back(&mut book);
        let who = &book.stage.card("Mara").unwrap().who;
        assert!(book.thoughts.len() == 1 && who != "Has a lamp" && book.sections.is_empty());
        steps.ahead(&mut book);
        assert!(book.thoughts.is_empty() && book.sections == ["Food"]);
    }
}
