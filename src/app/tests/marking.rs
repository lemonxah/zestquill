use super::*;
use crate::play::{DRAFT, EDITED, Message as Own, Tab};
use crate::spelling::Act as Spell;
use iced::Vector;
use iced::mouse::{self, Button};
use iced::widget::Id;

const WHO: &str = "Wommen of the ford know her. She keeps the inn and teh cellar.";

impl Rig {
    fn tap_at(&mut self, at: Point) {
        let mut shown = self.simulator();
        shown.point_at(at);
        shown.simulate(
            [Button::Right].map(|own| iced::Event::Mouse(mouse::Event::ButtonPressed(own))),
        );
        let messages: Vec<Message> = shown.into_messages().collect();
        messages.into_iter().for_each(|message| self.tell(message));
    }

    fn tap_first_word(&mut self, id: impl Into<Id>) -> Point {
        let at = self.bounds(id).position() + Vector::new(16.0, 14.0);
        self.tap_at(at);
        at
    }

    fn with_mara(&mut self) -> Key {
        self.with_card("Mara", &[(Field::Who, WHO)]);
        Key::Card(Field::Who)
    }

    fn who(&self) -> &str {
        &self.book().stage.card("Mara").unwrap().who
    }

    fn menu_place(&self) -> Option<Point> {
        match &self.app.popup {
            Some(Popup::Menu(_, at)) => Some(*at),
            _ => None,
        }
    }
}

#[test]
fn a_word_on_a_card_is_put_right_from_its_menu_and_nothing_moves() {
    let mut rig = Rig::sample();
    let who = rig.with_mara();
    let before = (rig.frames(), rig.texts());
    rig.show("mark-card");
    rig.follow(Command::Spell(Spell::Switch));
    rig.show("mark-card-off");
    assert_eq!((rig.frames(), rig.texts()), before);
    rig.tap_first_word(who.id());
    assert!(rig.app.popup.is_none());
    rig.follow(Command::Spell(Spell::Switch));
    let at = rig.tap_first_word(who.id());
    assert_eq!(rig.menu_place(), Some(at));
    rig.show("mark-menu");
    let menu = rig.menu();
    let own = menu.iter().position(|name| name.starts_with("Add to"));
    assert_eq!(menu[own.unwrap()..].len(), 3, "{menu:?}");
    rig.click("Women");
    assert!(rig.app.popup.is_none());
    assert_eq!(rig.who(), WHO.replace("Wommen", "Women"));
    rig.follow(Command::Undo);
    assert_eq!(rig.who(), WHO);
    rig.tell(Message::Shade(Shade::Light));
    rig.show("mark-card-light");
}

#[test]
fn a_known_word_opens_nothing_and_an_own_word_can_be_taken_out() {
    let mut rig = Rig::sample();
    let who = rig.with_mara();
    rig.put(&who, "Vael is where she was born.");
    let cursor = |rig: &Rig| {
        let project = rig.app.project.as_ref().unwrap();
        let cursor = project.fields.content(&who).unwrap().cursor();
        (cursor.position, cursor.selection)
    };
    rig.tap_first_word(who.id());
    rig.click("Add to the words of this book");
    assert_eq!(rig.book().spelling.words, ["Vael"]);
    rig.tap_first_word(who.id());
    assert_eq!(rig.menu(), ["Take out of the words of this book"]);
    rig.click("Take out of the words of this book");
    assert!(rig.book().spelling.words.is_empty());
    rig.tap_first_word(who.id());
    rig.click("Ignore here");
    rig.tap_first_word(who.id());
    assert_eq!(rig.menu(), ["Mark this word again"]);
    rig.tell(Message::Close);
    rig.put(&who, "Born by the river.");
    rig.tell(Message::Field(who.clone(), text_editor::Action::SelectAll));
    let old = cursor(&rig);
    rig.tap_first_word(who.id());
    assert!(rig.app.popup.is_none());
    assert_eq!(cursor(&rig), old);
}

#[test]
fn the_field_of_the_play_and_a_turn_in_correction_are_checked() {
    let mut rig = Rig::at_play();
    rig.draft("Wommen look up when she comes in.");
    rig.show("mark-play");
    rig.tap_first_word(Tab::Story.id(DRAFT));
    rig.click("Women");
    let draft = |rig: &Rig| {
        let seat = rig.app.partner.seat.as_ref().unwrap();
        seat.slate(Tab::Story).draft.text()
    };
    assert_eq!(draft(&rig), "Women look up when she comes in.");
    rig.tell(Message::Play(Own::Back));
    assert_eq!(draft(&rig), "Wommen look up when she comes in.");
    let id = rig.book().pieces[0].id;
    rig.tell(Message::Play(Own::Edit(id)));
    let typo = text_editor::Edit::Paste(std::sync::Arc::new("Teh ".into()));
    let start = text_editor::Action::Move(text_editor::Motion::DocumentStart);
    rig.tell(Message::Play(Own::Edited(start)));
    rig.tell(Message::Play(Own::Edited(text_editor::Action::Edit(typo))));
    rig.show("mark-turn");
    rig.tap_first_word(Tab::Story.id(EDITED));
    rig.click("The");
    rig.tell(Message::Play(Own::Keep));
    assert!(rig.turns()[0].1.starts_with("The "));
}

#[test]
fn a_line_of_the_storyline_keeps_its_own_menu_below_the_words() {
    let mut rig = Rig::sample();
    rig.tell(Message::Section(Section::Idea));
    rig.follow(Command::NewPoint(None));
    let id = rig.book().points.last().unwrap().id;
    rig.put(&Key::Point(id), "Known words only");
    rig.tap_first_word(Key::Point(id).id());
    let plain = rig.menu();
    assert!(plain.iter().any(|name| name == "Delete"), "{plain:?}");
    rig.tell(Message::Close);
    rig.put(&Key::Point(id), "Wommen come to the ford");
    rig.tap_first_word(Key::Point(id).id());
    let menu = rig.menu();
    rig.show("mark-point");
    assert!(menu.contains(&"Women".to_owned()));
    assert_eq!(menu[menu.len() - plain.len()..], plain);
}

#[test]
fn a_menu_opens_at_the_pointer_when_the_list_is_scrolled() {
    let mut rig = Rig::sample();
    let id = quill_book::Field::Arc;
    rig.with_card(
        "Mara",
        &[
            (Field::Who, &"She waits.\n".repeat(60)),
            (id, "Wommen know."),
        ],
    );
    let mut shown = rig.simulator();
    let field = || selector::id(Key::Card(id).id());
    let far = shown.find(field()).unwrap().bounds();
    assert!(far.y > rig.app.size.height);
    let side = shown.find(selector::id(SIDE)).unwrap().bounds();
    let delta = mouse::ScrollDelta::Pixels {
        x: 0.0,
        y: side.height * 0.5 - far.y,
    };
    shown.point_at(side.center());
    shown.simulate([iced::Event::Mouse(mouse::Event::WheelScrolled { delta })]);
    let at = shown.find(field()).unwrap();
    let at = at.visible_bounds().unwrap().position() + Vector::new(16.0, 14.0);
    shown.point_at(at);
    let press = mouse::Event::ButtonPressed(Button::Right);
    shown.simulate([iced::Event::Mouse(press)]);
    let messages: Vec<Message> = shown.into_messages().collect();
    messages.into_iter().for_each(|message| rig.tell(message));
    assert_eq!(rig.menu_place(), Some(at));
    assert!(rig.menu().contains(&"Women".to_owned()));
}

#[test]
fn a_word_is_not_marked_while_it_is_typed() {
    let mut rig = Rig::sample();
    let who = rig.with_mara();
    let letter = |rig: &mut Rig, letter: char| {
        let edit = text_editor::Edit::Insert(letter);
        rig.tell(Message::Field(who.clone(), text_editor::Action::Edit(edit)));
    };
    rig.put(&who, "She has ");
    "teh".chars().for_each(|own| letter(&mut rig, own));
    assert!(rig.app.typed.is_some());
    letter(&mut rig, ' ');
    assert!(rig.app.typed.is_none());
    letter(&mut rig, 'x');
    rig.tell(Message::On(
        crate::pads::Paper::Page,
        Box::new(Message::Nothing),
    ));
    assert!(rig.app.typed.is_none());
}

#[test]
fn the_keys_belong_to_the_menu_while_it_is_open() {
    let mut rig = Rig::sample();
    let who = rig.with_mara();
    let press = |rig: &mut Rig| {
        let mut shown = rig.simulator();
        let field = shown.find(selector::id(who.id())).unwrap().bounds();
        shown.point_at(field.center());
        shown.simulate(iced_test::simulator::click());
        let status = shown.tap_key(iced::keyboard::key::Named::ArrowDown);
        status == iced::event::Status::Captured
    };
    assert!(press(&mut rig));
    rig.tap_first_word(who.id());
    let mut shown = rig.simulator();
    let status = shown.tap_key(iced::keyboard::key::Named::ArrowDown);
    assert_eq!(status, iced::event::Status::Ignored);
    drop(shown);
    rig.tell(Message::Arrow(false));
    rig.tell(Message::Enter);
    assert_eq!(rig.who(), WHO.replace("Wommen", "Women"));
}
