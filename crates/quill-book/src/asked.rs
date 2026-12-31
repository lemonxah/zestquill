use crate::book::{Book, Piece};
use crate::files::Loose;
use crate::pins::Pin;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;

const MOST: usize = 200_000;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ask {
    pub id: u32,
    pub chapter: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pin: Option<Pin>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pad: Option<u32>,
    #[serde(flatten)]
    pub more: Loose,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Asked {
    pub questions: Vec<Ask>,
    #[serde(flatten)]
    pub more: Loose,
}

impl Ask {
    pub fn end_of(chapter: u32) -> Self {
        Self {
            chapter,
            ..Self::default()
        }
    }

    pub fn from_pad(book: &Book, pad: u32) -> Option<Self> {
        let pin = book.pad(pad)?.pin.clone();
        Some(Self {
            chapter: pin.as_ref().map_or(0, |pin| pin.chapter),
            pin,
            pad: Some(pad),
            ..Self::default()
        })
    }

    fn is_plain(&self) -> bool {
        self.pin.is_none() && self.pad.is_none() && self.more.is_empty()
    }
}

impl Asked {
    pub fn is_empty(&self) -> bool {
        self.questions.is_empty() && self.more.is_empty()
    }
}

impl Book {
    pub fn ask_of(&self, piece: &Piece) -> Ask {
        let mut known = self.asked.questions.iter().rev();
        let known = known.find(|own| own.id == piece.id).cloned();
        Ask {
            id: piece.id,
            chapter: piece.chapter,
            ..known.unwrap_or_default()
        }
    }

    pub fn keep_ask(&mut self, id: u32, ask: &Ask) {
        let mut pieces = self.chats.iter_mut().flat_map(|chat| &mut chat.pieces);
        if let Some(piece) = pieces.find(|piece| piece.id == id) {
            Arc::make_mut(piece).chapter = ask.chapter;
        }
        self.asked.questions.retain(|own| own.id != id);
        if !ask.is_plain() {
            self.asked.questions.push(Ask { id, ..ask.clone() });
        }
    }

    pub(crate) fn all_asked(&self) -> Asked {
        let pieces = self.chats.iter().flat_map(|chat| &chat.pieces);
        let asks = pieces.map(|piece| self.ask_of(piece));
        Asked {
            questions: asks
                .filter(|ask| ask.chapter > 0 || !ask.is_plain())
                .collect(),
            more: self.asked.more.clone(),
        }
    }

    pub(crate) fn take_asked(&mut self, asked: Asked) {
        let all = asked.questions.into_iter().take(MOST);
        let mut all: BTreeMap<u32, Ask> = all.map(|ask| (ask.id, ask)).collect();
        self.asked = Asked {
            questions: Vec::new(),
            more: asked.more,
        };
        for piece in self.chats.iter_mut().flat_map(|chat| &mut chat.pieces) {
            if let Some(ask) = all.remove(&piece.id) {
                Arc::make_mut(piece).chapter = ask.chapter;
                if !ask.is_plain() {
                    self.asked.questions.push(ask);
                }
            }
        }
    }

    fn found(&self, pin: &Pin) -> Option<Pin> {
        self.chapter(pin.chapter)?;
        let mut pin = pin.clone();
        pin.find(&self.text(pin.chapter));
        Some(pin)
    }

    pub fn reach(&self, ask: &Ask) -> Option<(usize, usize)> {
        self.chapter(ask.chapter)?;
        let pin = ask.pin.as_ref().and_then(|pin| self.found(pin));
        let at = pin.and_then(|pin| self.spot(&pin));
        Some((self.order(ask.chapter), at.unwrap_or(usize::MAX)))
    }

    pub fn up_to(&self, pin: &Pin) -> Option<Self> {
        let pin = self.found(pin)?;
        let mut book = self.clone();
        book.release();
        book.play_at(&pin, None);
        book.is_inside().then(|| {
            book.hold();
            book.at(book.moment()).into_owned()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::By;
    use crate::samples::long;

    #[test]
    fn a_book_up_to_a_place_holds_nothing_that_comes_after_it() {
        let book = long();
        let chapter = book.chapters[10].id;
        let at = book.text(chapter).find("He ran").unwrap();
        let start = book.pin(chapter, 0, false).unwrap();
        let mut split = book.clone();
        let text = split.text(chapter).replace(" He ran", "\n\nHe ran");
        split.rewrite(chapter, &text);
        let pin = split.pin(chapter, at + 1, false).unwrap();
        let then = split.up_to(&pin).unwrap();
        assert!(
            then.text(chapter).ends_with("a deserter."),
            "{:?}",
            then.text(chapter)
        );
        assert_eq!(then.chapters.len(), 11);
        assert!(!format!("{:?}", then.pieces).contains("He ran"));
        let before = split.up_to(&start).unwrap();
        assert_eq!(before.text(chapter), "");
        let end = split.pin_end(chapter).unwrap();
        assert!(split.up_to(&end).is_none());
    }

    #[test]
    fn a_question_keeps_its_place_and_an_earlier_place_is_reached_first() {
        let mut book = long();
        let (one, two) = (book.chapters[0].id, book.chapters[1].id);
        let pin = book.pin(two, 0, false);
        let pad = book.new_pad(pin, 1).unwrap();
        let chat = book.new_chat("");
        let ids = [1, 2, 3].map(|_| book.say(chat, By::Writer, "Who?").unwrap());
        let ask = Ask::from_pad(&book, pad).unwrap();
        book.keep_ask(ids[0], &ask);
        book.keep_ask(ids[1], &Ask::end_of(two));
        let asks: Vec<Ask> = book.chats[0]
            .pieces
            .iter()
            .map(|own| book.ask_of(own))
            .collect();
        assert_eq!((asks[0].pad, asks[0].chapter), (Some(pad), two));
        assert!(book.reach(&asks[0]) < book.reach(&asks[1]));
        assert!(book.reach(&Ask::end_of(one)) < book.reach(&asks[0]));
        assert_eq!(book.reach(&asks[2]), None);
        let all = book.all_asked();
        assert_eq!(all.questions.len(), 2);
        book.asked = Asked::default();
        book.keep_ask(ids[1], &Ask::default());
        book.take_asked(all);
        let again: Vec<Ask> = book.chats[0]
            .pieces
            .iter()
            .map(|own| book.ask_of(own))
            .collect();
        assert_eq!(again, asks);
    }
}
