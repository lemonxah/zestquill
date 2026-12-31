use super::{Change, Play, Trouble, Work};
use crate::ask::{self, Form, Job, Question, Side};
use crate::{checks, fellow, prompts};
use quill_book::book::{By, Card, Field, Owner};
use quill_book::chats::Desk;
use quill_book::notes::{Kind, Note};
use quill_book::words::{count, plain, short};
use serde_json::Value;

const LENGTH: u32 = 900;
const HEAT: f32 = 0.2;
const WARM: f32 = 0.7;
const BESIDE: &str = "How the author gets an answer: look for the lines above that answer the \
question, the older and the newer ones, and tell in your own words what they say, with the number \
of each line behind it, like [1.1]. Of two lines the newer one counts: who has died is dead. If \
the question asks for something that no line names, such as the colour of a coat or the reason for \
a habit, say that the book does not say it, and name the line that comes closest.";
const FRESH: &str = "The newest lines count: who has died is dead. The ideas are told in a \
sentence or two each, not written as a scene, and they have no number.";
const INVENTS: [&str; 9] = [
    "idea",
    "ideas",
    "suggest",
    "suggestion",
    "suggestions",
    "invent",
    "brainstorm",
    "imagine",
    "what if",
];
const MOST: usize = 8;
const REFUSAL: usize = 60;
const NAMES_AT: usize = 4;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Keep {
    text: String,
    pub(super) chat: Option<u32>,
    chapter: Option<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Person,
    Note(Kind),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proposal {
    pub slot: Slot,
    pub name: String,
    pub text: String,
    pub chat: Option<u32>,
    pub chapter: Option<u32>,
}

impl Slot {
    pub const ALL: [(&str, Self); 12] = [
        ("character", Self::Person),
        ("place", Self::Note(Kind::Place)),
        ("group", Self::Note(Kind::Group)),
        ("history", Self::Note(Kind::History)),
        ("rule", Self::Note(Kind::Rule)),
        ("thing", Self::Note(Kind::Thing)),
        ("language", Self::Note(Kind::Language)),
        ("main line", Self::Note(Kind::Main)),
        ("side line", Self::Note(Kind::Side)),
        ("promise", Self::Note(Kind::Promise)),
        ("event", Self::Note(Kind::Event)),
        ("world", Self::Note(Kind::World)),
    ];

    pub fn name(self) -> &'static str {
        let known = Self::ALL.iter().find(|(_, slot)| *slot == self);
        known.map_or("way of writing", |(name, _)| name)
    }
}

fn proposal(line: &str, keep: &Keep) -> Option<Proposal> {
    let (kind, rest) = line.split_once(':')?;
    let kind = kind.trim().to_lowercase();
    let known = Slot::ALL.iter().find(|(name, _)| *name == kind)?;
    let (name, text) = rest.split_once('=').unwrap_or(("", rest));
    let text = short(text, 400);
    (!text.is_empty()).then(|| Proposal {
        slot: known.1,
        name: short(name, 60),
        text,
        chat: keep.chat,
        chapter: keep.chapter,
    })
}

fn wants_ideas(asked: &str) -> bool {
    let words = format!(" {} ", plain(asked).join(" "));
    INVENTS
        .iter()
        .any(|own| words.contains(&format!(" {own} ")))
}

impl Play {
    pub fn talk(&mut self, chat: u32, words: &str, at: u32) -> bool {
        let trouble = self.bar(words);
        if trouble.is_some() || self.is_busy_at(Desk::Chat(chat)) {
            self.trouble = trouble;
            return false;
        }
        self.stop_idle();
        let id = self.book.say(chat, By::Writer, words);
        let piece = id.and_then(|id| self.book.leaf_mut(Desk::Chat(chat), id));
        let Some(piece) = piece else {
            return false;
        };
        piece.chapter = at;
        self.talks.push(chat);
        self.touch(Change::Quiet);
        true
    }

    pub fn talk_on(&mut self, chat: u32) {
        let is_free = !self.is_busy_at(Desk::Chat(chat));
        let pieces = self.book.leaf(Desk::Chat(chat));
        if is_free && !pieces.is_empty() {
            self.stop_idle();
            self.talks.push(chat);
        }
    }

    pub fn end_talk(&mut self, chat: u32, text: &str) {
        let is_told = matches!(self.now, Some(Work::Talk)) && self.talks.first() == Some(&chat);
        let text = checks::whole(text);
        if is_told && !text.is_empty() {
            self.now = None;
            self.hear_talk(&text);
        }
        self.stop_at(Desk::Chat(chat));
    }

    pub fn edit_talk(&mut self, chat: u32, id: u32, text: &str) -> bool {
        let text = super::piece(text);
        if let Some(trouble) = self.bar(&text) {
            self.trouble = Some(trouble);
            return false;
        }
        let piece = self.book.leaf_mut(Desk::Chat(chat), id);
        let Some(piece) = piece.filter(|_| !text.is_empty()) else {
            return false;
        };
        if piece.text != text {
            piece.change(text);
        }
        self.touch(Change::Quiet);
        true
    }

    pub(super) fn talking(&mut self) -> Option<Question> {
        let chat = *self.talks.first()?;
        self.talk_before(chat, None, "")
    }

    pub(super) fn talk_before(
        &mut self,
        chat: u32,
        before: Option<u32>,
        wish: &str,
    ) -> Option<Question> {
        let pieces = &self.book.chat(chat)?.pieces;
        let end = pieces.iter().position(|piece| Some(piece.id) == before);
        let at = end.or(pieces.len().checked_sub(1));
        let at = at.map_or(0, |place| pieces[place].chapter);
        let talk = fellow::turns(&self.book, &pieces[..end.unwrap_or(pieces.len())], at);
        let room = if self.way.is_large {
            super::LARGE
        } else {
            super::ROOM
        };
        let then = fellow::view(&self.book, at);
        let is_whole = fellow::is_whole(&self.book, at);
        let told = fellow::told_for(&then, &self.shared, &talk, is_whole, room);
        let mut turns = prompts::turns(&talk);
        let last = turns.pop_if(|(side, _)| *side == Side::Asks);
        let asked = last.map_or_else(|| "Go on.".to_owned(), |(_, text)| text);
        let is_open = wants_ideas(&asked);
        let (note, heat) = if is_open {
            (FRESH, WARM)
        } else {
            (BESIDE, HEAT)
        };
        let mut words = if told.words.is_empty() {
            asked
        } else {
            format!("{}\n{note}\n\nThe author asks: {asked}", told.words)
        };
        if !wish.is_empty() {
            words.push_str(&format!("\n\n(For this answer: {wish})"));
        }
        self.used = told.used;
        Some(Question {
            number: self.number,
            job: Job::Talk,
            system: told.system,
            turns,
            words,
            form: None,
            length: LENGTH,
            heat,
        })
    }

    pub(super) fn fine_talk(&self, text: &str) -> Result<String, Trouble> {
        let text = text.trim();
        if text.is_empty() {
            return Err(Trouble::Silent);
        }
        if checks::is_refusal(text) && count(text) < REFUSAL {
            return Err(Trouble::Declined);
        }
        match self.bar(text) {
            Some(trouble) => Err(trouble),
            None => Ok(fellow::labelled(&self.book, text)),
        }
    }

    pub(super) fn hear_talk(&mut self, text: &str) {
        if self.talks.is_empty() {
            return;
        }
        let chat = self.talks.remove(0);
        match self.fine_talk(text) {
            Ok(text) => {
                let at = self.book.leaf(Desk::Chat(chat)).last();
                let at = at.map_or(0, |piece| piece.chapter);
                self.touch(Change::Quiet);
                let id = self.book.say(chat, By::Mate, &text);
                let piece = id.and_then(|id| self.book.leaf_mut(Desk::Chat(chat), id));
                if let Some(piece) = piece {
                    piece.chapter = at;
                }
                self.fresh = id;
                (self.is_resting, self.trouble) = (false, None);
            }
            Err(trouble) => self.trouble = Some(trouble),
        }
    }

    pub(super) fn unnamed_chat(&self) -> Option<Work> {
        let is_open =
            |chat: &&quill_book::book::Chat| !chat.is_named && chat.pieces.len() >= NAMES_AT;
        let chat = self.book.chats.iter().find(is_open)?;
        Some(Work::NameChat(chat.id))
    }

    pub(super) fn naming(&self, chat: u32) -> Option<(String, String, Form)> {
        let pieces = &self.book.chat(chat)?.pieces;
        let lines = pieces.iter().take(NAMES_AT);
        let lines: Vec<String> = lines.map(|piece| short(&piece.text, 300)).collect();
        Some(prompts::chat_title(&lines.join("\n")))
    }

    pub(super) fn name_chat(&mut self, chat: u32, value: &Value) {
        let title = ask::field(value, "title");
        let title = title.trim_matches(['"', '.']);
        if let Some(chat) = self.book.chat_mut(chat) {
            chat.is_named = true;
        }
        self.book.name_chat(chat, title, true);
    }

    pub fn keep(&mut self, text: &str, chat: Option<u32>, chapter: Option<u32>) {
        self.stop_idle();
        self.proposals.clear();
        let keep = Keep {
            text: text.trim().to_owned(),
            chat,
            chapter,
        };
        self.keep = Some(keep).filter(|keep| !keep.text.is_empty());
    }

    pub fn drop_keep(&mut self) {
        if matches!(self.now, Some(Work::Keep)) {
            self.now = None;
        }
        self.keep = None;
        self.proposals.clear();
    }

    pub fn is_keeping(&self) -> bool {
        self.keep.is_some()
    }

    pub(super) fn keeping(&self) -> Option<(String, String, Form)> {
        let text = &self.keep.as_ref()?.text;
        let kinds: Vec<&str> = Slot::ALL.iter().map(|(name, _)| *name).collect();
        Some(prompts::keep(&self.book, text, &kinds, MOST))
    }

    pub fn propose(&mut self, value: &Value) {
        let Some(keep) = self.keep.take() else {
            return;
        };
        let lines = ask::list(value, "entries").into_iter().take(MOST);
        self.proposals = lines.filter_map(|line| proposal(&line, &keep)).collect();
        if self.proposals.is_empty() {
            self.proposals.push(Proposal {
                slot: Slot::Note(Kind::World),
                name: String::new(),
                text: short(&keep.text, 400),
                chat: keep.chat,
                chapter: keep.chapter,
            });
        }
    }

    pub fn accept_proposal(&mut self, place: usize) {
        if place >= self.proposals.len() {
            return;
        }
        let own = self.proposals.remove(place);
        self.touch(Change::Things);
        match own.slot {
            Slot::Person => self.accept_person(&own),
            Slot::Note(kind) => {
                self.book.note(Note {
                    is_own: true,
                    chat: own.chat,
                    chapter: own.chapter.filter(|_| kind == Kind::Event),
                    ..Note::new(kind, &own.name, &own.text)
                });
            }
        }
    }

    fn accept_person(&mut self, own: &Proposal) {
        let name = if own.name.is_empty() {
            short(&own.text, 40)
        } else {
            own.name.clone()
        };
        if self.book.stage.card(&name).is_none() {
            self.add_card(&name);
        }
        self.tune(&name, |card: &mut Card| {
            let free = [Field::Who, Field::History, Field::Wants];
            let free = free.into_iter().find(|part| card.field(*part).is_empty());
            match free {
                Some(Field::Who) if own.text != name => card.set(Field::Who, &own.text),
                _ => {
                    let known = format!("{} {}", card.history, own.text);
                    card.set(Field::History, &known);
                }
            }
        });
    }

    pub fn to_chapter(&mut self, chapter: u32, by: By, text: &str, at: Option<usize>) -> bool {
        let text = super::piece(text);
        if text.is_empty() || self.is_busy() || self.bar(&text).is_some() {
            self.trouble = self.bar(&text);
            return false;
        }
        self.touch(Change::Step);
        let old = self.book.text(chapter);
        let place = at.filter(|at| old.is_char_boundary(*at) && *at < old.trim_end().len());
        match place {
            None if chapter == self.book.now || self.book.now == 0 => {
                self.add_piece(by, &text, Vec::new());
            }
            None => {
                self.book
                    .rewrite(chapter, &format!("{}\n\n{text}", old.trim_end()));
            }
            Some(at) => {
                let new = [&old[..at], "\n\n", text.as_str(), "\n\n", &old[at..]].concat();
                self.book.rewrite(chapter, &new);
            }
        }
        self.touch(Change::Quiet);
        true
    }

    pub fn owner_of(&self, name: &str) -> Option<Owner> {
        self.book.stage.card(name).map(|card| card.owner)
    }
}
