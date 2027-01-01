use super::play::{GOOSE, HERS, RAIN, own};
use super::*;
use crate::kit::ROW;
use crate::play::{DRAFT, FOOT, HEAD, Message as Own};
use iced::widget::text_editor::{Action, Edit};
use quill_book::Mode;
use quill_book::pages::Place;
use quill_book::quotes::curled;
use quill_book::samples::long;
use quill_local::{Mind, News as Heard, State};
use quill_mate::Job;
use std::sync::Arc;

const NEXT: &str = "One of them has no name on it.";
const LAST: &str = "\"No,\" says Mara and closes the drawer.";
const TURNS: [(&str, &str); 3] = [
    ("Jem holds the lamp higher.", GOOSE),
    (HERS, RAIN),
    ("\"Did you know him?\"", LAST),
];

impl Rig {
    fn at_five() -> Self {
        let mut rig = Self::at_play();
        rig.answer(GOOSE);
        let mut book = long();
        let later: Vec<u32> = book.chapters[5..].iter().map(|own| own.id).collect();
        for id in later {
            book.remove_chapter(id);
        }
        book.key = rig.book().key.clone();
        rig.project().replace_book(book);
        rig
    }

    fn cursor(&mut self, sheet: usize, words: &str) {
        let project = self.project();
        let body = project.page.pages.sheets[sheet].body();
        let id = project.book.chapters[sheet].id;
        let own = project.book.text(id).find(words).unwrap();
        project.page.go(Place {
            sheet,
            at: body + own,
        });
    }

    fn played_at(&self) -> String {
        let own = self.book().play.as_ref();
        own.map_or(String::new(), |own| own.pin.words.clone())
    }

    fn turn(&mut self, hers: &str, answer: &str) -> String {
        self.say(hers);
        self.answer_as(answer, "{}")
    }

    fn answer_as(&mut self, answer: &str, read: &str) -> String {
        let question = self.until(Job::Tell);
        let told = format!("{question:?}");
        self.app
            .play_heard(question.number, Heard::End(answer.into()));
        while let Some(question) = self.app.play_asked() {
            let is_read = question.job == Job::Read;
            let answer = if is_read { read } else { "{}" };
            self.app
                .play_heard(question.number, Heard::End(answer.into()));
        }
        told
    }

    fn places(&self) -> [Rectangle; 3] {
        [HEAD, DRAFT, FOOT].map(|id| self.bounds(id))
    }

    fn press_to_end(&self) -> usize {
        let head = self.bounds(HEAD);
        let mut shown = self.simulator();
        let at = head.position() + iced::Vector::new(head.width - ROW / 2.0, head.height / 2.0);
        shown.point_at(at);
        let left = iced::mouse::Button::Left;
        shown.simulate([
            iced::Event::Mouse(iced::mouse::Event::ButtonPressed(left)),
            iced::Event::Mouse(iced::mouse::Event::ButtonReleased(left)),
        ]);
        let ends = shown.into_messages();
        ends.filter(|own| matches!(own, Message::Play(Own::End)))
            .count()
    }
}

#[test]
fn three_turns_go_in_before_a_paragraph_and_every_other_byte_stays() {
    let mut rig = Rig::at_five();
    let old = rig.text(1);
    let files = rig.chapter_files();
    rig.cursor(1, NEXT);
    rig.tell(own(Own::Here));
    assert!(rig.book().is_inside());
    assert_eq!(rig.chapter_files(), files);
    rig.show("place-inside");
    for (hers, answer) in TURNS {
        let told = rig.turn(hers, answer);
        assert!(told.contains(NEXT) && !told.contains("The miller pays"));
    }
    rig.show("place-turns");
    let new = TURNS.map(|(hers, answer)| curled("", &format!("{hers}\n\n{answer}")));
    let new = old.replace(NEXT, &format!("{}\n\n{NEXT}", new.join("\n\n")));
    assert_eq!(rig.text(1), new);
    assert_eq!(rig.played_at(), curled("", LAST));
    let changed = rig.chapter_files();
    let is_other = |name: &&String| files[*name] != changed[*name];
    assert_eq!(files.keys().filter(is_other).count(), 1);
    for _ in 0..6 {
        rig.follow(Command::Undo);
    }
    assert_eq!((rig.text(1), rig.played_at()), (old, NEXT.to_owned()));
    assert_eq!(rig.chapter_files(), files);
    for _ in 0..6 {
        rig.follow(Command::Redo);
    }
    assert_eq!(
        (rig.text(1), rig.played_at()),
        (new.clone(), curled("", LAST))
    );
    assert_eq!(rig.chapter_files(), changed);
    let folder = rig.project().folder.clone();
    let mut rig = rig.again();
    rig.follow(Command::Open(folder));
    rig.settle();
    assert_eq!(rig.text(1), new);
    assert_eq!(rig.chapter_files(), changed);
}

#[test]
fn nothing_moves_when_the_place_changes_and_the_end_is_one_press_away() {
    let mut rig = Rig::at_five();
    rig.tell(own(Own::End));
    let (frames, places) = (rig.frames(), rig.places());
    assert_eq!(rig.press_to_end(), 0);
    let last = rig.book().last_chapter().unwrap();
    for (sheet, words) in [(1, NEXT), (0, "Mara"), (2, "the")] {
        rig.cursor(sheet, words);
        rig.tell(own(Own::Here));
        assert_eq!((rig.frames(), rig.places()), (frames.clone(), places));
        assert_eq!(rig.press_to_end(), 1);
    }
    rig.tell(own(Own::End));
    assert_eq!((rig.frames(), rig.places()), (frames, places));
    assert_eq!((rig.book().now, rig.book().is_inside()), (last, false));
    assert_eq!(rig.press_to_end(), 0);
}

#[test]
fn a_scratch_pad_goes_into_the_role_play_and_its_pin_goes_along() {
    let mut rig = Rig::at_five();
    let old = rig.text(1);
    rig.cursor(1, NEXT);
    let pin = rig.project().play_here();
    let pad = rig.project().new_pad(pin.clone()).unwrap();
    let _ = rig.app.play_from(pin.as_ref(), Some(pad), HERS);
    rig.app.play_states([State::Here; Mind::ALL.len()], None);
    let told = rig.answer_as(RAIN, "{}");
    assert!(told.contains("This comes next") && told.contains(NEXT));
    let new = old.replace(NEXT, &format!("{HERS}\n\n{RAIN}\n\n{NEXT}"));
    assert_eq!(rig.text(1), new);
    let own = rig.book().pad(pad).unwrap().pin.clone().unwrap();
    assert!(own.is_after && RAIN.starts_with(own.words.as_str()));
    assert_eq!(own.chapter, rig.book().chapters[1].id);
    let _ = rig.app.play_from(None, Some(pad), TURNS[0].0);
    rig.app.play_states([State::Here; Mind::ALL.len()], None);
    let told = rig.answer_as(GOOSE, "{}");
    assert!(!told.contains("This comes next"));
    assert_eq!(rig.text(1), new);
    assert!(rig.text(4).ends_with(GOOSE));
    rig.project().set(|book| book.way.mode = Mode::Alone);
    let _ = rig.app.play_from(pin.as_ref(), Some(pad), HERS);
    assert_eq!(rig.text(1), new);
    assert!(rig.app.play_asked().is_none());
}

#[test]
fn a_turn_in_the_middle_is_written_again_corrected_and_taken_out() {
    let mut rig = Rig::at_five();
    let old = rig.text(1);
    let with = |parts: &[&str]| {
        let parts = parts.iter().map(|part| curled("", &format!("{part}\n\n")));
        old.replace(NEXT, &format!("{}{NEXT}", parts.collect::<String>()))
    };
    rig.cursor(1, NEXT);
    rig.tell(own(Own::Here));
    rig.turn(HERS, RAIN);
    let (id, _) = rig.book().last_here().unwrap();
    rig.tell(own(Own::Again(id)));
    let told = rig.answer_as(GOOSE, "{}");
    assert!(told.contains("This comes next"));
    assert_eq!(rig.text(1), with(&[HERS, GOOSE]));
    rig.tell(own(Own::Choose(id, 0)));
    assert_eq!(rig.text(1), with(&[HERS, RAIN]));
    rig.tell(own(Own::Edit(id)));
    rig.tell(own(Own::Edited(Action::SelectAll)));
    let paste = Edit::Paste(Arc::new(LAST.into()));
    rig.tell(own(Own::Edited(Action::Edit(paste))));
    rig.tell(own(Own::Keep));
    assert_eq!(rig.text(1), with(&[HERS, LAST]));
    rig.tell(own(Own::TakeOut(id)));
    assert_eq!(rig.text(1), with(&[HERS]));
    assert_eq!(rig.played_at(), HERS);
    rig.follow(Command::Undo);
    assert_eq!(rig.text(1), with(&[HERS, LAST]));
    rig.turn(TURNS[2].0, GOOSE);
    assert_eq!(rig.text(1), with(&[HERS, LAST, TURNS[2].0, GOOSE]));
}

#[test]
fn what_happens_in_the_middle_is_known_in_the_last_chapter_and_not_before() {
    let mut rig = Rig::at_five();
    let read = r#"{"happened": "Jem lost the key of the ferry.", "here": ["Jem", "Mara"]}"#;
    rig.cursor(1, NEXT);
    rig.tell(own(Own::Here));
    rig.say(HERS);
    rig.answer_as(RAIN, read);
    rig.tell(own(Own::End));
    let told = rig.turn(TURNS[0].0, GOOSE);
    assert!(told.contains("Jem lost the key of the ferry."));
    let first = rig.book().chapters[0].id;
    rig.tell(own(Own::Chapter(first)));
    let told = rig.turn(TURNS[2].0, LAST);
    assert!(!told.contains("key of the ferry"));
}

#[test]
fn the_place_is_one_line_from_the_least_width_to_a_whole_screen() {
    for (name, size, text) in [
        ("least", Size::new(300.0, 700.0), 14.0),
        ("large-text", Size::new(515.0, 800.0), 24.0),
        ("wide", Size::new(1600.0, 900.0), 14.0),
    ] {
        let mut rig = Rig::at_five();
        rig.tell(Message::TextSize(text));
        let mut heights = Vec::new();
        for is_inside in [false, true] {
            rig.tell(own(Own::End));
            if is_inside {
                rig.cursor(1, NEXT);
                rig.tell(own(Own::Here));
            }
            let project = rig.app.project.as_ref().unwrap();
            let view = rig.app.play_panel(project, rig.app.home, size);
            let view = iced::widget::container(view).width(size.width);
            let mut shown = rig.simulated(size, view.into());
            let head = shown.find(selector::id(HEAD)).unwrap().bounds();
            heights.push((head.width, head.height));
            if is_inside {
                rig.pictured(&format!("place-{name}"), shown);
            }
        }
        assert_eq!(heights[0], heights[1]);
    }
}

#[test]
fn the_button_of_a_pad_sends_its_text_into_the_role_play() {
    let mut rig = Rig::at_five();
    let old = rig.text(1);
    rig.cursor(1, NEXT);
    let pin = rig.project().play_here();
    let pad = rig.project().new_pad(pin).unwrap();
    let _ = rig.app.update(Message::Do(Command::OpenPad(pad)));
    assert!(!rig.app.can_send(pad));
    rig.tell(Message::Do(Command::SendPad(pad)));
    assert_eq!(rig.text(1), old);
    rig.act(Act::Paste(HERS.into()));
    assert!(rig.app.can_send(pad));
    rig.show("place-pad");
    let frames = rig.frames();
    rig.click("Send to the role play");
    assert!(!rig.app.can_send(pad));
    assert_eq!(rig.frames(), frames);
    rig.app.play_states([State::Here; Mind::ALL.len()], None);
    let told = rig.answer_as(RAIN, "{}");
    assert!(told.contains("This comes next") && told.contains(NEXT));
    let new = old.replace(NEXT, &format!("{HERS}\n\n{RAIN}\n\n{NEXT}"));
    assert_eq!(rig.text(1), new);
    let own = rig.book().pad(pad).unwrap();
    assert!(own.is_used && !own.is_empty());
    rig.show("place-pad-sent");
    rig.project().set(|book| book.way.mode = Mode::Alone);
    assert!(!rig.app.can_send(pad));
}
