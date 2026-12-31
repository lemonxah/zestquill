use crate::book::{Owner, Piece};
use crate::cast::{Card, Stage};
use crate::words::plain;
use std::sync::Arc;

fn is_told(card: &Card, pieces: &[Arc<Piece>]) -> bool {
    pieces
        .iter()
        .any(|piece| piece.speakers.contains(&card.name) || card.is_named(&plain(&piece.text)))
}

fn was_here(card: &Card, pieces: &[Arc<Piece>]) -> bool {
    pieces.iter().any(|piece| piece.here.contains(&card.name))
}

impl Card {
    fn is_own(&self) -> bool {
        self.is_kept || self.is_pinned || self.owner != Owner::Shared
    }

    fn is_same(&self, then: &Self) -> bool {
        self.name == then.name || self.others.contains(&then.name)
    }

    fn back_to(&mut self, then: &Self) {
        self.is_here = then.is_here;
        self.place.clone_from(&then.place);
        (self.last, self.seen) = (then.last, then.seen);
        if !self.is_kept {
            self.name.clone_from(&then.name);
            self.others.clone_from(&then.others);
            (self.age, self.pronoun) = (then.age, then.pronoun);
        }
    }
}

impl Stage {
    pub fn back_to(&mut self, then: &Self, left: &[Arc<Piece>], gone: &[Arc<Piece>]) {
        self.place.clone_from(&then.place);
        self.cast.retain_mut(|card| {
            let known = then.cast.iter().find(|own| own.name == card.name);
            let known = known.or_else(|| then.cast.iter().find(|own| card.is_same(own)));
            if let Some(known) = known {
                card.back_to(known);
                return true;
            }
            let is_from_gone = is_told(card, gone) && !is_told(card, left);
            card.is_own() || !is_from_gone || was_here(card, left)
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::book::{Book, By, Field};
    use crate::samples::book;
    use crate::steps::Steps;

    fn told() -> Book {
        let mut book = book();
        book.add(By::Writer, "Jem opens the door.", Vec::new());
        book.add(By::Mate, "Captain Rook stands there.", Vec::new());
        book
    }

    fn names(book: &Book) -> Vec<&str> {
        let cast = book.stage.cast.iter();
        cast.map(|card| card.name.as_str()).collect()
    }

    #[test]
    fn a_card_made_by_hand_stays_when_the_last_turn_is_taken_back() {
        let mut book = told();
        book.stage.cast.push(Card {
            is_kept: true,
            who: "the ferryman's sister".into(),
            ..Card::new("Captain Rook", Owner::Shared)
        });
        book.take_back();
        assert_eq!(names(&book), ["Jem", "Mara", "Tobin", "Captain Rook"]);
        assert_eq!(book.stage.cast[3].who, "the ferryman's sister");
    }

    #[test]
    fn what_was_written_on_a_card_stays_when_the_last_turn_is_taken_back() {
        let mut book = told();
        let mara = book.stage.card_mut("Mara").unwrap();
        mara.set(Field::Look, "red hair");
        mara.set(Field::Age, "52");
        (mara.is_kept, mara.is_here) = (true, false);
        book.take_back();
        let mara = book.stage.card("Mara").unwrap();
        assert_eq!((mara.look.as_str(), mara.age), ("red hair", Some(52)));
        assert!(mara.is_here);
    }

    #[test]
    fn a_card_of_the_story_goes_only_with_the_text_that_tells_of_it() {
        let mut book = told();
        book.stage.add(Card::new("Captain Rook", Owner::Shared));
        book.stage.add(Card::new("Anna", Owner::Shared));
        book.add(By::Writer, "Jem looks at Rook.", Vec::new());
        for (_, stage) in &mut book.kept {
            stage.cast.clear();
        }
        book.take_back();
        assert_eq!(names(&book).len(), 5);
        book.take_back();
        assert_eq!(names(&book), ["Jem", "Mara", "Tobin", "Anna"]);
    }

    #[test]
    fn a_name_that_the_story_gave_goes_with_the_text() {
        let mut book = told();
        book.kept[1].1.add(Card::new("the old man", Owner::Shared));
        let mut man = Card::new("the old man", Owner::Shared);
        man.age = Some(70);
        book.stage.add(man);
        book.stage.call("the old man", "Captain Rook");
        book.take_back();
        let man = book.stage.card("the old man").unwrap();
        assert_eq!((man.name.as_str(), man.age), ("the old man", None));
        assert!(man.others.is_empty());
    }

    #[test]
    fn cards_stay_when_the_end_is_rewritten_and_the_change_is_undone() {
        let mut book = told();
        for (_, stage) in &mut book.kept {
            stage.cast.clear();
        }
        for card in &mut book.stage.cast {
            card.is_kept = card.name != "Mara";
        }
        let mut steps = Steps::default();
        let first = book.text(book.now);
        steps.note(&book);
        book.rewrite(book.now, "Jem opens the door.");
        assert_eq!(names(&book), ["Jem", "Mara", "Tobin"]);
        steps.note(&book);
        let more = format!("{first}\n\nMara waits.\n\nTobin laughs.");
        book.rewrite(book.now, &more);
        steps.back(&mut book);
        steps.back(&mut book);
        assert_eq!(book.text(book.now), first);
        assert_eq!(names(&book), ["Jem", "Mara", "Tobin"]);
    }
}
