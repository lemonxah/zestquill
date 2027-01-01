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

#[test]
fn a_turn_stays_on_its_page_when_an_empty_chapter_was_filled_by_hand() {
    let mut rig = Rig::at_play();
    rig.answer(GOOSE);
    let first = rig.book().chapters[0].id;
    rig.follow(Command::NewAfter(first));
    let second = rig.book().chapters[1].id;
    rig.tell(own(Own::Chapter(first)));
    rig.follow(Command::GoToChapter(second));
    rig.write("Notes for the next day.");
    rig.say(HERS);
    rig.answer(RAIN);
    let text = rig.text(0);
    assert!(text.contains(HERS) && text.ends_with(RAIN), "{text}");
    assert_eq!(rig.text(1), "Notes for the next day.");
    rig.settle();
    let folder = rig.project().folder.clone();
    let mut rig = rig.again();
    rig.follow(Command::Open(folder));
    assert_eq!(rig.text(0), text);
}

#[test]
fn a_page_can_be_named_again_after_undo_and_a_look_at_another_section() {
    let mut rig = Rig::at_play();
    rig.follow(Command::NewNote(Kind::Place));
    let id = rig.book().notes[0].id;
    rig.tell(Message::Choose(Chosen::Note(id)));
    rig.put(&Key::Name, "The Ford");
    rig.project().show(Section::Chapters);
    let depth = rig.project().depth();
    rig.follow(Command::Undo);
    assert_ne!(rig.book().notes[0].name, "The Ford");
    rig.project().show(Section::Idea);
    rig.follow(Command::Redo);
    assert_eq!(rig.book().notes[0].name, "The Ford");
    assert_eq!(rig.project().depth(), depth);
}

#[test]
fn a_book_that_cannot_be_saved_stays_open_until_the_writer_decides() {
    use std::os::unix::fs::PermissionsExt;
    let mut rig = Rig::sample();
    rig.settle();
    let folder = rig.project().folder.clone();
    let chapters = folder.join("chapters");
    let mode = |mode: u32| {
        let mode = std::fs::Permissions::from_mode(mode);
        std::fs::set_permissions(&chapters, mode).unwrap();
    };
    rig.write("Written on a full disk. ");
    let text = rig.text(0);
    mode(0o500);
    rig.tell(Message::Quit);
    assert!(matches!(rig.app.popup, Some(Popup::Unsaved(_))));
    rig.show("unsaved");
    rig.click("Keep it open");
    assert!(rig.app.popup.is_none());
    let other = tempfile::tempdir().unwrap();
    rig.tell(Message::Picked(
        crate::app::files::Ask::Copy,
        Some(other.path().into()),
    ));
    let copy = std::fs::read_dir(other.path()).unwrap().flatten().next();
    let copy = quill_book::files::Store::open(&copy.unwrap().path()).unwrap();
    assert_eq!(copy.book.text(copy.book.chapters[0].id), text);
    rig.follow(Command::Open(copy.store.folder.clone()));
    assert_eq!(rig.project().folder, folder);
    mode(0o700);
    rig.tell(Message::Quit);
    assert!(rig.app.popup.is_none());
    let mut rig = rig.again();
    rig.follow(Command::Open(folder));
    assert_eq!(rig.text(0), text);
}
