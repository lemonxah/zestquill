use super::play::{GOOSE, HERS, RAIN, own};
use super::*;
use crate::play::{DRAFT, FOOT, Message as Own, TURNS, Tab};
use quill_book::{By, Degree};
use quill_local::News as Heard;
use quill_mate::Job;

const FRAME: Duration = Duration::from_millis(16);

impl Rig {
    fn shown_until(&mut self) -> f32 {
        self.app.seat().pace.get().at()
    }

    fn frame(&mut self) -> f32 {
        let before = self.shown_until();
        std::thread::sleep(FRAME);
        self.lasting.look(&self.app);
        self.shown_until() - before
    }

    fn runs_in(&mut self) {
        let start = Instant::now();
        while self.app.seat().is_flowing() {
            assert!(self.frame() >= 0.0);
            assert!(start.elapsed() < Duration::from_secs(10));
        }
    }

    fn all_places(&self) -> (Vec<(String, Rectangle)>, [Rectangle; 3]) {
        (
            self.frames(),
            [FOOT, DRAFT, TURNS].map(|id| self.bounds(id)),
        )
    }

    fn comes(&mut self, number: u32, text: &str) {
        for word in text.split_inclusive(' ') {
            self.app.play_heard(number, Heard::Piece(word.into()));
            assert!(self.frame() >= 0.0);
        }
    }
}

#[test]
fn a_turn_runs_in_and_the_book_gets_the_text_as_it_came() {
    let mut rig = Rig::at_play();
    rig.answer(GOOSE);
    rig.say(HERS);
    let number = rig.until(Job::Tell).number;
    let places = rig.all_places();
    rig.comes(number, RAIN);
    assert_eq!(rig.all_places(), places);
    let at = rig.shown_until();
    assert!(at > 5.0 && at < RAIN.chars().count() as f32, "{at}");
    rig.app.play_heard(number, Heard::End(RAIN.into()));
    assert_eq!(rig.turns()[3], (By::Mate, RAIN.to_owned()));
    let fresh = rig.app.seat().fresh;
    assert_eq!(fresh, rig.book().pieces.last().map(|piece| piece.id));
    assert!(rig.shown_until() >= at && rig.app.seat().is_flowing());
    rig.runs_in();
    assert!(rig.shown_until() > 0.95 * RAIN.chars().count() as f32);
    assert_eq!(rig.all_places(), places);
    rig.say("\u{201c}Your roof is thirsty.\u{201d}");
    let number = rig.until(Job::Tell).number;
    rig.comes(number, "The lamp swings. ");
    assert!(rig.app.seat().fresh.is_none() && rig.shown_until() < 20.0);
}

#[test]
fn a_stop_while_text_runs_in_shows_all_that_was_there() {
    let mut rig = Rig::at_play();
    let number = rig.until(Job::Tell).number;
    let text = "Mara does not look up. The knife goes through the bread. She has";
    rig.app.play_heard(number, Heard::Piece(text.into()));
    rig.frame();
    assert!(rig.app.seat().is_flowing());
    rig.app.seat().story.since = None;
    rig.tell(own(Own::Press));
    let kept = "Mara does not look up. The knife goes through the bread.";
    assert_eq!(rig.turns()[1], (By::Mate, kept.to_owned()));
    assert!(!rig.app.seat().is_flowing() && rig.app.seat().fresh.is_none());
}

#[test]
fn a_turn_in_several_parts_runs_on_where_it_was() {
    let mut rig = Rig::at_play();
    rig.tell(own(Own::Words(Degree::High, "500".into())));
    rig.tell(own(Own::Turns(Degree::High)));
    rig.answer(GOOSE);
    rig.say(HERS);
    let number = rig.until(Job::Tell).number;
    rig.comes(number, RAIN);
    rig.app.play_heard(number, Heard::End(RAIN.into()));
    assert_eq!(rig.turns().len(), 3);
    let at = rig.shown_until();
    assert!(at > 5.0);
    let number = rig.until(Job::Tell).number;
    rig.comes(number, "Tobin gets up. ");
    assert!(rig.shown_until() > at, "{at} to {}", rig.shown_until());
}

#[test]
fn an_answer_in_the_side_chat_runs_in_and_can_be_selected_then() {
    let text = "Mara knows it. She put the letter behind the clock without a word [1.1].";
    let mut rig = Rig::at_play();
    rig.answer(GOOSE);
    rig.tell(own(Own::Tab(Tab::Talk)));
    rig.say("What does Mara know about the letter?");
    let number = rig.until(Job::Talk).number;
    rig.comes(number, text);
    let at = rig.shown_until();
    assert!(at > 3.0 && at < text.chars().count() as f32, "{at}");
    rig.app.play_heard(number, Heard::End(text.into()));
    rig.tell(own(Own::Arrived));
    assert!(rig.app.seat().fresh.is_some());
    rig.runs_in();
    let place = rig.place_of("Keep in the notes");
    rig.tell(own(Own::Arrived));
    assert!(rig.app.seat().fresh.is_none());
    assert_eq!(rig.place_of("Keep in the notes"), place);
}
