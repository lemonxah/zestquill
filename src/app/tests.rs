mod asking;
mod avoiding;
mod boards;
mod export;
mod facts;
mod finding;
mod flowing;
mod hosting;
mod keeping;
mod lanes;
mod large;
mod lasting;
mod lore;
mod marking;
mod news;
mod pads;
mod place;
mod play;
mod proof;
mod quotes;
mod random;
mod records;
mod spelling;
mod taking;
mod talk;
mod windows;

use super::carry::{Goal, Thing};
use super::*;
use crate::kit::Element;
use crate::page::Motion;
use crate::view::{BAR, LIST_PANEL, MIDDLE, PLAY, SIDE, STATUS, TOOLS};
use iced::futures::channel::mpsc::{UnboundedReceiver, unbounded};
use iced::{Font, Rectangle};
use iced_test::Simulator;
use iced_test::selector::{self, Candidate};
use quill_book::pages::{Pick, Step};
use quill_book::{Field, Kind, files};
use std::path::Path;
use tempfile::TempDir;

const TEXT: &str = "The rain had not stopped for three days, and by the time Jem reached the inn \
her boots were full of it. She stood under the eaves and counted the coins in her palm. Four. \
Enough for soup, not enough for a room.\n\n\u{201c}You are letting the *cold* in,\u{201d} said a \
voice.\n\nShe looked up. The door was open a hand\u{2019}s width, and behind it stood a woman \
with a lamp, and behind the woman there was a long room full of people who had all stopped \
talking.\n\nJem put the coins away. \u{201c}I can pay for soup,\u{201d} she said.\n\n\
\u{201c}Nobody asked.\u{201d} The woman stepped aside, but not far, so that Jem had to turn her \
shoulders to get past. The lamp smelled of fish oil. Somewhere under the floor a dog began to \
bark, and stopped as if a hand had been laid on it.\n\n***\n\nLater, when the soup was gone, she \
tried to remember **who** had spoken first. It mattered. It would matter a good deal more before \
the week was over.";

const MORE: &str = "Morning came grey and quiet. The long room was empty except for the woman, \
who was scrubbing the same table she had scrubbed the night before.\n\n*Who are you, then?* asked \
the note beside the bowl, in small careful letters. Jem turned it over. The other side was \
blank.\n\n\u{201c}Did somebody leave this?\u{201d}\n\nMara did not look up. \u{201c}The post comes \
on Thursdays.\u{201d}";

struct Rig {
    app: App,
    news: UnboundedReceiver<Message>,
    home: TempDir,
    lasting: lasting::Lasting,
}

impl Rig {
    fn new() -> Self {
        Self::at(tempfile::tempdir().unwrap())
    }

    fn at(home: TempDir) -> Self {
        let dirs = Dirs::inside(home.path());
        let (told, news) = unbounded();
        let settings = Settings::read(&dirs);
        let mut app = App::new(dirs, settings, told);
        app.wiki = quill_files::Wiki::near(9);
        Self {
            app,
            news,
            home,
            lasting: lasting::Lasting::new(),
        }
    }

    fn again(mut self) -> Self {
        self.app.end();
        let home = self.home;
        drop(self.app);
        Self::at(home)
    }

    fn tell(&mut self, message: Message) {
        let _task = self.app.update(message);
        self.lasting.look(&self.app);
    }

    fn follow(&mut self, command: Command) {
        self.tell(Message::Do(command));
    }

    fn act(&mut self, act: Act) {
        self.tell(Message::Act(act));
    }

    fn project(&mut self) -> &mut Project {
        self.app.project.as_mut().unwrap()
    }

    fn book(&self) -> &quill_book::Book {
        &self.app.project.as_ref().unwrap().book
    }

    fn make(&mut self, title: &str) {
        self.follow(Command::NewBook);
        self.tell(Message::Type(Line::Title, title.into()));
        self.follow(Command::MakeBook);
        assert!(self.app.popup.is_none(), "{:?}", self.app.told);
    }

    fn write(&mut self, text: &str) {
        self.act(Act::Paste(text.into()));
    }

    fn put(&mut self, key: &Key, text: &str) {
        let paste = text_editor::Edit::Paste(std::sync::Arc::new(text.into()));
        self.tell(Message::Field(key.clone(), text_editor::Action::SelectAll));
        self.tell(Message::Field(
            key.clone(),
            text_editor::Action::Edit(paste),
        ));
    }

    fn settle(&mut self) {
        for _ in 0..2000 {
            while let Ok(message) = self.news.try_recv() {
                self.tell(message);
            }
            let project = self.project();
            if project.is_saved() && !project.is_waiting {
                return;
            }
            if project.has_changes() {
                project.save();
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        panic!("not settled: {:?}", self.project().trouble);
    }

    fn hear(&mut self) {
        std::thread::sleep(Duration::from_millis(60));
        while let Ok(message) = self.news.try_recv() {
            self.tell(message);
        }
    }

    fn titles(&self) -> Vec<String> {
        let chapters = self.book().chapters.iter();
        chapters.map(|chapter| chapter.title.clone()).collect()
    }

    fn text(&self, place: usize) -> String {
        self.book().text(self.book().chapters[place].id)
    }

    fn simulator(&self) -> Simulator<'_, Message> {
        self.simulated(self.app.size, self.app.view())
    }

    fn simulated<'a>(&self, size: Size, view: Element<'a>) -> Simulator<'a, Message> {
        let settings = iced::Settings {
            fonts: crate::fonts(),
            default_font: Font::DEFAULT,
            ..iced::Settings::default()
        };
        Simulator::with_size(settings, size, view)
    }

    fn click(&mut self, text: &str) {
        let mut shown = self.simulator();
        shown
            .click(text)
            .unwrap_or_else(|error| panic!("{text}: {error}"));
        let messages: Vec<Message> = shown.into_messages().collect();
        assert!(!messages.is_empty(), "nothing happens at {text}");
        messages.into_iter().for_each(|message| self.tell(message));
    }

    fn place_of(&self, text: &str) -> Rectangle {
        let own = self.texts().into_iter().find(|own| own.0 == text);
        own.unwrap_or_else(|| panic!("{text} is not shown")).1
    }

    fn drag(&mut self, from: Point, to: Point) {
        let moved =
            |position: Point| iced::Event::Mouse(iced::mouse::Event::CursorMoved { position });
        let left = iced::mouse::Button::Left;
        let mut shown = self.simulator();
        shown.point_at(from);
        shown.simulate([iced::Event::Mouse(iced::mouse::Event::ButtonPressed(left))]);
        let near = from + iced::Vector::new(9.0, 9.0);
        shown.point_at(near);
        shown.simulate([moved(near)]);
        let messages: Vec<Message> = shown.into_messages().collect();
        messages.into_iter().for_each(|message| self.tell(message));
        assert!(self.app.lifted.is_some(), "nothing was lifted at {from:?}");
        let mut shown = self.simulator();
        shown.point_at(to);
        shown.simulate([moved(to)]);
        shown.simulate([iced::Event::Mouse(iced::mouse::Event::ButtonReleased(left))]);
        let messages: Vec<Message> = shown.into_messages().collect();
        messages.into_iter().for_each(|message| self.tell(message));
        assert!(self.app.lifted.is_none());
    }

    fn show(&self, name: &str) {
        self.pictured(name, self.simulator());
    }

    fn pictured(&self, name: &str, mut shown: Simulator<'_, Message>) {
        let picture = shown.snapshot(&self.app.style.theme()).unwrap();
        if let Ok(folder) = std::env::var("QUILL_PICTURES") {
            let path = Path::new(&folder).join(format!("{name}.png"));
            let _ = std::fs::remove_file(path.with_file_name(format!("{name}-tiny-skia.png")));
            picture.matches_image(path).unwrap();
        }
    }

    fn frames(&self) -> Vec<(String, Rectangle)> {
        let ids = [
            BAR, LIST_PANEL, MIDDLE, SIDE, PLAY, TOOLS, STATUS, PAGE, LIST,
        ];
        let mut found = Vec::new();
        let mut shown = self.simulator();
        for id in ids {
            if let Ok(target) = shown.find(selector::id(id)) {
                found.push((id.to_owned(), target.bounds()));
            }
        }
        found
    }

    fn texts(&self) -> Vec<(String, Rectangle)> {
        let mut found = Vec::new();
        let mut shown = self.simulator();
        let all = |candidate: Candidate<'_>| -> Option<()> {
            if let Candidate::Text {
                content, bounds, ..
            } = candidate
            {
                found.push((content.to_owned(), bounds));
            }
            None
        };
        let _ = shown.find(all);
        found
    }

    fn sample() -> Self {
        let mut rig = Self::new();
        rig.app.settings.author = "A. Writer".into();
        rig.make("The Post Comes on Thursdays");
        let first = rig.book().chapters[0].id;
        rig.follow(Command::NameChapter(first));
        rig.tell(Message::Type(Line::Name, "The Inn at the Ford".into()));
        rig.follow(Command::TakeName);
        rig.write(TEXT);
        rig.follow(Command::NewChapter);
        rig.write(MORE);
        rig
    }

    fn with_card(&mut self, name: &str, fields: &[(Field, &str)]) {
        self.follow(Command::NewCard);
        self.tell(Message::Type(Line::Name, name.into()));
        self.follow(Command::TakeCardName);
        for (field, text) in fields {
            self.put(&Key::Card(*field), text);
        }
    }

    fn with_people(&mut self) {
        let jem = [
            (Field::Age, "26"),
            (
                Field::Who,
                "Carries letters between towns that no longer talk to each other.",
            ),
            (
                Field::Look,
                "Small, freckled, wears a coat two sizes too large.",
            ),
            (Field::Wants, "To deliver the last letter and stop."),
        ];
        self.with_card("Jem", &jem);
        let mara = [
            (Field::Age, "51"),
            (
                Field::Who,
                "Keeps the inn at the ford and everything that is said in it.",
            ),
            (Field::Look, "Tall, grey braid, ink on the left hand."),
            (
                Field::Speech,
                "Short sentences. Answers a question with the weather.",
            ),
            (
                Field::Wants,
                "That the letter is never opened in her house.",
            ),
            (Field::Hides, "She wrote it herself, eleven years ago."),
        ];
        self.with_card("Mara", &mara);
        self.tell(Message::Relate("Jem".into()));
        self.put(&Key::Relation(0), "knows her mother\u{2019}s handwriting");
    }

    fn with_world(&mut self) {
        self.tell(Message::Section(Section::World));
        for (kind, name, text) in [
            (
                Kind::Place,
                "The ford",
                "The only crossing for two days in each direction.",
            ),
            (
                Kind::Place,
                "The inn",
                "One long room, nine beds, a cellar nobody mentions.",
            ),
            (
                Kind::Group,
                "The post",
                "Forty riders, sworn to carry and not to read.",
            ),
        ] {
            self.follow(Command::NewNote(kind));
            self.put(&Key::Name, name);
            self.put(&Key::Text, text);
        }
    }
}

#[test]
fn a_book_is_made_written_closed_and_opened_again() {
    let mut rig = Rig::sample();
    rig.with_people();
    rig.with_world();
    let folder = rig.project().folder.clone();
    assert!(folder.starts_with(rig.home.path().canonicalize().unwrap().join("Documents")));
    let book = rig.book().clone();
    let mut rig = rig.again();
    assert!(rig.app.project.is_none());
    assert_eq!(rig.app.shelf.books[0].title, "The Post Comes on Thursdays");
    rig.show("start");
    rig.click("The Post Comes on Thursdays");
    let now = rig.book();
    assert_eq!(now.chapters, book.chapters);
    assert_eq!((rig.text(0).as_str(), rig.text(1).as_str()), (TEXT, MORE));
    assert_eq!(now.stage.cast, book.stage.cast);
    assert_eq!(now.notes, book.notes);
    assert_eq!(now.author, "A. Writer");
}

#[test]
fn chapters_are_made_renamed_moved_split_joined_and_deleted_with_undo() {
    let mut rig = Rig::sample();
    let second = rig.book().chapters[1].id;
    rig.follow(Command::NameChapter(second));
    rig.tell(Message::Type(Line::Name, "Thursday".into()));
    rig.follow(Command::TakeName);
    assert_eq!(rig.titles(), ["The Inn at the Ford", "Thursday"]);
    rig.follow(Command::MoveChapter(second, false));
    assert_eq!(rig.titles(), ["Thursday", "The Inn at the Ford"]);
    rig.follow(Command::Undo);
    rig.follow(Command::RemoveChapter(second));
    assert_eq!(rig.titles(), ["The Inn at the Ford"]);
    let told = rig.app.told.clone().unwrap();
    assert_eq!(told.way, Some(Command::Undo));
    rig.follow(Command::Undo);
    assert_eq!(rig.titles(), ["The Inn at the Ford", "Thursday"]);
    assert_eq!(rig.text(1), MORE);
    rig.follow(Command::GoToChapter(second));
    let after = MORE.find("*Who").unwrap();
    let project = rig.project();
    let place = project.page.at;
    project.page.go(quill_book::pages::Place {
        at: place.at + after,
        ..place
    });
    rig.follow(Command::SplitChapter);
    assert_eq!(rig.titles().len(), 3);
    assert!(rig.text(2).starts_with("*Who are you"));
    rig.follow(Command::JoinChapter(second));
    assert_eq!(rig.titles(), ["The Inn at the Ford", "Thursday"]);
    assert_eq!(rig.text(1), MORE);
    rig.settle();
    let names = std::fs::read_dir(rig.project().folder.join("chapters")).unwrap();
    assert_eq!(names.count(), 2);
}

#[test]
fn italics_and_the_box_for_ideas_share_a_key() {
    let mut rig = Rig::sample();
    let heard = |rig: &Rig, letter: &str| -> Option<String> {
        let mut shown = rig.simulator();
        shown.point_at(iced::Point::new(700.0, 400.0));
        shown.simulate(iced_test::simulator::click());
        let keys = iced::keyboard::Modifiers::CTRL;
        let event = iced::keyboard::Event::KeyPressed {
            key: iced::keyboard::Key::Character(letter.into()),
            modified_key: iced::keyboard::Key::Character(letter.into()),
            physical_key: iced::keyboard::key::Physical::Unidentified(
                iced::keyboard::key::NativeCode::Unidentified,
            ),
            location: iced::keyboard::Location::Standard,
            modifiers: keys,
            text: None,
            repeat: false,
        };
        let own = keys::command(&event);
        let status = shown.simulate([iced::Event::Keyboard(event)]);
        let last = shown.into_messages().last();
        let is_free = status.first() == Some(&iced::event::Status::Ignored);
        let message = if is_free { own } else { last };
        message.map(|message| format!("{message:?}"))
    };
    assert_eq!(heard(&rig, "i").unwrap(), "Do(Think)");
    assert_eq!(heard(&rig, "e").unwrap(), "Act(Look(Italic))");
    assert_eq!(heard(&rig, "k").unwrap(), "Do(Seek)");
    rig.act(Act::All);
    assert_eq!(heard(&rig, "i").unwrap(), "Act(Look(Italic))");
    rig.act(Act::Look(Pick::Italic));
    assert!(rig.text(1).starts_with("*Morning came"));
}

#[test]
fn cards_are_filled_renamed_and_deleted_with_undo() {
    let mut rig = Rig::sample();
    rig.with_people();
    assert_eq!(rig.project().around.places.len(), 1);
    rig.tell(Message::Choose(Chosen::Card("Jem".into())));
    let counts: Vec<usize> = rig
        .project()
        .around
        .places
        .iter()
        .map(|own| own.count)
        .collect();
    assert_eq!(counts, [3, 1]);
    rig.tell(Message::Type(Line::Name, "Mara".into()));
    assert!(!rig.project().is_name_free());
    rig.follow(Command::TakeCardName);
    assert_eq!(rig.project().chosen, Chosen::Card("Jem".into()));
    rig.tell(Message::Type(Line::Name, "Jemima".into()));
    rig.follow(Command::TakeCardName);
    let mara = fields::card(rig.book(), "Mara").unwrap();
    assert_eq!(mara.relations[0].to, "Jemima");
    rig.follow(Command::Undo);
    assert!(fields::card(rig.book(), "Jem").is_some());
    rig.follow(Command::RemoveCard("Jem".into()));
    assert!(fields::card(rig.book(), "Jem").is_some());
    let told = rig.app.told.as_ref().unwrap();
    assert!(told.text.starts_with("Jem is part of the story"));
    let ties = |rig: &Rig| fields::card(rig.book(), "Mara").unwrap().relations.len();
    rig.follow(Command::NewCard);
    rig.tell(Message::Type(Line::Name, "Odile".into()));
    rig.follow(Command::TakeCardName);
    rig.tell(Message::Choose(Chosen::Card("Mara".into())));
    rig.tell(Message::Relate("Odile".into()));
    assert_eq!(ties(&rig), 2);
    rig.tell(Message::Choose(Chosen::Card("Odile".into())));
    rig.follow(Command::RemoveCard("Odile".into()));
    assert_eq!(ties(&rig), 1);
    assert_eq!(rig.project().chosen, Chosen::Nothing);
    rig.follow(Command::Undo);
    assert_eq!(ties(&rig), 2);
    let jem = fields::card(rig.book(), "Jem").unwrap();
    assert_eq!(jem.field(Field::Age), "26");
    assert_eq!(rig.text(0), TEXT);
}

#[test]
fn pages_of_the_world_are_filled_moved_and_deleted_with_undo() {
    let mut rig = Rig::sample();
    rig.with_world();
    let Chosen::Note(id) = rig.project().chosen else {
        panic!("nothing chosen");
    };
    rig.tell(Message::Kind(Kind::Magic));
    let labels = project::labels(fields::note(rig.book(), id).unwrap());
    assert!(!labels.is_empty());
    rig.put(
        &Key::Extra(labels[0].clone()),
        "Nobody may read a letter aloud.",
    );
    rig.put(&Key::Page, "Long page.\n\nWith two paragraphs.");
    rig.settle();
    let folder = rig.project().folder.clone();
    let mut rig = rig.again();
    rig.follow(Command::Open(folder));
    let note = fields::note(rig.book(), id).unwrap().clone();
    assert_eq!((note.name.as_str(), note.kind), ("The post", Kind::Magic));
    assert_eq!(note.extra[0].1, "Nobody may read a letter aloud.");
    assert_eq!(note.page, "Long page.\n\nWith two paragraphs.");
    rig.follow(Command::RemoveNote(id));
    assert_eq!(fields::note(rig.book(), id), Some(&note));
    rig.tell(Message::Choose(Chosen::Note(id)));
    rig.put(&Key::Name, "The grey riders");
    let note = fields::note(rig.book(), id).unwrap().clone();
    rig.follow(Command::RemoveNote(id));
    assert!(fields::note(rig.book(), id).is_none());
    rig.follow(Command::Undo);
    assert_eq!(fields::note(rig.book(), id), Some(&note));
}

#[test]
fn everything_is_found_and_the_way_leads_there() {
    let mut rig = Rig::sample();
    rig.with_people();
    rig.with_world();
    rig.follow(Command::Seek);
    rig.tell(Message::Type(Line::Seek, "mara".into()));
    rig.show("seek");
    let found = |rig: &Rig| match &rig.app.popup {
        Some(Popup::Seek(seek)) => seek.found.clone(),
        _ => Vec::new(),
    };
    assert!(found(&rig).len() >= 2);
    let card = found(&rig)
        .iter()
        .position(|own| own.title == "Mara")
        .unwrap();
    rig.follow(Command::Pick(card));
    assert_eq!(rig.project().chosen, Chosen::Card("Mara".into()));
    rig.follow(Command::Seek);
    rig.tell(Message::Type(Line::Seek, "careful letters".into()));
    rig.follow(Command::Pick(usize::MAX));
    assert_eq!(rig.project().page.selected(), "careful letters");
    rig.follow(Command::Find);
    rig.tell(Message::Type(Line::Find, "jem".into()));
    assert_eq!(rig.project().page.hits.len(), 4);
    rig.tell(Message::Type(Line::New, "Anna".into()));
    rig.show("find");
    rig.follow(Command::Replace(true));
    assert!(rig.text(0).contains("Anna reached the inn") && !rig.text(1).contains("Jem"));
    rig.follow(Command::Undo);
    assert_eq!((rig.text(0).as_str(), rig.text(1).as_str()), (TEXT, MORE));
    rig.settle();
    rig.follow(Command::Versions);
    rig.hear();
    rig.show("versions");
    let Some(Popup::Versions(Some(versions))) = &rig.app.popup else {
        panic!("no versions");
    };
    assert!(
        versions
            .iter()
            .any(|version| version.name.contains("replacing"))
    );
}

#[test]
fn an_old_version_comes_back_and_the_new_one_is_kept() {
    let mut rig = Rig::sample();
    rig.settle();
    let first = rig.book().chapters[0].id;
    rig.follow(Command::GoToChapter(first));
    rig.act(Act::All);
    rig.act(Act::Erase(Step::Left));
    assert_eq!(rig.text(0), "");
    rig.write("Something else.");
    rig.settle();
    rig.follow(Command::Versions);
    rig.hear();
    let Some(Popup::Versions(Some(versions))) = &rig.app.popup else {
        panic!("no versions");
    };
    let place = versions
        .iter()
        .position(|own| own.name.contains("deletion"));
    rig.follow(Command::Restore(place.unwrap()));
    assert!(rig.project().is_waiting);
    rig.settle();
    assert_eq!(rig.text(0), TEXT);
    rig.follow(Command::Undo);
    assert_eq!(rig.text(0), "Something else.");
}

#[test]
fn a_file_changed_by_another_program_is_asked_about() {
    let mut rig = Rig::sample();
    rig.settle();
    let chapters = rig.project().folder.join("chapters");
    let file = |start: &str| {
        let files = std::fs::read_dir(&chapters).unwrap().flatten();
        let mut paths = files.map(|file| file.path());
        let is_own = |path: &PathBuf| {
            path.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with(start)
        };
        paths.find(is_own).unwrap()
    };
    let first = file("01");
    let own = std::fs::read_to_string(&first).unwrap();
    std::fs::write(&first, own.replace("Enough for soup", "Enough for bread")).unwrap();
    rig.tell(Message::Focus(true));
    rig.hear();
    assert_eq!(rig.project().outside.len(), 1);
    rig.show("outside");
    rig.click("Take that one");
    rig.settle();
    assert!(rig.text(0).contains("Enough for bread"));
    let own = std::fs::read_to_string(&first).unwrap();
    std::fs::write(&first, own.replace("Enough for bread", "Enough for beer")).unwrap();
    rig.tell(Message::Focus(true));
    rig.hear();
    rig.click("Keep mine");
    rig.settle();
    assert!(rig.text(0).contains("Enough for bread"));
    assert!(
        std::fs::read_to_string(&first)
            .unwrap()
            .contains("Enough for bread")
    );
}

#[test]
fn a_book_is_open_only_once() {
    let mut rig = Rig::sample();
    rig.settle();
    let folder = rig.project().folder.clone();
    let mut other = Rig::new();
    other.follow(Command::Open(folder.clone()));
    assert!(other.app.project.is_none());
    let told = other.app.told.clone().unwrap().text;
    assert!(told.contains("open in another window"), "{told}");
    other.follow(Command::Trash(folder.clone()));
    let told = other.app.told.clone().unwrap().text;
    assert!(told.contains("open in another window"), "{told}");
    assert!(folder.join("chapters").exists());
    rig.app.end();
    drop(rig.app);
    other.follow(Command::Open(
        folder.join("The Post Comes on Thursdays.quill"),
    ));
    assert!(other.app.project.is_some(), "{:?}", other.app.told);
}

#[test]
fn books_stay_apart_when_they_are_changed_in_turns() {
    let mut rig = Rig::new();
    let mut folders = Vec::new();
    for name in ["One", "Two", "Three"] {
        rig.make(name);
        folders.push(rig.project().folder.clone());
    }
    for turn in 0..4 {
        for (place, folder) in folders.iter().enumerate() {
            rig.follow(Command::Open(folder.clone()));
            rig.write(&format!("Book {place}, turn {turn}. "));
            rig.with_card(
                &format!("Person {place}{turn}"),
                &[(Field::Who, "Somebody")],
            );
            if (place + turn) % 3 == 0 {
                rig = rig.again();
            }
        }
    }
    for (place, folder) in folders.iter().enumerate() {
        rig.follow(Command::Open(folder.clone()));
        let text: Vec<String> = (0..4)
            .map(|turn| format!("Book {place}, turn {turn}."))
            .collect();
        assert_eq!(rig.text(0).trim(), text.join(" "));
        let names = rig.book().stage.cast.iter().map(|card| card.name.clone());
        let wanted: Vec<String> = (0..4).map(|turn| format!("Person {place}{turn}")).collect();
        assert_eq!(names.collect::<Vec<_>>(), wanted);
    }
}

#[test]
fn books_are_renamed_archived_and_moved_to_the_trash() {
    let mut rig = Rig::new();
    rig.make("One");
    let one = rig.project().folder.clone();
    rig.write("Text of the first book.");
    rig.make("Two");
    rig.follow(Command::NameBook(one.clone()));
    rig.tell(Message::Type(Line::Name, "First".into()));
    rig.follow(Command::TakeName);
    rig.follow(Command::Archive(one.clone(), true));
    let known = rig
        .app
        .shelf
        .books
        .iter()
        .find(|book| book.folder == one)
        .unwrap();
    assert_eq!((known.title.as_str(), known.is_archived), ("First", true));
    rig.tell(Message::Section(Section::Books));
    rig.show("books");
    rig.follow(Command::AskTrash(one.clone()));
    rig.show("trash");
    rig.click("Move to the trash");
    assert!(!one.exists());
    let trash = rig.home.path().join("Trash");
    let name = one.file_name().unwrap();
    assert!(files::peek(&trash.join("files").join(name)).is_some());
    let info = std::fs::read_to_string(trash.join("info").join("One.trashinfo")).unwrap();
    assert!(
        info.starts_with("[Trash Info]\nPath=/") && info.contains("/One\n"),
        "{info}"
    );
    assert_eq!(rig.app.shelf.books.len(), 1);
}

#[test]
fn the_book_that_is_open_can_be_archived_and_moved_to_the_trash() {
    let mut rig = Rig::new();
    rig.make("One");
    rig.write("Text of the only book.");
    let one = rig.project().folder.clone();
    rig.follow(Command::NewPad);
    rig.follow(Command::Archive(one.clone(), true));
    assert!(rig.app.shelf.books[0].is_archived);
    assert!(files::peek(&one).unwrap().is_archived);
    rig.follow(Command::Archive(one.clone(), false));
    rig.write(" The last words.");
    rig.tell(Message::Section(Section::Books));
    rig.follow(Command::AskTrash(one.clone()));
    rig.click("Move to the trash");
    assert!(rig.app.project.is_none() && !one.exists());
    rig.show("after-the-trash");
    let trash = rig.home.path().join("Trash").join("files");
    let old = files::Store::open(&trash.join(one.file_name().unwrap())).unwrap();
    assert!(old.book.pads[0].text.contains("The last words."));
    assert!(rig.app.shelf.books.is_empty() && rig.app.settings.last.as_os_str().is_empty());
    rig.make("Two");
    rig.write("Text of the next book.");
    assert!(rig.text(0).contains("next book"));
}

#[test]
fn a_book_that_can_not_go_to_the_trash_stays_open() {
    let mut rig = Rig::new();
    rig.make("One");
    rig.write("Text of the only book.");
    let one = rig.project().folder.clone();
    std::fs::write(rig.home.path().join("Trash"), "no folder").unwrap();
    rig.follow(Command::Trash(one.clone()));
    assert_eq!(rig.project().folder, one);
    assert!(rig.text(0).contains("only book"));
    assert!(rig.app.told.is_some());
}

#[test]
fn nothing_moves_when_values_change() {
    let mut rig = Rig::sample();
    rig.with_people();
    rig.settle();
    rig.tell(Message::Section(Section::Chapters));
    rig.act(Act::Go(Motion::By(Step::Start), false));
    let (frames, texts) = (rig.frames(), rig.texts());
    assert_eq!(frames.len(), 8);
    let check = |rig: &Rig, what: &str| {
        assert_eq!(rig.frames(), frames, "{what}");
        let now = rig.texts();
        for (text, bounds) in texts.iter().filter(|own| own.1.width > 0.0) {
            let same = now
                .iter()
                .filter(|own| own.0 == *text)
                .map(|own| own.1.position());
            let same: Vec<_> = same.collect();
            assert!(
                same.is_empty() || same.contains(&bounds.position()),
                "{what}: {text} {bounds:?} {same:?}"
            );
        }
        let kept = texts
            .iter()
            .filter(|own| now.iter().any(|new| new.0 == own.0));
        let kept = kept.count();
        assert!(kept + 4 >= texts.len(), "{what}: {kept} of {}", texts.len());
    };
    rig.act(Act::Put("Words and more words ".into()));
    check(&rig, "typing");
    rig.settle();
    check(&rig, "saved");
    rig.act(Act::Go(Motion::Down, true));
    check(&rig, "selected");
    rig.app.tell("A message", Some(Command::Undo));
    check(&rig, "a message");
    rig.follow(Command::Find);
    rig.tell(Message::Type(Line::Find, "the".into()));
    check(&rig, "finding");
    rig.follow(Command::NextHit(false));
    check(&rig, "next hit");
    rig.project().trouble = Some("No space left on device (os error 28)".into());
    check(&rig, "trouble");
}

#[test]
fn a_book_of_a_hundred_thousand_words_stays_quick() {
    let mut rig = Rig::new();
    rig.make("Long");
    let chapter = [TEXT, MORE, TEXT, MORE].join("\n\n").repeat(12);
    let words = quill_book::words::count(&chapter);
    for _ in 0..100_000 / words + 1 {
        rig.write(&chapter);
        rig.follow(Command::NewChapter);
    }
    rig.settle();
    assert!(rig.project().words() > 100_000);
    let folder = rig.project().folder.clone();
    let mut rig = rig.again();
    let start = Instant::now();
    rig.follow(Command::Open(folder));
    let opened = start.elapsed();
    drop(rig.simulator());
    let shown = start.elapsed();
    let mut longest = Duration::ZERO;
    for letter in "A line in a long book".chars() {
        let start = Instant::now();
        rig.act(Act::Put(letter.to_string()));
        drop(rig.app.view());
        longest = longest.max(start.elapsed());
    }
    rig.show("long");
    rig.follow(Command::NewPad);
    rig.write(&chapter.repeat(2));
    let mut longest_on_pad = Duration::ZERO;
    for letter in "A line".chars() {
        let start = Instant::now();
        rig.act(Act::Put(letter.to_string()));
        drop(rig.app.view());
        longest_on_pad = longest_on_pad.max(start.elapsed());
    }
    let words = rig.book().pads[0].text.split_whitespace().count();
    println!("a pad with {words} words, letter at most {longest_on_pad:?}");
    assert!(longest_on_pad < Duration::from_millis(400));
    let start = Instant::now();
    rig.follow(Command::Seek);
    rig.tell(Message::Type(Line::Seek, "careful letters".into()));
    let sought = start.elapsed();
    println!("opened {opened:?}, shown {shown:?}, letter at most {longest:?}, sought {sought:?}");
    assert!(opened < Duration::from_secs(4) && longest < Duration::from_millis(400));
}

#[test]
fn pages_look_right_in_dark_and_light_and_at_the_least_size() {
    let mut rig = Rig::sample();
    rig.with_people();
    rig.with_world();
    rig.settle();
    rig.app.told = None;
    for (name, shade) in [("dark", Shade::Dark), ("light", Shade::Light)] {
        rig.tell(Message::Shade(shade));
        rig.tell(Message::Section(Section::World));
        rig.app.settings.list.is_open = true;
        rig.show(&format!("world-{name}"));
        rig.tell(Message::Section(Section::Characters));
        rig.tell(Message::Choose(Chosen::Card("Mara".into())));
        rig.show(&format!("card-{name}"));
        rig.tell(Message::Section(Section::Chapters));
        rig.tell(Message::Choose(Chosen::Nothing));
        let first = rig.book().chapters[0].id;
        rig.follow(Command::GoToChapter(first));
        rig.show(&format!("page-{name}"));
    }
    let last = rig.book().chapters[1].id;
    rig.tell(Message::Menu(
        popup::Target::Chapter(last),
        Point::new(150.0, 110.0),
    ));
    rig.show("menu");
    rig.follow(Command::NewBook);
    rig.show("new-book");
    rig.follow(Command::Settings);
    rig.show("settings");
    rig.follow(Command::About);
    rig.show("about");
    rig.tell(Message::Close);
    rig.tell(Message::Shade(Shade::Dark));
    rig.app.size = Size::new(900.0, 600.0);
    rig.show("least");
    rig.tell(Message::Choose(Chosen::Card("Mara".into())));
    rig.show("least-card");
    rig.tell(Message::Choose(Chosen::Nothing));
    rig.app.size = Size::new(1920.0, 1080.0);
    rig.tell(Message::TextSize(18.0));
    rig.follow(Command::Dress);
    rig.show("large");
}

#[test]
fn the_storyline_grows_and_ideas_find_their_place() {
    let mut rig = Rig::sample();
    rig.tell(Message::Section(Section::Idea));
    rig.put(
        &Key::Idea(quill_book::Part::Idea),
        "A letter carrier has to deliver a letter that its own writer wants to burn.",
    );
    rig.follow(Command::NewPoint(None));
    let first = rig.book().points[0].id;
    rig.put(&Key::Point(first), "Jem comes to the inn");
    rig.follow(Command::PointUnder(first));
    let inside = rig.book().points[0].points[0].id;
    rig.put(&Key::Point(inside), "Nobody wants to know the letter");
    rig.follow(Command::NewPoint(Some(first)));
    let second = rig.book().points[1].id;
    rig.put(&Key::Point(second), "Mara finds out who sent it");
    rig.follow(Command::StandPoint(first, quill_book::Stand::Written));
    let chapter = rig.book().chapters[0].id;
    rig.follow(Command::LinkPoint(first, Some(chapter)));
    rig.follow(Command::Think);
    rig.tell(Message::Type(
        Line::Thought,
        "The dog under the floor is not a dog".into(),
    ));
    rig.follow(Command::KeepThought);
    rig.app.told = None;
    rig.show("idea");
    let thought = rig.book().thoughts[0].id;
    rig.follow(Command::ThoughtToPoint(thought));
    assert_eq!(
        rig.book().points[2].text,
        "The dog under the floor is not a dog"
    );
    rig.follow(Command::ChapterOf(second));
    assert_eq!(rig.titles()[2], "Mara finds out who sent it");
    rig.follow(Command::Undo);
    rig.follow(Command::Undo);
    assert_eq!(rig.book().thoughts.len(), 1);
    assert_eq!(rig.titles().len(), 2);
}

#[test]
fn chapters_points_and_ideas_are_dragged() {
    let mut rig = Rig::sample();
    let left = |rig: &Rig, text: &str, down: f32| {
        let bounds = rig.place_of(text);
        Point::new(bounds.x + 4.0, bounds.y + bounds.height * down)
    };
    let from = left(&rig, "Chapter 2", 0.5);
    let to = left(&rig, "The Inn at the Ford", 0.1);
    rig.drag(from, to);
    assert_eq!(rig.titles(), ["", "The Inn at the Ford"]);
    assert_eq!(rig.text(0), MORE);
    rig.follow(Command::Undo);
    let to = left(&rig, "The Inn at the Ford", 0.9);
    rig.drag(from, to);
    assert_eq!(rig.titles(), ["The Inn at the Ford", ""]);
    rig.drag(from, Point::new(900.0, 500.0));
    assert_eq!(rig.titles(), ["The Inn at the Ford", ""]);

    rig.tell(Message::Section(Section::Idea));
    for text in ["One", "Two", "Three"] {
        rig.follow(Command::NewPoint(None));
        let id = rig.book().points.last().unwrap().id;
        rig.put(&Key::Point(id), text);
    }
    let ids: Vec<u32> = rig.book().points.iter().map(|own| own.id).collect();
    let project = rig.project();
    let goal = Goal::Point(ids[0]);
    project.put(&Thing::Point(ids[2]), &goal, Side::Before);
    project.put(&Thing::Point(ids[1]), &goal, Side::Inside);
    assert_eq!(rig.book().points[0].id, ids[2]);
    assert_eq!(rig.book().points[1].points[0].id, ids[1]);
    rig.with_people();
    rig.follow(Command::Think);
    rig.tell(Message::Type(Line::Thought, "Hates rain".into()));
    rig.follow(Command::KeepThought);
    let thought = rig.book().thoughts[0].id;
    let goal = Goal::Card("Jem".into());
    rig.project()
        .put(&Thing::Thought(thought), &goal, Side::Inside);
    assert!(rig.book().thoughts.is_empty());
    assert_eq!(fields::card(rig.book(), "Jem").unwrap().page, "Hates rain");
    rig.follow(Command::Undo);
    assert_eq!(rig.book().thoughts.len(), 1);
    assert!(fields::card(rig.book(), "Jem").unwrap().page.is_empty());
}

#[test]
fn a_wrong_file_is_refused_and_an_empty_title_is_no_trouble() {
    let mut rig = Rig::new();
    let wrong = rig.home.path().join("wrong.quill");
    std::fs::write(&wrong, "\u{0}\u{1}not a book").unwrap();
    rig.follow(Command::Open(wrong));
    assert!(rig.app.project.is_none() && rig.app.told.is_some());
    rig.follow(Command::Open("/nowhere/a.quill".into()));
    assert!(rig.app.project.is_none());
    rig.make("");
    rig.write("Text.");
    let first = rig.project().folder.clone();
    rig.make("");
    assert_ne!(rig.project().folder, first);
    let all = rig.app.shelf.books.len();
    assert_eq!(all, 2);
}
