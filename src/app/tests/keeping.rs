use super::play::{GOOSE, HERS, RAIN, own};
use super::*;
use crate::play::Message as Own;

impl Rig {
    fn people(&self) -> Vec<String> {
        let cast = self.book().stage.cast.iter();
        cast.map(|card| card.name.clone()).collect()
    }

    fn card_files(&mut self) -> Vec<String> {
        self.settle();
        let folder = self.project().folder.join("characters");
        let files = std::fs::read_dir(folder).unwrap();
        let names = files.map(|file| file.unwrap().file_name().into_string().unwrap());
        let mut names: Vec<String> = names.collect();
        names.sort();
        names
    }

    fn with_odile(&mut self) {
        self.follow(Command::NewCard);
        self.tell(Message::Type(Line::Name, "Odile".into()));
        self.follow(Command::TakeCardName);
        self.put(&Key::Card(Field::Who), "Keeps the ferry");
        self.tell(Message::Choose(Chosen::Card("Mara".into())));
        self.put(&Key::Card(Field::Look), "One eye is grey");
    }

    fn has_all(&mut self) {
        assert_eq!(self.people(), ["Jem", "Mara", "Odile"]);
        let field = |rig: &Self, name: &str, field: Field| {
            let card = fields::card(rig.book(), name).unwrap();
            card.field(field)
        };
        assert_eq!(field(self, "Odile", Field::Who), "Keeps the ferry");
        assert_eq!(field(self, "Mara", Field::Look), "One eye is grey");
        assert_eq!(self.card_files(), ["jem.md", "mara.md", "odile.md"]);
    }
}

#[test]
fn a_card_made_by_hand_stays_when_the_text_at_the_end_changes() {
    let mut rig = Rig::at_play();
    rig.answer(GOOSE);
    rig.say(HERS);
    rig.answer(RAIN);
    rig.with_odile();
    rig.has_all();
    rig.act(Act::All);
    rig.write("Nothing is left.");
    rig.has_all();
    rig.follow(Command::Undo);
    assert_eq!(rig.turns().len(), 4);
    rig.has_all();
}

#[test]
fn a_card_made_by_hand_stays_when_the_last_turn_is_taken_out() {
    let mut rig = Rig::at_play();
    rig.answer(GOOSE);
    rig.with_odile();
    let last = rig.book().pieces[1].id;
    rig.tell(own(Own::TakeOut(last)));
    assert_eq!(rig.turns().len(), 1);
    rig.has_all();
}

#[test]
fn every_turn_stays_with_its_owner_when_a_word_is_replaced_everywhere() {
    let mut rig = Rig::at_play();
    rig.answer(GOOSE);
    rig.say(HERS);
    rig.answer(RAIN);
    let turns = |rig: &Rig| {
        let own = rig.book().pieces.iter().filter(|piece| !piece.is_out);
        own.map(|piece| (piece.id, piece.by, piece.text.replace('3', "e")))
            .collect::<Vec<_>>()
    };
    let before = turns(&rig);
    assert!(before.len() >= 3);
    rig.follow(Command::Find);
    rig.tell(Message::Type(Line::Find, "e".into()));
    rig.tell(Message::Type(Line::New, "3".into()));
    rig.click("All");
    assert!(
        rig.book()
            .pieces
            .iter()
            .any(|piece| piece.text.contains('3'))
    );
    assert_eq!(turns(&rig), before);
    rig.follow(Command::Undo);
    assert!(
        rig.book()
            .pieces
            .iter()
            .all(|piece| !piece.text.contains('3'))
    );
    assert_eq!(turns(&rig), before);
}
