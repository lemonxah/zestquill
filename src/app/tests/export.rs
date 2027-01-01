use super::*;
use crate::app::fields::Leaf;
use crate::app::files::Ask;
use crate::export::{Message as Own, file_name, inches};
use crate::view::PRESS;
use quill_export::{Choice, Kind, Numbers, Size as Trim};

impl Rig {
    fn press(&mut self, own: Own) {
        let number = self.app.count;
        self.tell(Message::Export(number, own));
    }

    pub fn pick(&mut self, change: impl FnOnce(&mut Choice)) {
        let mut choice = Choice::read(&self.book().export);
        change(&mut choice);
        self.press(Own::Choice(Box::new(choice)));
    }

    fn is_busy(&self) -> bool {
        self.app.press.as_ref().unwrap().is_busy()
    }

    pub fn pressed(&mut self) {
        for _ in 0..6000 {
            while let Ok(message) = self.news.try_recv() {
                self.tell(message);
            }
            if !self.is_busy() {
                self.hear();
                return;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        panic!("the press never ends");
    }

    pub fn open_press(&mut self) {
        self.follow(Command::Export);
        let room = {
            let mut shown = self.simulator();
            let room = shown.find(selector::id(PRESS)).unwrap();
            room.bounds().size()
        };
        self.press(Own::Room(room));
        self.pressed();
    }

    fn has(&self, text: &str) -> bool {
        self.simulator().find(text).is_ok()
    }

    pub fn write_file(&mut self, path: PathBuf) {
        let ask = Ask::Export("The Post at the Ford.epub".into());
        self.tell(Message::Picked(ask, Some(path)));
    }

    fn told(&self) -> String {
        let told = self.app.told.as_ref();
        told.map(|told| told.text.clone()).unwrap_or_default()
    }
}

fn rig() -> Rig {
    let mut rig = Rig::new();
    rig.make("The Post at the Ford");
    rig.write(&[TEXT; 6].join("\n\n"));
    for title in ["The Letter", "The Bridge"] {
        rig.follow(Command::NewChapter);
        let id = rig.book().chapters.last().unwrap().id;
        rig.project().change(|book| {
            book.set_title(id, title);
        });
        rig.write(&[MORE; 9].join("\n\n"));
    }
    rig.project().change_things(|book| {
        book.author = "R. Doe".into();
        book.language = "en".into();
        book.matter.dedication = "For everyone who waits at a ford".into();
    });
    rig
}

#[test]
fn the_pages_are_shown_and_follow_every_choice() {
    let mut rig = rig();
    rig.open_press();
    rig.show_both("export-ebook");
    rig.pick(|choice| choice.format = Kind::Print);
    rig.pressed();
    for _ in 0..3 {
        rig.press(Own::Turn(false));
    }
    rig.pressed();
    rig.show_both("export-print");
    rig.pick(|choice| {
        choice.numbers = Numbers::ChapterWord;
        choice.size = Trim::Own;
    });
    rig.press(Own::Wide("150 mm".into()));
    let id = rig.book().chapters[1].id;
    rig.press(Own::From(Some(id)));
    rig.pressed();
    rig.show_both("export-part");
    rig.pick(|choice| choice.format = Kind::Markdown);
    rig.pressed();
    assert!(rig.has("The beginning of the file."));
    rig.show_both("export-markdown");
    let kept = Choice::read(&rig.book().export);
    assert_eq!((kept.format, kept.size), (Kind::Markdown, Trim::Own));
    assert!((kept.wide - 5.905).abs() < 0.001);
    rig.settle();
    let mut rig = rig.again();
    let folder = rig.app.settings.last.clone();
    rig.app.open(&folder).unwrap();
    assert_eq!(Choice::read(&rig.book().export), kept);
}

#[test]
fn a_field_is_kept_and_changes_the_pages_after_a_pause() {
    let mut rig = rig();
    rig.open_press();
    rig.put(&Key::Leaf(Leaf::Subtitle), "A tale of letters");
    rig.put(&Key::Contact, "Jo Doe\n1 Long Street");
    assert_eq!(rig.book().subtitle, "A tale of letters");
    let contact = Choice::read(&rig.book().export).contact;
    assert_eq!(contact, "Jo Doe\n1 Long Street");
    assert!(rig.app.has_ticks());
    let start = Instant::now();
    rig.tell(Message::Tick(start));
    assert!(!rig.is_busy());
    rig.tell(Message::Tick(start + Duration::from_secs(1)));
    assert!(rig.is_busy());
    rig.pressed();
    rig.follow(Command::Undo);
    rig.follow(Command::Undo);
    assert_eq!(rig.book().subtitle, "");
    rig.tell(Message::Section(Section::Chapters));
    rig.tell(Message::Tick(start + Duration::from_secs(2)));
    rig.settle();
    rig.tell(Message::Tick(start + Duration::from_secs(60)));
    assert!(!rig.app.has_ticks());
}

#[test]
fn a_book_becomes_a_file_and_no_other_file_is_written_over_unasked() {
    let mut rig = rig();
    rig.open_press();
    let folder = rig.home.path().join("out");
    std::fs::create_dir(&folder).unwrap();
    let path = folder.join("post.epub");
    let is_book = || std::fs::read(&path).unwrap().starts_with(b"PK");
    rig.write_file(folder.join("post"));
    rig.pressed();
    assert!(is_book());
    assert_eq!(rig.app.settings.exports, folder);
    assert!(rig.has("Written: post.epub."));
    rig.show_both("export-written");
    std::fs::write(&path, "mine").unwrap();
    rig.write_file(folder.join("post"));
    rig.pressed();
    assert_eq!(std::fs::read(&path).unwrap(), b"mine");
    rig.write_file(path.clone());
    rig.pressed();
    assert!(is_book());
    rig.write_file(folder.join("nowhere/post.epub"));
    rig.pressed();
    rig.show_both("export-refused");
    rig.write_file(path.clone());
    rig.tell(Message::Section(Section::Chapters));
    rig.pressed();
    assert!(rig.told().starts_with("Written: post.epub"));
}

#[test]
fn a_cover_is_copied_into_the_book_and_a_wrong_file_is_refused() {
    let mut rig = rig();
    rig.open_press();
    let wrong = rig.home.path().join("wrong.png");
    std::fs::write(&wrong, "no picture").unwrap();
    rig.tell(Message::Picked(Ask::Cover, Some(wrong)));
    assert!(rig.book().matter.cover.is_empty());
    assert!(rig.told().contains("is not a JPEG or PNG"));
    let picture = {
        let mut shown = rig.simulator();
        shown.snapshot(&rig.app.style.theme()).unwrap()
    };
    picture
        .matches_image(rig.home.path().join("Mine.png"))
        .unwrap();
    let files = std::fs::read_dir(rig.home.path()).unwrap().flatten();
    let mut paths = files.map(|own| own.path());
    let cover = paths
        .find(|path| path.to_string_lossy().contains("Mine"))
        .unwrap();
    rig.tell(Message::Picked(Ask::Cover, Some(cover)));
    let name = rig.book().matter.cover.clone();
    assert!(name.starts_with("mine") && name.ends_with(".png"), "{name}");
    let folder = rig.app.project.as_ref().unwrap().folder.clone();
    assert!(folder.join("pictures").join(&name).is_file());
    rig.pressed();
    rig.show_both("export-cover");
    rig.press(Own::DropCover);
    assert!(rig.book().matter.cover.is_empty());
    rig.follow(Command::Undo);
    assert_eq!(rig.book().matter.cover, name);
}

#[test]
fn nothing_moves_while_an_export_runs_or_ends() {
    let mut rig = rig();
    rig.app.size = Size::new(900.0, 600.0);
    rig.open_press();
    let places = |rig: &Rig| {
        let mut shown = rig.simulator();
        let ids = [PRESS, BAR, LIST_PANEL, MIDDLE, STATUS, TOOLS];
        ids.map(|id| shown.find(selector::id(id)).unwrap().bounds())
    };
    let before = places(&rig);
    let path = rig.home.path().join("a.epub");
    rig.write_file(path);
    assert_eq!(places(&rig), before);
    rig.pressed();
    assert_eq!(places(&rig), before);
    rig.pick(|choice| choice.format = Kind::Print);
    assert_eq!(places(&rig), before);
    rig.pressed();
    assert_eq!(places(&rig), before);
    rig.show_both("export-small");
}

#[test]
fn sizes_and_names_are_read_with_care() {
    assert_eq!(inches("5,5"), Some(5.5));
    assert_eq!(inches(" 6 in"), Some(6.0));
    assert!((inches("148 mm").unwrap() - 5.8268).abs() < 0.001);
    for text in ["", "-3", "inf", "nan", "wide", "0"] {
        assert_eq!(inches(text), None, "{text}");
    }
    assert_eq!(file_name("A / B: C?", "pdf"), "A  B C.pdf");
    assert_eq!(file_name("..", "epub"), "Book.epub");
    let long = file_name(&"\u{e9}".repeat(300), "md");
    assert_eq!(long.chars().count(), 103);
}
