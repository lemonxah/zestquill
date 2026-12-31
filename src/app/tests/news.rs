use super::play::own;
use super::{Message, Rig};
use crate::page::Act;
use crate::play::Message as Own;
use quill_book::{Degree, Mode};
use quill_mate::Job;

const SWINGS: &str = "The lamp swings on its chain. Tobin turns his cup upside down and counts \
                      three brown drops on the wood.";
const POINTS: &str = "Mara points at the bench by the fire and says nothing.";
const CUTS: &str = "Tobin cuts a loaf in half and pushes one piece across the counter.";
const CLOSE: &str =
    "They kiss on the bed in the back room. Mara shivers, and her fingers are warm.";

impl Rig {
    fn marked(&self) -> Vec<String> {
        let page = &self.app.project.as_ref().unwrap().page;
        let fresh = page.fresh.iter();
        fresh
            .map(|(from, until)| page.pages.copied(*from, *until))
            .collect()
    }
}

#[test]
fn what_came_last_is_marked_in_the_book_until_the_next_turn() {
    let mut rig = Rig::at_play();
    assert!(rig.marked().is_empty());
    rig.answer(SWINGS);
    assert_eq!(rig.marked(), [SWINGS]);
    let places = rig.frames();
    rig.show("news");
    rig.say("I sit down.");
    assert!(rig.marked().is_empty());
    assert_eq!(rig.frames(), places);
    rig.answer(POINTS);
    assert_eq!(rig.marked(), [POINTS]);
    let id = rig.book().pieces.last().unwrap().id;
    rig.tell(own(Own::Again(id)));
    assert!(rig.marked().is_empty());
    rig.answer(CUTS);
    assert_eq!(rig.marked(), [CUTS]);
}

#[test]
fn the_mark_moves_with_the_text_and_goes_with_it() {
    let mut rig = Rig::at_play();
    rig.answer(SWINGS);
    let start = rig.project().page.fresh[0].0;
    let body = rig.project().page.pages.sheets[start.sheet].body();
    rig.project()
        .page
        .go(quill_book::pages::Place { at: body, ..start });
    rig.act(Act::Put("Rain. ".into()));
    assert_eq!(rig.marked(), [SWINGS]);
    assert_eq!(rig.project().page.fresh[0].0.at, start.at + 6);
    let id = rig.book().pieces.last().unwrap().id;
    rig.tell(own(Own::TakeOut(id)));
    assert!(rig.marked().is_empty());
}

#[test]
fn a_long_answer_is_shown_whole_in_the_panel() {
    let mut rig = Rig::at_play();
    rig.answer(SWINGS);
    rig.tell(own(Own::Words(Degree::High, "1000".into())));
    rig.tell(own(Own::Turns(Degree::High)));
    rig.say("I sit down.");
    let who = [
        "Mara",
        "Tobin",
        "The ferryman",
        "The smith",
        "The old baker",
    ];
    let does = [
        "carries", "drops", "counts", "washes", "hides", "sells", "mends",
    ];
    let what = [
        "buckets", "candles", "letters", "boots", "spoons", "ropes", "nets", "coins",
    ];
    let place = ["the stairs", "the bridge", "the well", "the mill"];
    let sentence = |at: usize| {
        let of = |words: &[&str], step: usize| words[(at / step) % words.len()].to_owned();
        let (who, does) = (of(&who, 1), of(&does, 1));
        format!(
            "{who} {does} {at} {} behind {}.",
            of(&what, 1),
            of(&place, 5)
        )
    };
    let parts: Vec<String> = (0..160).map(sentence).collect();
    let parts: Vec<String> = parts.chunks(16).map(|own| own.join(" ")).collect();
    let text = parts.join("\n\n");
    rig.answer(text.trim());
    let long = rig.book().pieces.last().unwrap().text.len();
    assert!(long > 6000, "{long}");
    let shown = rig.texts();
    assert!(
        !shown
            .iter()
            .any(|own| own.0.starts_with("The whole text is on"))
    );
    rig.show("news-long");
}

#[test]
fn whether_the_ai_stays_in_a_close_scene_is_a_setting() {
    let mut rig = Rig::at_play();
    rig.answer(SWINGS);
    rig.app.size.height = 1300.0;
    rig.tell(own(Own::Way));
    rig.show("play-stay-off");
    let places = rig.place_of("Who writes");
    assert!(rig.app.settings.is_scene_kept);
    rig.tell(own(Own::Adult(true)));
    rig.click("Follow the story");
    assert!(!rig.app.settings.is_scene_kept);
    rig.click("Stay in the scene");
    rig.click("Like the text");
    assert_eq!(rig.app.settings.openness, Degree::Middle);
    rig.click("Every detail");
    assert_eq!(rig.app.settings.openness, Degree::High);
    assert!(rig.app.settings.is_scene_kept);
    assert_eq!(rig.place_of("Who writes"), places);
    rig.show("play-stay");
    rig.tell(Message::Escape);
    rig.tell(own(Own::Mode(Mode::Help)));
    rig.write(CLOSE);
    rig.tell(own(Own::Press));
    let question = rig.until(Job::Tell);
    assert!(
        question.system.contains("it is not over"),
        "{}",
        question.system
    );
    rig.settle();
    assert!(rig.again().app.settings.is_scene_kept);
}

#[test]
fn in_a_low_window_the_sheet_of_the_way_can_be_scrolled() {
    let mut rig = Rig::at_play();
    rig.tell(own(Own::Way));
    rig.app.size.height = 480.0;
    rig.show("play-way-low");
    let name = rig.place_of("How this book is written");
    assert!(name.y > 0.0 && name.y < 100.0, "{name:?}");
}
