use super::play::{HERS, own};
use super::*;
use crate::app::popup::Target;
use crate::pads::Take;
use crate::play::{DRAFT, Message as Own, Tab};
use iced::Point;
use quill_book::By;

const NEW: &str = "Nobody looked up.\n\nThe door was open a hand\u{2019}s width.";

impl Rig {
    fn taken(&mut self, words: &str) -> u32 {
        self.go_to(words);
        self.follow(Command::Take(Take::Text));
        self.pad_shown().unwrap()
    }

    fn text_of_pad(&self, id: u32) -> &str {
        &self.book().pad(id).unwrap().text
    }

    fn rewrite_pad(&mut self, text: &str) {
        self.act(Act::All);
        self.act(Act::Paste(text.into()));
    }

    fn change_chapter(&mut self, old: &str, new: &str) {
        let project = self.project();
        let first = project.book.chapters[0].id;
        let text = project.book.text(first);
        assert!(text.contains(old), "{text}");
        project.change(|book| {
            book.rewrite(first, &text.replacen(old, new, 1));
        });
    }

    fn has_both(&self) -> bool {
        matches!(self.app.popup, Some(Popup::Both(_)))
    }

    fn told_text(&self) -> &str {
        self.app.told.as_ref().map_or("", |own| own.text.as_str())
    }
}

fn paragraph(text: &str, words: &str) -> String {
    let own = text.split("\n\n").find(|own| own.contains(words));
    own.unwrap().to_owned()
}

#[test]
fn a_passage_goes_to_a_pad_and_back_into_the_chapter() {
    let mut rig = Rig::sample();
    let text = rig.text(0);
    let old = paragraph(&text, "She looked up");
    rig.go_to("She looked up");
    rig.tell(Message::Menu(Target::Text, Point::new(500.0, 300.0)));
    rig.show("take-menu");
    rig.click("Take to a pad");
    let id = rig.pad_shown().unwrap();
    assert_eq!(
        (rig.text_of_pad(id), rig.text(0)),
        (old.as_str(), text.clone())
    );
    assert!(rig.tells("Taken from \u{201c}She looked up."));
    rig.show("take-pad");
    rig.click("Back into the chapter");
    assert!(rig.told_text().contains("has the text of the pad already"));
    rig.rewrite_pad(NEW);
    rig.click("Back into the chapter");
    let new = text.replace(&old, NEW);
    assert_eq!(rig.text(0), new);
    assert!(rig.book().pad(id).unwrap().is_used && !rig.has_both());
    rig.show("take-back");
    rig.tell(Message::Nothing);
    assert!(rig.tells("The text of the pad is in the chapter."));
    rig.act(Act::Undo);
    assert!(!rig.tells("The text of the pad is in the chapter."));
    assert_eq!((rig.text(0), rig.text_of_pad(id)), (text.clone(), NEW));
    rig.act(Act::Redo);
    assert_eq!(rig.text(0), new);
    rig.rewrite_pad("She waited.");
    rig.click("Back into the chapter");
    assert_eq!(rig.text(0), text.replace(&old, "She waited."));
    rig.follow(Command::Pads);
    let again = rig.taken("She waited");
    assert_eq!((again, rig.book().pads.len()), (id, 1));
    rig.settle();
    let folder = rig.project().folder.clone();
    let mut rig = rig.again();
    rig.follow(Command::Open(folder));
    assert_eq!(rig.book().passage_now(id).as_deref(), Some("She waited."));
    assert!(!rig.book().is_passage_changed(id));
}

#[test]
fn both_versions_are_shown_when_the_chapter_was_changed_meanwhile() {
    let mut rig = Rig::sample();
    let old = paragraph(&rig.text(0), "She looked up");
    let id = rig.taken("She looked up");
    rig.rewrite_pad(NEW);
    rig.change_chapter("She looked up", "Mara looked up");
    let changed = old.replace("She looked up", "Mara looked up");
    let text = rig.text(0);
    rig.click("Back into the chapter");
    assert!(rig.has_both());
    assert_eq!((rig.text(0), rig.text_of_pad(id)), (text.clone(), NEW));
    assert!(rig.tells("In the chapter now") && rig.tells("On the pad"));
    rig.show("take-both");
    rig.tell(Message::Shade(Shade::Light));
    rig.show("take-both-light");
    rig.tell(Message::Shade(Shade::Dark));
    rig.tell(Message::Close);
    assert!(!rig.has_both() && rig.text(0) == text);
    rig.click("Back into the chapter");
    rig.click("Take this onto the pad");
    assert!(!rig.has_both());
    assert_eq!(
        (rig.text(0), rig.text_of_pad(id)),
        (text.clone(), changed.as_str())
    );
    rig.act(Act::Undo);
    assert_eq!(rig.text_of_pad(id), NEW);
    rig.click("Back into the chapter");
    assert_eq!(rig.text(0), text.replace(&changed, NEW));
    rig.change_chapter("Nobody looked up.", "Nobody moved.");
    let text = rig.text(0);
    rig.click("Back into the chapter");
    rig.click("Put this into the chapter");
    assert!(!rig.has_both());
    assert_eq!(
        rig.text(0),
        text.replace("Nobody moved.", "Nobody looked up.")
    );
}

#[test]
fn a_passage_that_is_gone_from_the_chapter_can_be_put_in_again() {
    let mut rig = Rig::sample();
    let text = rig.text(0);
    let old = paragraph(&text, "She looked up");
    let id = rig.taken("She looked up");
    rig.change_chapter(&format!("{old}\n\n"), "");
    assert!(rig.tells("Its paragraph was removed. Taken from"));
    rig.click("Back into the chapter");
    rig.show("take-gone");
    assert!(rig.tells("no longer in the chapter"));
    rig.click("Put this into the chapter");
    assert_eq!((rig.text(0), rig.text_of_pad(id)), (text, old.as_str()));
    assert!(!rig.tells("Its paragraph was removed"));
}

#[test]
fn a_pad_that_gets_another_place_is_no_longer_tied_to_its_passage() {
    let mut rig = Rig::sample();
    let text = rig.text(1);
    let id = rig.taken("She looked up");
    rig.click("To the end of the book");
    assert!(rig.tells("At the end of the book"));
    let own = rig.text_of_pad(id).to_owned();
    rig.click("Put into the book");
    assert_eq!(rig.text(1), format!("{text}\n\n{own}"));
    rig.follow(Command::Undo);
    rig.follow(Command::Undo);
    assert!(rig.tells("Taken from \u{201c}She looked up."));
}

#[test]
fn a_turn_goes_to_a_pad_and_stays_the_turn_it_was() {
    let mut rig = Rig::at_play();
    rig.answer("Mara looks up.\n\nShe says nothing.");
    let id = rig.book().pieces[0].id;
    let turns = rig.turns();
    rig.follow(Command::Take(Take::Turn(id)));
    let pad = rig.pad_shown().unwrap();
    assert_eq!(rig.text_of_pad(pad), turns[0].1);
    rig.show("take-turn");
    rig.rewrite_pad("The door is heavy.\n\nI wait.");
    rig.click("Back into the chapter");
    assert_eq!(
        rig.turns(),
        [
            (By::Writer, "The door is heavy.\n\nI wait.".to_owned()),
            turns[1].clone()
        ]
    );
    assert_eq!(rig.book().pieces[0].id, id);
    rig.follow(Command::Undo);
    assert_eq!(rig.turns(), turns);
}

#[test]
fn what_stands_in_the_field_goes_to_a_pad_and_is_sent_from_there() {
    let mut rig = Rig::at_play();
    rig.answer("Mara looks up.");
    let place = rig.bounds(Tab::Story.id(DRAFT));
    rig.draft(HERS);
    rig.show("take-field");
    rig.follow(Command::Take(Take::Draft));
    let pad = rig.pad_shown().unwrap();
    assert_eq!(rig.text_of_pad(pad), HERS);
    assert!(rig.app.seat().story.draft.is_empty() && rig.book().draft.is_empty());
    assert_eq!(rig.bounds(Tab::Story.id(DRAFT)), place);
    rig.show("take-draft");
    rig.click("Send to the role play");
    rig.answer("\u{201c}Soup it is.\u{201d}");
    let turns = rig.turns();
    assert_eq!(turns[2], (By::Writer, HERS.to_owned()));
    assert_eq!(turns.len(), 4);
    rig.follow(Command::Take(Take::Draft));
    let second = rig.pad_shown().unwrap();
    rig.follow(Command::Take(Take::Draft));
    assert_eq!((rig.pad_shown(), rig.book().pads.len()), (Some(second), 2));
    assert_ne!(second, pad);
    rig.draft(HERS);
    rig.follow(Command::Take(Take::Draft));
    assert_eq!((rig.text_of_pad(second), rig.book().pads.len()), (HERS, 2));
    rig.tell(own(Own::Back));
    assert_eq!(rig.app.seat().story.draft.text(), HERS);
}

#[test]
fn nothing_moves_on_a_pad_with_a_passage() {
    let mut rig = Rig::sample();
    rig.taken("She looked up");
    rig.settle();
    let names = [
        "Send to the role play",
        "Ask",
        "Check",
        "Show",
        "Move",
        "Back into the chapter",
    ];
    let places = |rig: &Rig| names.map(|name| rig.place_of(name));
    let first = places(&rig);
    rig.act(Act::All);
    rig.act(Act::Erase(Step::Left));
    assert!(rig.book().pads[0].is_empty());
    assert_eq!(places(&rig), first);
    rig.write(&NEW.repeat(40));
    assert_eq!(places(&rig), first);
    rig.click("Back into the chapter");
    assert_eq!(places(&rig), first);
}

#[test]
fn both_versions_have_room_in_the_window_of_a_pad() {
    let mut rig = Rig::sample();
    let id = rig.taken("She looked up");
    rig.rewrite_pad(NEW);
    rig.change_chapter("She looked up", "Mara looked up");
    rig.tell(Message::Beside(What::Pad(id), true));
    let window = rig.app.window_of(What::Pad(id)).unwrap();
    for (wide, high) in [(560.0, 420.0), (900.0, 700.0)] {
        rig.in_window(window, Message::Sized(window, Size::new(wide, high)));
        rig.picture_in(window, &format!("take-own-{wide}"));
        rig.press_in(window, "Back into the chapter");
        assert!(rig.says_in(window, "Two versions of this passage"));
        rig.picture_in(window, &format!("take-own-both-{wide}"));
        rig.in_window(window, Message::Close);
    }
}
