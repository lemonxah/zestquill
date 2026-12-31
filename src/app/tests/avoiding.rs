use super::play::{GOOSE, own};
use super::*;
use crate::play::Message as Own;
use iced::widget::text_editor::{Action, Edit, Motion as Way};
use quill_local::News as Heard;
use quill_mate::Job;
use serde_json::json;

const WORN: &str = "Mara puts a bucket under the hole. A shiver runs down her spine.";
const FRESH: &str = "Mara puts a bucket under the hole. The drops hit her wrist, and she swears.";

fn put(text: &str) -> Message {
    let paste = Edit::Paste(std::sync::Arc::new(text.into()));
    own(Own::Avoided(Action::Edit(paste)))
}

#[test]
fn the_list_of_phrases_is_edited_kept_and_set_back() {
    let mut rig = Rig::at_play();
    rig.tell(own(Own::Way));
    assert!(rig.place_of("Edit the list").width > 0.0);
    rig.tell(own(Own::Avoid));
    rig.show("avoid-first");
    let names = ["Phrases to avoid", "Back to the first list", "Done"];
    let places = names.map(|name| rig.place_of(name));
    let field = rig.bounds(crate::play::AVOIDED);
    assert!(rig.app.settings.avoided.is_none());
    rig.tell(own(Own::Avoided(Action::Move(Way::DocumentStart))));
    rig.tell(put("XX whistles through YY's teeth\n"));
    let first = rig.app.settings.avoided();
    assert!(first.starts_with("XX whistles through YY's teeth\n"));
    assert_eq!(names.map(|name| rig.place_of(name)), places);
    assert_eq!(rig.bounds(crate::play::AVOIDED), field);
    let stale = rig.app.settings.stale();
    assert!(stale.words("He whistled through his teeth.").is_some());
    rig.show("avoid-edited");
    rig.click("Done");
    rig.settle();
    let mut rig = rig.again();
    assert_eq!(rig.app.settings.avoided(), first);
    rig.tell(own(Own::Avoid));
    rig.tell(own(Own::Avoided(Action::SelectAll)));
    rig.tell(own(Own::Avoided(Action::Edit(Edit::Delete))));
    assert_eq!(rig.app.settings.avoided.as_deref(), Some(""));
    assert!(rig.app.settings.stale().hits(WORN).is_empty());
    rig.tell(own(Own::FirstAvoided));
    assert!(!rig.app.settings.stale().hits(WORN).is_empty());
}

#[test]
fn a_selected_phrase_goes_to_the_top_of_the_list() {
    let mut rig = Rig::sample();
    rig.with_people();
    rig.act(Act::All);
    rig.act(Act::Paste("Mara's kettle sang its little song".into()));
    rig.act(Act::All);
    rig.tell(Message::Menu(popup::Target::Text, Point::new(500.0, 300.0)));
    rig.show("avoid-menu");
    rig.click("Avoid this phrase");
    assert!(matches!(rig.app.popup, Some(popup::Popup::Avoid)));
    let list = rig.app.settings.avoided();
    assert_eq!(
        list.lines().next(),
        Some("kettle sang \u{2026} little song")
    );
    let many = list.lines().count();
    rig.tell(Message::Escape);
    rig.follow(Command::Avoid);
    assert_eq!(rig.app.settings.avoided().lines().count(), many);
    rig.tell(Message::Escape);
    rig.act(Act::Paste("word ".repeat(40)));
    rig.act(Act::All);
    assert!(rig.app.phrase_here().is_none());
}

#[test]
fn a_worn_sentence_is_replaced_while_the_text_stays_in_sight() {
    let mut rig = Rig::at_play();
    rig.answer(GOOSE);
    rig.say("I wait.");
    let telling = rig.until(Job::Tell);
    let draft = rig.bounds(crate::play::DRAFT);
    rig.app
        .play_heard(telling.number, Heard::Piece(WORN.into()));
    rig.app.play_heard(telling.number, Heard::End(WORN.into()));
    let mending = rig.app.play_asked().unwrap();
    assert_eq!(mending.job, Job::Mend);
    assert_eq!(rig.app.seat().shown, WORN);
    assert!(rig.place_of("Replaces worn-out phrases").width > 0.0);
    rig.show("avoid-mending");
    let new = json!({"1": "The drops hit her wrist, and she swears."}).to_string();
    let (one, two) = new.split_at(9);
    for part in [one, two] {
        let part = Heard::Piece(part.into());
        rig.app.play_heard(mending.number, part);
        assert_eq!(rig.app.seat().shown, WORN);
    }
    rig.app.play_heard(mending.number, Heard::End(new));
    assert_eq!(rig.turns().last().unwrap().1, FRESH);
    assert_eq!(rig.bounds(crate::play::DRAFT), draft);
}
