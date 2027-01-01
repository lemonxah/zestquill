use super::{Change, Pen, Play, Trouble, Work};
use crate::ask::{self, Form, Job, Question, Side};
use crate::{checks, fellow, outside, prompts};
use quill_book::Ask;
use quill_book::book::{By, Card, Field, Owner};
use quill_book::chats::Desk;
use quill_book::notes::{Kind, Note};
use quill_book::words::{count, plain, short};
use serde_json::Value;

const LENGTH: u32 = 900;
const HEAT: f32 = 0.2;
const WARM: f32 = 0.7;
const BESIDE: &str = "How the author gets an answer: look for the lines above that answer the \
question, the older and the newer ones. Of two lines the newer one counts: who has died is dead. \
What plainly follows from a line counts as said. If no line names what is asked for, such as the \
colour of a coat or the reason for a habit, say that the book does not say it, even if the \
question sounds as if it did. If there is a line, answer in a short sentence of your own, with the \
number of the line behind it, like [1.1], and with nothing in it that the line does not tell.";
const LINE: &str = " Only if the author asks for a line of the book, give it word for word as it \
stands above, and never a line that does not stand there. If the author asks what it says or \
means, answer that first.";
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
        self.talk_about(chat, words, &Ask::end_of(at))
    }

    pub fn talk_about(&mut self, chat: u32, words: &str, ask: &Ask) -> bool {
        let draft = fellow::draft(&self.book, ask);
        let trouble = self.bar(words).or_else(|| self.bar(&draft));
        if trouble.is_some() || self.is_busy_at(Desk::Chat(chat)) {
            self.trouble = trouble;
            return false;
        }
        self.stop_idle();
        let Some(id) = self.book.say(chat, By::Writer, words) else {
            return false;
        };
        self.book.keep_ask(id, ask);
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
        if self.way.pen != Pen::Own && !self.is_talk_home {
            let question = self.talk_for(chat, before, wish, true)?;
            if outside::is_fit(&question, &self.book) {
                return Some(Question {
                    can_leave: true,
                    ..question
                });
            }
        }
        self.talk_for(chat, before, wish, false)
    }

    fn talk_for(
        &mut self,
        chat: u32,
        before: Option<u32>,
        wish: &str,
        is_outside: bool,
    ) -> Option<Question> {
        let pieces = &self.book.chat(chat)?.pieces;
        let end = pieces.iter().position(|piece| Some(piece.id) == before);
        let at = end.or(pieces.len().checked_sub(1));
        let ask = at.map_or(Ask::default(), |place| self.book.ask_of(&pieces[place]));
        let mut talk = fellow::turns(&self.book, &pieces[..end.unwrap_or(pieces.len())], &ask);
        let (then, sight) = fellow::seen_from(&self.book, &ask);
        let mut told = if is_outside {
            let last = talk.pop();
            talk.retain(|piece| {
                !piece.is_local && !outside::is_hot(&piece.text, self.book.is_adult)
            });
            talk.extend(last);
            let then = outside::copy(&then, 0);
            fellow::told_for(&then, &[], &talk, sight, super::LARGE)
        } else {
            fellow::told_for(&then, &self.shared, &talk, sight, super::ROOM)
        };
        told.words.push_str(&fellow::draft(&self.book, &ask));
        let mut turns = prompts::turns(&talk);
        let last = turns.pop_if(|(side, _)| *side == Side::Asks);
        let asked = last.map_or_else(|| "Go on.".to_owned(), |(_, text)| text);
        let is_open = wants_ideas(&asked);
        let (note, heat) = if is_open {
            (FRESH, WARM)
        } else {
            (BESIDE, HEAT)
        };
        let line = if !is_open && fellow::asks_for_words(&asked) {
            LINE
        } else {
            ""
        };
        let mut words = if told.words.is_empty() {
            asked
        } else {
            format!("{}\n{note}{line}\n\nThe author asks: {asked}", told.words)
        };
        if let Some(wrong) = &self.misquote {
            words.push_str(&format!(
                "\n\n(These words do not stand in the book: \"{}\" Look at the lines above again and answer with what really stands there.)",
                short(wrong, 200)
            ));
        }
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
            can_leave: false,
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
        let fine = self.fine_talk(text);
        if fine == Err(Trouble::Declined) && self.talk_comes_home() {
            return;
        }
        if self.misquote.is_none() {
            self.misquote = self.misquoted(text);
            if self.misquote.is_some() {
                return;
            }
        }
        (self.is_talk_home, self.misquote) = (false, None);
        let chat = self.talks.remove(0);
        match fine {
            Ok(text) => {
                let last = self.book.leaf(Desk::Chat(chat)).last();
                let last = last.map(|piece| (piece.id, self.book.ask_of(piece)));
                let ask = last.as_ref().map(|(_, ask)| ask.clone());
                let ask = ask.unwrap_or_default();
                self.touch(Change::Quiet);
                let id = self.book.say(chat, By::Mate, &text);
                if let Some(id) = id {
                    self.book.keep_ask(id, &ask);
                }
                if !self.is_out {
                    let asked = last.map(|(asked, _)| asked);
                    self.keep_here(chat, asked.into_iter().chain(id));
                }
                self.fresh = id;
                (self.is_resting, self.trouble) = (false, None);
            }
            Err(trouble) => self.trouble = Some(trouble),
        }
    }

    fn misquoted(&self, text: &str) -> Option<String> {
        let asked = self.talks.first().and_then(|chat| {
            let pieces = self.book.leaf(Desk::Chat(*chat)).iter().rev();
            let mut hers = pieces.filter(|piece| piece.by == By::Writer);
            hers.next().map(|piece| piece.text.as_str())
        });
        fellow::misquoted(&self.book, asked.unwrap_or_default(), text)
    }

    fn keep_here(&mut self, chat: u32, ids: impl Iterator<Item = u32>) {
        for id in ids {
            if let Some(piece) = self.book.leaf_mut(Desk::Chat(chat), id) {
                piece.is_local = true;
            }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::Way;
    use quill_book::chance::Chance;
    use quill_book::samples::{LATER, long};

    const NEXT: &str = "Mara puts it behind the clock.";
    const DRAFT: &str = "Jem holds the *letter* up to the lamp.\n\nIt smells of fish.";

    fn all(question: &Question) -> String {
        let turns = question.turns.iter().map(|(_, text)| text.as_str());
        let turns: String = turns.collect::<Vec<_>>().join("\n");
        [&question.system, &turns, &question.words]
            .map(String::as_str)
            .join("\n")
    }

    fn set() -> (Play, u32, u32) {
        let mut book = long();
        let chapter = book.chapters[1].id;
        let at = book.text(chapter).find(NEXT).unwrap();
        let text = book.text(chapter).replace(NEXT, &format!("\n\n{NEXT}"));
        book.rewrite(chapter, &text);
        let pin = book.pin(chapter, at + 2, false);
        let pad = book.new_pad(pin, 1).unwrap();
        book.pad_mut(pad).unwrap().text = DRAFT.into();
        let chat = book.new_chat("");
        let play = Play::new(book, Way::default(), Chance::from(2));
        (play, chat, pad)
    }

    #[test]
    fn a_question_from_a_pad_knows_the_draft_and_nothing_behind_its_place() {
        let (mut play, chat, pad) = set();
        assert!(play.talk(chat, "Where is the letter in the end?", 0));
        let question = play.ask().unwrap();
        let told = all(&question);
        assert!(told.contains(NEXT) && !told.contains("<draft>"), "{told}");
        play.answer(question.number, "Behind the clock [2.1].");
        let ask = Ask::from_pad(&play.book, pad).unwrap();
        assert!(play.talk_about(chat, "Does this fit?", &ask));
        let question = play.ask().unwrap();
        let told = all(&question);
        assert!(told.contains("in the middle of Chapter 2"), "{told}");
        assert!(told.contains("Jem holds the letter up to the lamp.\n\nIt smells of fish."));
        assert!(told.contains("One of them has no name on it"));
        assert!(!told.contains("behind the clock") && !told.contains("Behind the clock"));
        assert!(!LATER.iter().any(|(_, words)| told.contains(words)));
        play.answer(question.number, "It does [2.1].");
        let pieces = &play.book.chat(chat).unwrap().pieces;
        let asks: Vec<Ask> = pieces.iter().map(|own| play.book.ask_of(own)).collect();
        assert_eq!(
            asks.iter().map(|own| own.pad).collect::<Vec<_>>(),
            [None, None, Some(pad), Some(pad)]
        );
        assert_eq!(asks[2].pin, asks[3].pin);
        let last = pieces[3].id;
        assert!(play.run_again(Desk::Chat(chat), &[last], ""));
        let again = play.ask().unwrap();
        assert_eq!(all(&again), told);
    }

    #[test]
    fn a_long_draft_is_given_with_its_end() {
        let (mut play, chat, pad) = set();
        let text = format!("The first line. {}The last line.", "It rains. ".repeat(600));
        play.book.pad_mut(pad).unwrap().text = text;
        let ask = Ask::from_pad(&play.book, pad).unwrap();
        assert!(play.talk_about(chat, "Is it too long?", &ask));
        let told = play.ask().unwrap().words;
        assert!(told.contains("The last line.\n</draft>") && !told.contains("The first line."));
    }
}
