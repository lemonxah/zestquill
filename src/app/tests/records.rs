use super::play::own;
use super::*;
use crate::play::Message as Own;
use crate::play::plan::Part;
use quill_book::notes::INSIDE;
use quill_book::{Note, Pace, Plan};
use quill_mate::Job;

fn plan(rig: &Rig) -> Plan {
    rig.book().way.plan
}

#[test]
fn the_pace_and_the_planned_length_are_chosen_and_kept() {
    let mut rig = Rig::at_play();
    rig.tell(own(Own::Way));
    rig.show("pace-first");
    let places = ["Pace", "Planned length", "Adult stories"].map(|name| rig.place_of(name));
    for (part, text) in [
        (Part::Pages, "800x"),
        (Part::Volume, "2"),
        (Part::Volumes, "10"),
    ] {
        rig.tell(own(Own::Plan(part, text.into())));
    }
    let own_plan = Plan {
        pages: 800,
        volume: 2,
        volumes: 10,
    };
    assert_eq!(plan(&rig), own_plan);
    assert_eq!(rig.book().pace(), Pace::Slowest);
    let now = ["Pace", "Planned length", "Adult stories"].map(|name| rig.place_of(name));
    assert_eq!(now, places);
    rig.show("pace-series");
    rig.tell(own(Own::Pace(Some(Pace::Slow))));
    assert_eq!(rig.book().pace(), Pace::Slow);
    rig.tell(Message::Escape);
    rig.settle();
    let folder = rig.project().folder.clone();
    let mut rig = rig.again();
    rig.follow(Command::Open(folder));
    assert_eq!(plan(&rig), own_plan);
    assert_eq!(rig.book().way.pace, Some(Pace::Slow));
}

#[test]
fn what_the_story_did_is_shown_and_can_be_taken_away() {
    let mut rig = Rig::sample();
    rig.with_people();
    let from = rig.book().pieces[0].id;
    rig.project().change(|book| {
        book.grow(from, "Jem", "Jem decides to stay for the winter.");
        book.relate(from, "Jem", "Mara", "They trust each other.");
        let mut note = Note::new(Kind::Place, "The ford", "A crossing below the inn.");
        note.tell_inside("The valley");
        book.note_fact(from, note);
        let last = book.pieces.last().unwrap().id;
        book.note_fact(
            last,
            Note::new(Kind::Place, "The ford", "The water is high."),
        );
    });
    rig.tell(Message::Choose(Chosen::Card("Jem".into())));
    rig.show("records-card");
    rig.follow(Command::RemoveStep(0));
    assert!(fields::card(rig.book(), "Jem").unwrap().steps.is_empty());
    rig.follow(Command::Undo);
    assert_eq!(fields::card(rig.book(), "Jem").unwrap().steps.len(), 1);
    let own = |note: &&Note| note.name == "The ford";
    let id = rig.book().notes.iter().find(own).unwrap().id;
    rig.tell(Message::Section(Section::World));
    rig.tell(Message::Choose(Chosen::Note(id)));
    rig.show("records-place");
    let ford = fields::note(rig.book(), id).unwrap();
    assert_eq!(ford.extra[0], (INSIDE.into(), "The valley".into()));
    let many = ford.steps.len();
    rig.follow(Command::RemoveNote(id));
    assert!(fields::note(rig.book(), id).is_some());
    if many > 0 {
        rig.follow(Command::RemoveStep(0));
        let ford = fields::note(rig.book(), id).unwrap();
        assert_eq!(ford.steps.len(), many - 1);
    }
}

#[test]
fn a_card_beside_a_pad_tells_what_is_known_at_its_place() {
    let mut rig = Rig::sample();
    rig.with_people();
    let (first, last) = {
        let pieces = &rig.book().pieces;
        (pieces[0].id, pieces.last().unwrap().id)
    };
    rig.project().change(|book| {
        book.grow(first, "Jem", "Jem decides to stay for the winter.");
        book.grow(last, "Jem", "Jem finds the note beside the bowl.");
        book.relate(first, "Jem", "Mara", "They do not trust each other.");
        book.relate(last, "Jem", "Mara", "They keep a secret together.");
    });
    rig.tell(Message::Choose(Chosen::Card("Jem".into())));
    let later = "Later than the place of Pad 1";
    let relation = "At the place of Pad 1: They do not trust each other.";
    let has = |rig: &Rig, text: &str| rig.texts().iter().any(|own| own.0 == text);
    assert!(!has(&rig, later) && !has(&rig, relation));
    rig.go_to("She looked up");
    rig.follow(Command::PadHere(false));
    rig.tell(Message::Choose(Chosen::Card("Jem".into())));
    let size = rig.app.size;
    rig.app.size.height = 1240.0;
    rig.show("records-then");
    assert!(has(&rig, later) && has(&rig, relation));
    let top = |rig: &Rig, text: &str| rig.place_of(text).y;
    let line = top(&rig, later);
    assert!(top(&rig, "Jem decides to stay for the winter.") < line);
    assert!(top(&rig, "Jem finds the note beside the bowl.") > line);
    rig.tell(Message::Shade(Shade::Light));
    rig.show("records-then-light");
    rig.app.size = size;
    let id = rig.pad_shown().unwrap();
    rig.tell(Message::Beside(super::super::windows::What::Pad(id), true));
    assert!(rig.pad_shown().is_none() && has(&rig, later));
    rig.follow(Command::RemoveStep(1));
    assert!(!has(&rig, later) && has(&rig, relation));
}

#[test]
fn notes_are_taken_by_themselves_when_nobody_types() {
    let mut rig = Rig::at_play();
    rig.tell(own(Own::Noting(false)));
    rig.answer(super::play::GOOSE);
    let start = Instant::now();
    let tick = |rig: &mut Rig, seconds: u64| {
        rig.tell(Message::Tick(start + Duration::from_secs(seconds)));
        rig.app.play_asked().map(|question| question.job)
    };
    assert_eq!(tick(&mut rig, 1), None);
    assert_eq!(tick(&mut rig, 40), None);
    rig.tell(own(Own::Noting(true)));
    rig.draft("I wait.");
    assert_eq!(tick(&mut rig, 80), None);
    assert_eq!(tick(&mut rig, 90), None);
    assert_eq!(tick(&mut rig, 120), Some(Job::Gather));
}

#[test]
fn a_missing_age_is_asked_for_in_a_small_sheet() {
    let mut rig = Rig::at_play();
    rig.answer(super::play::GOOSE);
    rig.tell(own(Own::Adult(true)));
    rig.project().change(|book| {
        for card in &mut book.stage.cast {
            card.age = card.age.filter(|_| card.name != "Jem");
        }
    });
    rig.say("They undress and get into the warm bed.");
    let draft = rig.bounds(crate::play::DRAFT);
    rig.show("ages-asked");
    rig.click("Set the age");
    rig.show("ages-sheet");
    assert!(rig.place_of("How old are they?").width > 0.0);
    rig.tell(own(Own::Age("Jem".into(), "26 years".into())));
    assert_eq!(rig.book().stage.card("Jem").unwrap().age, Some(26));
    rig.click("Done");
    assert_eq!(rig.bounds(crate::play::DRAFT), draft);
    assert!(rig.app.seat().story.trouble.is_none());
    rig.tell(own(Own::Enter));
    assert!(matches!(
        rig.app.play_asked().map(|own| own.job),
        Some(Job::Judge | Job::Tell)
    ));
}
