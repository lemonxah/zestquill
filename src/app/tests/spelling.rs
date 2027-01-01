use super::*;
use crate::look::Shade;
use crate::pads::Paper;
use crate::proof::BOOK;
use crate::spelling::Act as Spell;
use iced::keyboard::key::Named;
use iced::mouse::{self, Button};
use iced::window::Event::RedrawRequested;
use quill_book::pages::Place;
use quill_spell::Kind as Side;

const DRAFT: &str = "The old wommen at the ford did not anser. Jem\u{2019}s coat was wet, and \
the cellar had teh smell of fish.\n\n\u{201c}You carry the Vael letter,\u{201d} she said.";

impl Rig {
    fn wrong(&mut self, paper: Paper) -> Vec<String> {
        let page = self.project().sought(paper).1;
        let old = (page.from, page.at);
        page.go(Place::default());
        let mut words = Vec::new();
        while let Some(found) = page.next_wrong(false) {
            if words.first().is_some_and(|(from, _)| *from == found.from) {
                break;
            }
            page.go(found.until);
            words.push((found.from, found.text));
        }
        page.select(old.0, old.1);
        words.into_iter().map(|own| own.1).collect()
    }

    fn heard(&mut self, window: window::Id, key: Named) {
        let key = iced::keyboard::Event::KeyPressed {
            key: iced::keyboard::Key::Named(key),
            modified_key: iced::keyboard::Key::Named(key),
            physical_key: iced::keyboard::key::Physical::Unidentified(
                iced::keyboard::key::NativeCode::Unidentified,
            ),
            location: iced::keyboard::Location::Standard,
            modifiers: iced::keyboard::Modifiers::NONE,
            text: None,
            repeat: false,
        };
        let message = super::super::keys::command(&key).unwrap();
        self.tell(Message::Heard(window, Box::new(message)));
        self.redrawn(window);
    }

    fn redrawn(&mut self, window: window::Id) {
        let size = self.app.size_of(window);
        let mut shown = self.simulated(size, self.app.view_in(window));
        shown.simulate([iced::Event::Window(RedrawRequested(Instant::now()))]);
        let messages: Vec<Message> = shown.into_messages().collect();
        messages.into_iter().for_each(|message| self.tell(message));
    }

    pub fn menu(&self) -> Vec<String> {
        match &self.app.popup {
            Some(Popup::Menu(target, _)) => {
                let items = self.app.items(target).into_iter();
                items.map(|item| item.name).collect()
            }
            _ => Vec::new(),
        }
    }

    fn right_click_on(&mut self, id: iced::widget::Id, words: &str, paper: Paper) {
        let bounds = self.simulator().find(selector::id(id)).unwrap().bounds();
        let project = self.app.project.as_ref().unwrap();
        let page = project.page_of(paper);
        let hits = page.pages.find(words, quill_book::find::How::default());
        let at = page.point_of(hits[0].0).unwrap();
        let mut shown = self.simulator();
        shown.point_at(bounds.position() + iced::Vector::new(at.x + 6.0, at.y + 8.0));
        let button = Button::Right;
        shown.simulate([
            iced::Event::Mouse(mouse::Event::ButtonPressed(button)),
            iced::Event::Mouse(mouse::Event::ButtonReleased(button)),
        ]);
        let messages: Vec<Message> = shown.into_messages().collect();
        messages.into_iter().for_each(|message| self.tell(message));
    }

    fn pad_text(&self) -> &str {
        &self.book().pads.last().unwrap().text
    }

    fn with_draft(&mut self) -> Paper {
        self.follow(Command::NewPad);
        self.write(DRAFT);
        Paper::Pad(self.book().pads.last().unwrap().id)
    }
}

#[test]
fn unknown_words_are_marked_and_the_names_of_the_book_are_known() {
    let mut rig = Rig::sample();
    assert_eq!(rig.wrong(Paper::Page), ["Jem", "Jem", "Jem", "Jem"]);
    let pad = rig.with_draft();
    let marked = ["wommen", "anser", "Jem\u{2019}s", "teh", "Vael"];
    assert_eq!(rig.wrong(pad), marked);
    rig.show("spelling-pad");
    rig.with_people();
    assert_eq!(rig.wrong(Paper::Page), Vec::<String>::new());
    assert_eq!(rig.wrong(pad), ["wommen", "anser", "teh", "Vael"]);
    rig.tell(Message::Section(Section::World));
    rig.follow(Command::NewNote(Kind::Place));
    rig.put(&Key::Name, "Vael");
    assert_eq!(rig.wrong(pad), ["wommen", "anser", "teh"]);
}

#[test]
fn nothing_moves_when_marks_appear() {
    let mut rig = Rig::sample();
    rig.follow(Command::SplitPads(crate::settings::Split::Beside));
    let pad = rig.with_draft();
    rig.follow(Command::Spell(Spell::Switch));
    let count = |rig: &Rig| {
        let project = rig.app.project.as_ref().unwrap();
        [Paper::Page, pad].map(|paper| project.page_of(paper).count_waves())
    };
    assert_eq!(count(&rig), [0, 0]);
    let places = |rig: &Rig| {
        let project = rig.app.project.as_ref().unwrap();
        let carets = [Paper::Page, pad].map(|paper| {
            let page = project.page_of(paper);
            page.point_of(page.at)
        });
        (rig.frames(), rig.texts(), carets)
    };
    rig.show("spelling-off");
    let before = places(&rig);
    rig.follow(Command::Spell(Spell::Switch));
    rig.show("spelling-on");
    assert_eq!(count(&rig)[1], 5);
    let after = places(&rig);
    assert_eq!(after.0, before.0);
    assert_eq!(after.2, before.2);
    for (now, first) in after.1.iter().zip(&before.1) {
        assert_eq!(now, first);
    }
    assert_eq!(after.1.len(), before.1.len());
    rig.app.settings.shade = Shade::Light;
    rig.app.dress();
    rig.show("spelling-light");
}

#[test]
fn a_word_is_replaced_from_its_menu_and_undo_brings_it_back() {
    let mut rig = Rig::sample();
    let pad = rig.with_draft();
    rig.right_click_on(pad.id(), "wommen", pad);
    let menu = rig.menu();
    assert_eq!(menu[0], "women", "{menu:?}");
    assert!(menu.contains(&"Add to the words of this book".into()));
    rig.show("spelling-menu");
    rig.click("women");
    let new = DRAFT.replace("wommen", "women");
    assert_eq!((rig.pad_text(), rig.menu().len()), (new.as_str(), 0));
    rig.act(Act::Put("!".into()));
    assert!(rig.pad_text().starts_with("The old women! at"));
    rig.act(Act::Undo);
    rig.act(Act::Undo);
    assert_eq!(rig.pad_text(), DRAFT);
    rig.right_click_on(pad.id(), "cellar", pad);
    assert_eq!(
        rig.menu(),
        [
            "Ask about this",
            "Copy",
            "Avoid this phrase",
            BOOK,
            "Check facts"
        ]
    );
}

#[test]
fn a_word_is_added_to_the_book_or_to_all_books_and_taken_out_again() {
    let mut rig = Rig::sample();
    let pad = rig.with_draft();
    rig.right_click_on(pad.id(), "Vael", pad);
    rig.click("Add to the words of this book");
    assert_eq!(rig.book().spelling.words, ["Vael"]);
    assert!(!rig.wrong(pad).contains(&"Vael".into()));
    rig.right_click_on(pad.id(), "Vael", pad);
    assert_eq!(
        rig.menu(),
        [
            "Take out of the words of this book",
            "Ask about this",
            "Copy",
            "Avoid this phrase",
            BOOK,
            "Check facts"
        ]
    );
    rig.show("spelling-known");
    rig.tell(Message::Escape);
    rig.follow(Command::Spell(Spell::Know("Vael".into(), false)));
    rig.click("Undo");
    assert!(rig.wrong(pad).contains(&"Vael".into()));
    rig.follow(Command::Spell(Spell::Know("Vael".into(), false)));
    rig.follow(Command::Spell(Spell::Know("Jem".into(), true)));
    assert_eq!(rig.wrong(pad), ["wommen", "anser", "teh"]);
    assert!(rig.wrong(Paper::Page).is_empty());
    rig.settle();
    let folder = rig.project().folder.clone();
    let kept = std::fs::read_to_string(folder.join("spelling.json")).unwrap();
    assert!(kept.contains("Vael") && !kept.contains("Jem"));
    let mut rig = rig.again();
    rig.app.open(&folder).unwrap();
    rig.tell(Message::Nothing);
    assert_eq!(rig.wrong(pad), ["wommen", "anser", "teh"]);
    rig.make("Another");
    rig.write("Jem and Vael.");
    assert_eq!(rig.wrong(Paper::Page), ["Vael"]);
    rig.follow(Command::Spell(Spell::Forget("Jem".into(), true)));
    assert_eq!(rig.wrong(Paper::Page), ["Jem", "Vael"]);
}

#[test]
fn a_word_is_ignored_at_one_place_only() {
    let mut rig = Rig::sample();
    rig.follow(Command::NewPad);
    rig.write("A wommen came. Two wommen went.");
    let pad = Paper::Pad(rig.book().pads[0].id);
    rig.right_click_on(pad.id(), "wommen", pad);
    rig.click("Ignore here");
    rig.right_click_on(pad.id(), "wommen", pad);
    assert_eq!(
        rig.menu(),
        [
            "Mark this word again",
            "Ask about this",
            "Copy",
            "Avoid this phrase",
            BOOK,
            "Check facts"
        ]
    );
    rig.tell(Message::Escape);
    let project = rig.project();
    let page = project.sought(pad).1;
    let hits = page.pages.find("wommen", quill_book::find::How::default());
    page.go(Place::default());
    assert_eq!(page.next_wrong(false).unwrap().from, hits[1].0);
    assert_eq!(rig.wrong(pad), ["wommen"]);
    let undo = rig.app.told.clone().unwrap().way.unwrap();
    rig.follow(undo);
    assert_eq!(rig.wrong(pad), ["wommen", "wommen"]);
}

#[test]
fn a_key_goes_from_word_to_word_and_the_arrows_choose() {
    let mut rig = Rig::sample();
    let pad = rig.with_draft();
    rig.project().sought(pad).1.go(Place::default());
    let home = rig.app.home;
    rig.heard(home, Named::F4);
    assert_eq!(
        (rig.menu()[0].as_str(), rig.app.menu_row),
        ("women", Some(0))
    );
    rig.show("spelling-key");
    rig.heard(home, Named::ArrowDown);
    assert_eq!(rig.app.menu_row, Some(1));
    rig.heard(home, Named::ArrowUp);
    rig.heard(home, Named::ArrowUp);
    assert_eq!(rig.app.menu_row, Some(0));
    rig.heard(home, Named::Enter);
    assert!(rig.pad_text().starts_with("The old women at") && rig.menu().is_empty());
    rig.heard(home, Named::F4);
    assert_eq!(rig.menu()[0], "answer");
    rig.heard(home, Named::Escape);
    assert!(rig.menu().is_empty());
    rig.heard(home, Named::Enter);
    assert!(rig.pad_text().contains("anser"));
    rig.follow(Command::EmptyPad(
        rig.app.project.as_ref().unwrap().pad_shown().unwrap(),
    ));
    rig.heard(home, Named::F4);
    assert!(rig.menu().is_empty());
    assert_eq!(rig.app.told.as_ref().unwrap().text, "Every word is known.");
}

#[test]
fn a_pad_in_its_own_window_has_its_own_menu_of_words() {
    let mut rig = Rig::sample();
    let Paper::Pad(id) = rig.with_draft() else {
        unreachable!()
    };
    rig.tell(Message::Beside(What::Pad(id), true));
    let window = rig.app.window_of(What::Pad(id)).unwrap();
    rig.tell(Message::In(
        window,
        Box::new(Message::Sized(window, Size::new(480.0, 420.0))),
    ));
    rig.project().sought(Paper::Pad(id)).1.go(Place::default());
    rig.heard(window, Named::F4);
    assert_eq!(
        (rig.menu()[0].as_str(), rig.app.popup_at),
        ("women", window)
    );
    let size = rig.app.size_of(window);
    rig.pictured("spelling-own", rig.simulated(size, rig.app.view_in(window)));
    rig.heard(rig.app.home, Named::ArrowDown);
    assert_eq!(rig.app.menu_row, Some(0));
    rig.heard(window, Named::Enter);
    assert!(rig.pad_text().starts_with("The old women at"));
    assert!(rig.text(0).starts_with("The rain"));
}

#[test]
fn the_book_has_its_own_side_of_english_and_other_languages_have_no_marks() {
    let mut rig = Rig::sample();
    rig.follow(Command::NewPad);
    rig.write("The colour of the harbor.");
    let pad = Paper::Pad(rig.book().pads[0].id);
    assert!(rig.wrong(pad).is_empty());
    rig.follow(Command::Settings);
    rig.show("spelling-settings");
    rig.click("British");
    assert_eq!(rig.wrong(pad), ["harbor"]);
    assert_eq!(rig.book().language, "en-GB");
    assert!(rig.app.popup.is_some());
    rig.follow(Command::Spell(Spell::Kind(Side::American)));
    assert_eq!(rig.wrong(pad), ["colour"]);
    rig.project()
        .change_things(|book| book.language = "de".into());
    rig.tell(Message::Nothing);
    assert!(rig.wrong(pad).is_empty() && !rig.app.has_spelling());
    rig.show("spelling-other");
}

#[test]
fn pads_and_words_stay_as_they_are_when_an_old_version_comes_back() {
    let mut rig = Rig::sample();
    rig.settle();
    rig.follow(Command::GoToChapter(rig.book().chapters[0].id));
    rig.act(Act::All);
    rig.act(Act::Erase(Step::Left));
    rig.with_draft();
    rig.follow(Command::Spell(Spell::Know("Vael".into(), false)));
    rig.settle();
    rig.follow(Command::Versions);
    rig.hear();
    let Some(Popup::Versions(Some(versions))) = &rig.app.popup else {
        panic!("no versions");
    };
    let mut versions = versions.iter();
    let place = versions.position(|own| own.name.contains("deletion"));
    rig.follow(Command::Restore(place.unwrap()));
    rig.settle();
    assert_eq!((rig.text(0).as_str(), rig.pad_text()), (TEXT, DRAFT));
    assert_eq!(rig.book().spelling.words, ["Vael"]);
}

#[test]
fn a_word_is_not_marked_while_it_is_typed() {
    let mut rig = Rig::sample();
    rig.follow(Command::NewPad);
    let pad = Paper::Pad(rig.book().pads[0].id);
    for letter in ["w", "o", "m", "m"] {
        rig.act(Act::Put(letter.into()));
    }
    let count = |rig: &Rig| rig.app.project.as_ref().unwrap().page_of(pad).count_waves();
    assert_eq!(count(&rig), 0);
    rig.act(Act::Put(" ".into()));
    assert_eq!(count(&rig), 1);
    rig.act(Act::Go(Motion::By(Step::Left), false));
    assert_eq!(count(&rig), 1);
}

#[test]
fn a_long_book_is_checked_without_a_wait() {
    let mut rig = Rig::new();
    rig.make("Long");
    let name = "Jem and Mara counted the letters twice, and nobody spoke of it.";
    rig.with_card("Jem", &[]);
    for place in 0..40 {
        if place > 0 {
            rig.follow(Command::NewChapter);
        }
        rig.write(&format!("{TEXT}\n\n{MORE}\n\n{name}\n\n").repeat(12));
    }
    rig.write(" wommen");
    let words = rig.project().words();
    assert!(words > 100_000, "{words}");
    let timed = |rig: &mut Rig, what: &mut dyn FnMut(&mut Rig)| {
        let start = Instant::now();
        what(rig);
        start.elapsed()
    };
    let known = timed(&mut rig, &mut |rig| rig.app.keep_spelling());
    rig.project().page.go(Place::default());
    let mut find = |rig: &mut Rig| {
        let found = rig.project().page.next_wrong(false).unwrap();
        assert_eq!(found.text, "wommen");
    };
    let first = timed(&mut rig, &mut find);
    let second = timed(&mut rig, &mut find);
    rig.tell(Message::Section(Section::World));
    rig.follow(Command::NewNote(Kind::Place));
    let name = timed(&mut rig, &mut |rig| rig.put(&Key::Name, "Vael"));
    println!("{words} words: {known:?} {first:?} {second:?} {name:?}");
    assert!(known.as_millis() < 20 && first.as_millis() < 500);
}
