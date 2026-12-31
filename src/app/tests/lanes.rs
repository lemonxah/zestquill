use super::*;
use crate::lanes::{Act, Hit};
use iced::Event;
use iced::mouse;
use iced::window::Event::RedrawRequested;
use quill_book::branches::is_event;
use quill_book::lanes::What;
use tales::{large, small};

mod changes;
mod hands;
mod menus;
mod tales;

const DRAWN: &str = "drawn timeline";

fn wheel(by: f32) -> Event {
    let delta = mouse::ScrollDelta::Lines { x: 0.0, y: by };
    Event::Mouse(mouse::Event::WheelScrolled { delta })
}

#[test]
fn storylines_are_drawn_with_their_branches() {
    let mut rig = Rig::with_tale(small);
    assert!(rig.app.project.as_ref().unwrap().is_drawn());
    rig.show_both("lanes-happened");
    rig.tell(Message::AsTold(true));
    rig.show_both("lanes-told");
    let at = rig.at_mark("Jem reaches the inn");
    rig.move_to(at);
    rig.show_both("lanes-hover");
    rig.tap(at, mouse::Button::Left);
    let first = rig.note_named("Jem reaches the inn");
    assert_eq!(rig.project().chosen, Chosen::Note(first));
    rig.look();
    rig.show_both("lanes-chosen");
}

#[test]
fn a_large_book_is_drawn_and_fits() {
    let mut rig = Rig::with_tale(large);
    rig.tell(Message::AsTold(true));
    rig.show_both("lanes-large");
    rig.tell(Message::Lanes(Act::Fit));
    rig.show_both("lanes-large-fit");
    rig.tell(Message::Lanes(Act::Zoom(6.0, None)));
    rig.show_both("lanes-large-half");
    rig.tell(Message::AsTold(false));
    rig.show_both("lanes-large-happened");
}

#[test]
fn nothing_moves_when_a_mark_is_pointed_at_chosen_or_the_view_is_changed() {
    let mut rig = Rig::with_tale(small);
    rig.tell(Message::AsTold(true));
    let kept = |rig: &Rig| {
        let texts = rig.texts().into_iter();
        let texts = texts.filter(|(text, _)| !text.starts_with("The events") && text != "100 %");
        let is_fixed = |(text, _): &(String, Rectangle)| !text.starts_with("Large marks");
        (rig.frames(), texts.filter(is_fixed).collect::<Vec<_>>())
    };
    let before = kept(&rig);
    let names = [
        "As it happened",
        "As it is told",
        "Drawn",
        "List",
        "New main event",
    ];
    let heads = |rig: &Rig| {
        let texts = rig.texts().into_iter();
        let mut texts: Vec<_> = texts
            .filter(|(text, _)| names.contains(&text.as_str()))
            .collect();
        texts.sort_by(|one, two| one.0.cmp(&two.0));
        texts
    };
    let head = heads(&rig);
    assert_eq!(head.len(), names.len());
    let drawn = rig.drawn();
    let first = rig.at_mark("Jem reaches the inn");
    rig.move_to(first);
    assert!(rig.texts().len() > before.1.len() + 5);
    assert_eq!(
        (rig.drawn(), rig.at_mark("Jem reaches the inn")),
        (drawn, first)
    );
    rig.move_to(Point::new(drawn.x + 400.0, drawn.y + drawn.height - 60.0));
    assert_eq!(kept(&rig), before);
    rig.tap(first, mouse::Button::Left);
    rig.look();
    assert_eq!(rig.at_mark("Jem reaches the inn"), first);
    assert_eq!(
        (rig.drawn().position(), heads(&rig)),
        (drawn.position(), head.clone())
    );
    rig.tell(Message::Choose(Chosen::Nothing));
    rig.look();
    rig.tell(Message::Lanes(Act::Zoom(1.25, None)));
    assert_eq!((rig.drawn(), heads(&rig)), (drawn, head.clone()));
    rig.tell(Message::AsTold(false));
    assert_eq!((rig.drawn(), heads(&rig)), (drawn, head.clone()));
    rig.tell(Message::Lanes(Act::Draw(false)));
    assert_eq!(heads(&rig), head);
}

#[test]
fn the_view_is_remembered_with_the_book_and_drawn_is_first_when_there_are_events() {
    let mut rig = Rig::sample();
    let view = |rig: &Rig| {
        let own = rig.app.project.as_ref().unwrap();
        (own.is_drawn(), own.is_as_told)
    };
    assert_eq!(view(&rig), (false, false));
    let book = small(rig.book());
    rig.project().replace_book(book);
    assert_eq!(view(&rig), (true, false));
    rig.tell(Message::Lanes(Act::Draw(false)));
    rig.tell(Message::AsTold(true));
    assert_eq!(view(&rig), (false, true));
    let mut rig = rig.reopened();
    assert_eq!(view(&rig), (false, true));
    rig.tell(Message::Lanes(Act::Draw(true)));
    let rig = rig.reopened();
    assert_eq!(view(&rig), (true, true));
}

#[test]
fn a_double_click_opens_the_passage_or_the_chapter() {
    let mut rig = Rig::with_tale(small);
    rig.tell(Message::AsTold(true));
    let piece = rig.book().pieces.last().unwrap();
    let (piece, chapter) = (piece.id, piece.chapter);
    let note = rig.note_named("Jem reaches the inn");
    rig.project().change_things(|book| {
        let mut notes = book.notes.iter_mut();
        notes.find(|own| own.id == note).unwrap().from = Some(piece);
    });
    let at = rig.at_mark("Jem reaches the inn");
    rig.tap_twice(at);
    assert_eq!(
        rig.app.project.as_ref().unwrap().chapter_here(),
        Some(chapter)
    );
    let mut rig = Rig::with_tale(small);
    rig.tell(Message::AsTold(true));
    let at = rig.at_mark("Jem finds the cellar");
    rig.tap_twice(at);
    let third = rig.book().chapters[2].id;
    assert_eq!(
        rig.app.project.as_ref().unwrap().chapter_here(),
        Some(third)
    );
}

#[test]
fn a_mark_below_the_details_is_chosen_after_a_pause_and_stays_in_view() {
    let mut rig = Rig::with_tale(small);
    rig.tell(Message::AsTold(true));
    let own = rig.note_named("Jem finds the cellar");
    let at = rig.at_mark("Jem finds the cellar");
    let first = rig.at_mark("Jem reaches the inn");
    rig.tap(at, mouse::Button::Left);
    assert_eq!(rig.project().chosen, Chosen::Nothing);
    rig.tap(first, mouse::Button::Left);
    let hit = Hit::Mark(What::Event(own));
    rig.tell(Message::Lanes(Act::Choose(hit)));
    assert_ne!(rig.project().chosen, Chosen::Note(own));
    rig.tell(Message::Choose(Chosen::Nothing));
    rig.look();
    rig.tap(at, mouse::Button::Left);
    rig.tell(Message::Lanes(Act::Choose(hit)));
    assert_eq!(rig.project().chosen, Chosen::Note(own));
    rig.look();
    let (now, drawn) = (rig.at_mark("Jem finds the cellar"), rig.drawn());
    assert!(now.x < drawn.x + drawn.width - 50.0 && now.y == at.y);
}

#[test]
fn the_wheel_scrolls_and_zooms_at_the_pointer() {
    let mut rig = Rig::with_tale(large);
    rig.tell(Message::AsTold(true));
    let first = rig.at_mark("The riders ask at the door 1");
    let middle = rig.drawn().center();
    rig.events_at(Some(middle), vec![wheel(-2.0)]);
    let now = rig.at_mark("The riders ask at the door 1");
    assert!(now.distance(Point::new(first.x, first.y - 120.0)) < 0.1);
    rig.events_at(Some(middle), vec![wheel(2.0)]);
    let near = rig.at_mark("The bell rings at night 15");
    let control = iced::keyboard::Modifiers::CTRL;
    let keys = Event::Keyboard(iced::keyboard::Event::ModifiersChanged(control));
    rig.events_at(Some(near), vec![keys, wheel(3.0)]);
    let zoomed = rig.at_mark("The bell rings at night 15");
    assert!((zoomed.x - near.x).abs() < 2.0, "{near:?} {zoomed:?}");
    let other = rig.at_mark("The riders ask at the door 1");
    assert!(other.x < first.x - 40.0);
    let button = mouse::Button::Middle;
    let press = Event::Mouse(mouse::Event::ButtonPressed(button));
    let mut shown = rig.simulator();
    shown.point_at(middle);
    shown.simulate([press]);
    let position = middle - iced::Vector::new(90.0, 40.0);
    shown.point_at(position);
    shown.simulate([Event::Mouse(mouse::Event::CursorMoved { position })]);
    let messages: Vec<Message> = shown.into_messages().collect();
    messages.into_iter().for_each(|message| rig.tell(message));
    let pulled = rig.at_mark("The bell rings at night 15");
    let end = Point::new(zoomed.x - 90.0, zoomed.y - 40.0);
    assert!(pulled.distance(end) < 0.1, "{pulled:?} {end:?}");
}
