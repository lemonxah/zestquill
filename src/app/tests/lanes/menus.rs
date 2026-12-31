use super::*;
use crate::app::popup::Target;
use crate::lanes::menu::{Aim, Deed};
use quill_book::Note;

#[test]
fn a_storyline_branches_off_and_joins_from_the_menu() {
    let mut rig = Rig::with_tale(small);
    rig.tell(Message::AsTold(true));
    let at = rig.at_mark("The note beside the bowl");
    rig.tap(at, mouse::Button::Right);
    assert_eq!(rig.project().chosen, Chosen::Nothing);
    rig.show_both("lanes-menu");
    rig.menu_item("Branch off here");
    let new = rig.note_named("New storyline");
    assert!(rig.app.popup.is_none());
    assert_eq!(rig.project().chosen, Chosen::Note(new));
    let event = rig.note_named("The note beside the bowl");
    let letter = rig.note_named("Who wrote the letter?");
    let leaves = |rig: &Rig, line: u32| {
        let own = rig.book().branches.of(line).cloned();
        own.and_then(|own| own.leaves)
            .map(|own| (own.event, own.line))
    };
    assert_eq!(leaves(&rig, new), Some((event, Some(letter))));
    rig.tell(Message::Choose(Chosen::Nothing));
    rig.look();
    rig.tell(Message::Lanes(Act::Fit));
    let last = rig.at_mark("Two riders come from the north and ask for the letter");
    rig.tap(last, mouse::Button::Right);
    rig.menu_item("Join another storyline here \u{2026}");
    assert!(!rig.is_possible("Who wrote the letter?"));
    rig.show_both("lanes-menu-joins");
    rig.menu_item("New storyline");
    let joins = rig.book().branches.of(new).unwrap().joins.clone().unwrap();
    assert_eq!(joins.line, Some(letter));
    rig.show_both("lanes-branched");
    rig.follow(Command::Undo);
    assert!(rig.book().branches.of(new).unwrap().joins.is_none());
    rig.follow(Command::Undo);
    assert!(rig.book().branches.of(new).is_none());
    assert!(rig.book().notes.iter().all(|own| own.id != new));
    rig.follow(Command::Redo);
    assert_eq!(leaves(&rig, new), Some((event, Some(letter))));
    let line = rig.at_mark("New storyline");
    rig.tap(line - iced::Vector::new(40.0, 0.0), mouse::Button::Right);
    rig.menu_item("Only an idea");
    assert!(rig.book().branches.is_idea(new));
    rig.tell(Message::Menu(Target::Lanes(Aim::Line(new)), line));
    rig.menu_item("Does not branch off");
    assert_eq!(leaves(&rig, new), None);
    assert!(rig.book().branches.is_idea(new));
}

#[test]
fn a_new_event_stands_where_the_menu_was_opened() {
    let mut rig = Rig::with_tale(small);
    rig.tell(Message::AsTold(true));
    let count = rig.book().notes.len();
    let at = rig.below("The note beside the bowl", "The dog under the floor");
    let at = at + iced::Vector::new(20.0, 12.0);
    rig.tap(at, mouse::Button::Right);
    rig.menu_item("New minor event here");
    let (chapter, dog) = (
        rig.book().chapters[1].id,
        rig.note_named("The dog under the floor"),
    );
    let Chosen::Note(new) = rig.project().chosen else {
        panic!("nothing chosen");
    };
    let own = fields::note(rig.book(), new).unwrap();
    assert_eq!((own.kind, own.chapter), (Kind::Minor, Some(chapter)));
    assert_eq!(rig.book().touched(new), [dog]);
    rig.follow(Command::Undo);
    assert_eq!(rig.book().notes.len(), count);
}

#[test]
fn the_kind_the_storylines_and_the_way_are_in_the_menu_of_a_mark() {
    let mut rig = Rig::with_tale(small);
    rig.tell(Message::AsTold(true));
    let name = "The note beside the bowl";
    let (own, dog) = (
        rig.note_named(name),
        rig.note_named("The dog under the floor"),
    );
    let letter = rig.note_named("Who wrote the letter?");
    rig.tap(rig.at_mark(name), mouse::Button::Right);
    rig.menu_item("Make it a main event");
    assert_eq!(rig.own(name).kind, Kind::Event);
    rig.tap(rig.at_mark(name), mouse::Button::Right);
    rig.menu_item("Storylines it touches \u{2026}");
    rig.menu_item("The dog under the floor");
    assert_eq!(rig.book().touched(own), [letter, dog]);
    rig.tell(Message::Lanes(Act::Do(Deed::Touch(own, letter, false))));
    assert_eq!(rig.book().touched(own), [dog]);
    rig.follow(Command::Undo);
    assert_eq!(rig.book().touched(own), [letter, dog]);
    rig.tell(Message::Choose(Chosen::Note(own)));
    rig.look();
    assert!(rig.texts().iter().any(|own| own.0 == "Storylines"));
    rig.show_both("lanes-details");
    rig.tap(rig.at_mark(name), mouse::Button::Right);
    rig.menu_item("Delete");
    assert!(rig.book().branches.events.is_empty() || rig.book().touched(own).is_empty());
    assert!(rig.book().notes.iter().all(|note| note.id != own));
    rig.follow(Command::Undo);
    assert_eq!(rig.book().touched(own), [letter, dog]);
    rig.tap(rig.at_mark(name), mouse::Button::Right);
    rig.menu_item("Open the chapter");
    let second = rig.book().chapters[1].id;
    assert_eq!(
        rig.app.project.as_ref().unwrap().chapter_here(),
        Some(second)
    );
}

#[test]
fn a_long_menu_of_storylines_stays_in_the_window() {
    let mut rig = Rig::with_tale(large);
    let events: Vec<u32> = rig.book().notes.iter().map(|own| own.id).collect();
    rig.project().change_things(|book| {
        for count in 0..40 {
            book.note(Note::new(Kind::Side, &format!("More {count}"), ""));
        }
    });
    let event = *events.last().unwrap();
    let at = Point::new(500.0, 600.0);
    rig.tell(Message::Menu(Target::Lanes(Aim::Joins(event)), at));
    rig.show_both("lanes-menu-long");
    rig.menu_item("More 39");
    let line = rig.note_named("More 39");
    assert!(rig.book().branches.of(line).unwrap().joins.is_some());
}
