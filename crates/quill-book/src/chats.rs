use crate::book::{Book, By, Piece};
use crate::files::More;
use crate::words::{cut, short};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

const TITLE: usize = 120;
const MOST: usize = 10_000;
const MOST_PIECES: usize = 100_000;
const DRAFT: usize = 24_000;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Chat {
    pub id: u32,
    pub title: String,
    pub is_named: bool,
    pub draft: String,
    pub changed: u64,
    pub pieces: Vec<Arc<Piece>>,
    #[serde(skip)]
    pub more: More,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Desk {
    #[default]
    Story,
    Chat(u32),
}

impl Book {
    pub fn check_chats(&mut self) {
        self.chats.truncate(MOST);
        for chat in &mut self.chats {
            chat.title = short(&chat.title, TITLE);
            chat.draft = cut(&chat.draft, DRAFT);
            chat.pieces.truncate(MOST_PIECES);
            for piece in &mut chat.pieces {
                *piece = Arc::new(Piece::clone(piece).checked());
            }
            chat.pieces.retain(|piece| !piece.text.is_empty());
        }
    }

    pub fn chat(&self, id: u32) -> Option<&Chat> {
        self.chats.iter().find(|chat| chat.id == id)
    }

    pub fn chat_mut(&mut self, id: u32) -> Option<&mut Chat> {
        self.chats.iter_mut().find(|chat| chat.id == id)
    }

    pub fn new_chat(&mut self, title: &str) -> u32 {
        let id = self.next_id();
        self.chats.push(Chat {
            id,
            title: short(title, TITLE),
            ..Chat::default()
        });
        id
    }

    pub fn name_chat(&mut self, id: u32, title: &str, is_named: bool) {
        let title = short(title, TITLE);
        if let Some(chat) = self.chat_mut(id).filter(|_| !title.is_empty()) {
            (chat.title, chat.is_named) = (title, is_named);
        }
    }

    pub fn remove_chat(&mut self, id: u32) -> bool {
        let count = self.chats.len();
        self.chats.retain(|chat| chat.id != id);
        count != self.chats.len()
    }

    pub fn say(&mut self, chat: u32, by: By, text: &str) -> Option<u32> {
        let id = self.next_id();
        let chat = self.chat_mut(chat)?;
        let text = cut(text.trim(), DRAFT);
        if text.is_empty() || chat.pieces.len() >= MOST_PIECES {
            return None;
        }
        chat.pieces.push(Arc::new(Piece {
            id,
            by,
            text,
            is_read: true,
            ..Piece::default()
        }));
        Some(id)
    }

    pub fn take_from_chat(&mut self, chat: u32, id: u32) -> bool {
        let Some(chat) = self.chat_mut(chat) else {
            return false;
        };
        let count = chat.pieces.len();
        chat.pieces.retain(|piece| piece.id != id);
        count != chat.pieces.len()
    }

    pub fn leaf(&self, desk: Desk) -> &[Arc<Piece>] {
        match desk {
            Desk::Story => &self.pieces,
            Desk::Chat(id) => self.chat(id).map_or(&[], |chat| &chat.pieces),
        }
    }

    pub fn leaf_mut(&mut self, desk: Desk, piece: u32) -> Option<&mut Piece> {
        let pieces = match desk {
            Desk::Story => &mut self.pieces,
            Desk::Chat(id) => &mut self.chat_mut(id)?.pieces,
        };
        let piece = pieces.iter_mut().find(|own| own.id == piece)?;
        Some(Arc::make_mut(piece))
    }

    pub fn draft(&self, desk: Desk) -> &str {
        match desk {
            Desk::Story => &self.draft,
            Desk::Chat(id) => self.chat(id).map_or("", |chat| &chat.draft),
        }
    }

    pub fn set_draft(&mut self, desk: Desk, text: &str) {
        let text = cut(text, DRAFT);
        match desk {
            Desk::Story => self.draft = text,
            Desk::Chat(id) => {
                if let Some(chat) = self.chat_mut(id) {
                    chat.draft = text;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::samples::book;

    #[test]
    fn a_side_chat_never_changes_the_manuscript() {
        let mut book = book();
        book.add(By::Writer, "Jem waits.", Vec::new());
        let before = book.text(book.now);
        let chat = book.new_chat("  Planning ");
        book.say(chat, By::Writer, " What could happen next? ");
        let answer = book.say(chat, By::Mate, "The bell could ring.").unwrap();
        assert!(book.say(chat, By::Mate, " ").is_none() && book.say(9, By::Mate, "x").is_none());
        book.set_draft(Desk::Chat(chat), "And");
        book.set_draft(Desk::Story, "Jem");
        assert_eq!(
            (book.draft(Desk::Chat(chat)), book.draft(Desk::Story)),
            ("And", "Jem")
        );
        assert_eq!(book.leaf(Desk::Chat(chat)).len(), 2);
        book.leaf_mut(Desk::Chat(chat), answer)
            .unwrap()
            .change("No.".into());
        assert_eq!(
            book.leaf(Desk::Chat(chat))[1].takes,
            ["The bell could ring."]
        );
        assert_eq!(book.text(book.now), before);
        assert_eq!(book.pieces.len(), 1);
        assert!(book.remove_chat(chat) && !book.remove_chat(chat));
        assert!(book.leaf(Desk::Chat(chat)).is_empty());
    }
}
