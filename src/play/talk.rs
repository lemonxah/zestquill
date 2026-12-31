use super::field::Field;
use super::seat::{Answer, AsOf, Seat, TOO_LONG, Tab, is_too_long};
use super::slate::Slate;
use crate::app::project::Project;
use iced::widget::text_editor::{Action, Content};
use quill_book::mark::unmarked;
use quill_book::words::short;
use quill_book::{Ask, Book, By, Desk, Piece};
use quill_mate::{Job, without_sources};

const TITLE: usize = 48;
const QUOTE: usize = 400;

fn has_words(book: &Book, chat: u32) -> bool {
    let chat = book.chat(chat);
    chat.is_some_and(|chat| !chat.pieces.is_empty() || !chat.draft.trim().is_empty())
}

fn quoted(text: &str) -> String {
    let text = unmarked(text.trim());
    let words: Vec<&str> = text.split_inclusive(char::is_whitespace).collect();
    let end = if words.len() > QUOTE { " \u{2026}" } else { "" };
    let text = words[..words.len().min(QUOTE)].concat();
    format!("\u{201c}{}{end}\u{201d}", text.trim_end())
}

impl Seat {
    pub(super) fn last_chat(book: &Book) -> Option<u32> {
        let chats = book.chats.iter();
        chats.max_by_key(|chat| chat.changed).map(|chat| chat.id)
    }

    pub fn open_chat(&mut self, project: &mut Project, chat: Option<u32>) {
        let old = self.chat.filter(|old| Some(*old) != chat);
        if let Some(old) = old.filter(|old| !has_words(&project.book, *old)) {
            project.set(|book| {
                book.remove_chat(old);
            });
        }
        self.chat = chat.filter(|chat| project.book.chat(*chat).is_some());
        self.talk = Slate::new(project.book.draft(self.talk_desk()));
        self.answers.clear();
    }

    fn own_chat(&mut self, project: &mut Project) -> u32 {
        if let Some(chat) = self.chat.filter(|chat| project.book.chat(*chat).is_some()) {
            return chat;
        }
        let mut id = 0;
        project.set(|book| id = book.new_chat(""));
        self.chat = Some(id);
        id
    }

    pub fn note_draft(&mut self, project: &mut Project, tab: Tab) {
        if tab == Tab::Story {
            let text = self.story.draft.text();
            project.set(|book| book.set_draft(Desk::Story, &text));
            return;
        }
        let text = self.talk.draft.text();
        if self.chat.is_none() && text.is_empty() {
            return;
        }
        let desk = Desk::Chat(self.own_chat(project));
        project.set(|book| book.set_draft(desk, &text));
    }

    pub fn quote(&mut self, project: &mut Project, text: &str) {
        let gap = if self.talk.draft.is_empty() {
            ""
        } else {
            "\n\n"
        };
        self.talk.draft.add(format!("{gap}{}\n\n", quoted(text)));
        self.note_draft(project, Tab::Talk);
    }

    pub fn as_of(&self, project: &Project, pad: Option<u32>) -> Ask {
        let book = &project.book;
        match self.as_of {
            AsOf::Whole => Ask::default(),
            AsOf::Chapter(id) if book.chapter(id).is_some() => Ask::end_of(id),
            AsOf::Here | AsOf::Chapter(_) => {
                let own = pad.and_then(|pad| Ask::from_pad(book, pad));
                own.unwrap_or_else(|| Ask::end_of(project.chapter_here().unwrap_or(0)))
            }
        }
    }

    pub fn has_open_question(&self, book: &Book) -> bool {
        let last = book.leaf(self.talk_desk()).last();
        last.is_some_and(|piece| piece.by == By::Writer)
    }

    pub fn ask(&mut self, project: &mut Project, pad: Option<u32>) -> bool {
        let words = self.talk.draft.text();
        if is_too_long(&words) {
            self.talk.trouble = Some(TOO_LONG.into());
            return false;
        }
        let is_empty = words.trim().is_empty();
        if is_empty && !self.has_open_question(&project.book) {
            return false;
        }
        let chat = self.own_chat(project);
        let desk = Desk::Chat(chat);
        if self.is_busy_at(desk) {
            return false;
        }
        if is_empty {
            self.lend(project, |play| play.talk_on(chat));
        } else {
            let ask = self.as_of(project, pad);
            if !self.lend(project, |play| play.talk_about(chat, words.trim(), &ask)) {
                self.note(desk);
                return false;
            }
            let title = short(&words, TITLE);
            project.set(|book| {
                if book.chat(chat).is_some_and(|chat| chat.title.is_empty()) {
                    book.name_chat(chat, &title, false);
                }
                if let Some(chat) = book.chat_mut(chat) {
                    chat.changed = crate::shelf::now();
                }
                book.set_draft(desk, "");
            });
            self.talk.draft = Field::new("");
        }
        self.wake();
        self.talk.begun();
        true
    }

    pub fn stop_talk(&mut self, project: &mut Project) {
        let Desk::Chat(chat) = self.talk_desk() else {
            return;
        };
        let desk = Desk::Chat(chat);
        let is_told = self.is_telling(Job::Talk, desk) && self.again(desk).is_none();
        let shown = if is_told {
            std::mem::take(&mut self.shown)
        } else {
            String::new()
        };
        self.lend(project, |play| play.end_talk(chat, &shown));
        self.play.take_fresh();
        self.still();
    }

    pub fn remove_chat(&mut self, project: &mut Project) -> bool {
        let Some(chat) = self.chat else {
            return false;
        };
        let desk = Desk::Chat(chat);
        if self.is_busy_at(desk) {
            self.play.stop_at(desk);
        }
        let had_words = has_words(&project.book, chat);
        let remove = |book: &mut Book| {
            book.remove_chat(chat);
        };
        if had_words {
            project.change_chat(chat, remove);
        } else {
            project.set(remove);
        }
        self.chat = None;
        let next = Self::last_chat(&project.book);
        self.open_chat(project, next);
        had_words
    }

    pub(super) fn edit_talk(
        &mut self,
        project: &mut Project,
        chat: u32,
        id: u32,
        text: &str,
    ) -> bool {
        self.play.book = project.book.clone();
        let is_kept = self.play.edit_talk(chat, id, text);
        self.play.take_change();
        if is_kept {
            let book = self.play.book.clone();
            project.change_leaf(chat, id, |own| *own = book);
        }
        is_kept
    }

    pub(super) fn undone_talk(&mut self, project: &mut Project) {
        let is_gone = |chat: &u32| project.book.chat(*chat).is_none();
        if let Some(chat) = self.chat.filter(is_gone) {
            self.play.stop_at(Desk::Chat(chat));
            self.chat = None;
        }
        if self.chat.is_none() {
            let next = Self::last_chat(&project.book);
            self.open_chat(project, next);
        }
        let known = project.book.draft(self.talk_desk());
        if known != self.talk.draft.text() {
            self.talk.draft = Field::new(known);
        }
    }

    pub fn settle(&mut self, book: &Book) {
        let desk = self.talk_desk();
        let pieces = book.leaf(desk);
        if pieces.is_empty() {
            return;
        }
        let from = pieces.len().saturating_sub(self.talk.many);
        let shown: Vec<&Piece> = pieces[from..].iter().map(AsRef::as_ref).collect();
        let answers = &mut self.answers;
        answers.retain(|id, _| shown.iter().any(|piece| piece.id == *id));
        for piece in shown.into_iter().filter(|piece| piece.by == By::Mate) {
            let known = answers.get(&piece.id);
            if known.is_none_or(|known| known.source != piece.text) {
                let answer = Answer {
                    source: piece.text.clone(),
                    content: Content::with_text(&unmarked(&piece.text)),
                };
                answers.insert(piece.id, answer);
            }
        }
    }

    pub fn read(&mut self, id: u32, action: Action) {
        if action.is_edit() {
            return;
        }
        if matches!(action, Action::Click(_)) {
            let others = self.answers.iter_mut().filter(|(own, _)| **own != id);
            for (_, answer) in others.filter(|(_, own)| own.content.selection().is_some()) {
                answer.content = Content::with_text(&unmarked(&answer.source));
            }
        }
        if let Some(answer) = self.answers.get_mut(&id) {
            answer.content.perform(action);
        }
    }

    pub fn has_selection(&self, id: u32) -> bool {
        let answer = self.answers.get(&id);
        let selected = answer.and_then(|answer| answer.content.selection());
        selected.is_some_and(|text| !text.trim().is_empty())
    }

    pub fn taken(&self, book: &Book, id: u32) -> String {
        let answer = self.answers.get(&id);
        let selected = answer.and_then(|answer| answer.content.selection());
        let selected = selected.filter(|text| !text.trim().is_empty());
        let text = selected.or_else(|| {
            let pieces = book.leaf(self.talk_desk()).iter();
            let mut pieces = pieces.filter(|piece| piece.id == id);
            pieces.next().map(|piece| piece.text.clone())
        });
        without_sources(book, &text.unwrap_or_default())
    }
}
