use super::play::own;
use super::*;
use crate::play::{Message as Own, Tab};
use quill_book::files::Store;
use quill_book::pages::Place;
use quill_book::samples::large;
use quill_export::Kind as FileKind;

const CHAPTERS: usize = 10;
const PAGES: usize = 80;
const TYPED: Duration = Duration::from_millis(100);
const OTHER: Duration = Duration::from_secs(2);

struct Watch {
    rig: Rig,
    slow: Vec<String>,
}

impl Watch {
    fn time(&mut self, what: &str, most: Duration, act: impl FnOnce(&mut Rig)) {
        let start = Instant::now();
        act(&mut self.rig);
        let took = start.elapsed();
        let line = format!("{:>9.1} ms  {what}", took.as_secs_f64() * 1000.0);
        println!("{line}");
        if took > most {
            self.slow.push(line);
        }
    }

    fn types(&mut self, what: &str, mut letter: impl FnMut(&mut Rig, &str)) {
        let mut all: Vec<Duration> = Vec::new();
        for own in ["a", "b", " ", "c", "d", ".", " ", "E", "f", "g"] {
            let start = Instant::now();
            letter(&mut self.rig, own);
            all.push(start.elapsed());
        }
        all.sort();
        let (middle, most) = (all[all.len() / 2], all[all.len() - 1]);
        let line = format!("{middle:>9.1?} middle, {most:.1?} most: a letter {what}");
        println!("{line}");
        if middle > TYPED {
            self.slow.push(line);
        }
    }
}

#[test]
#[ignore = "measures with a book of 220,000 words"]
fn a_large_book_stays_quick() {
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().join("large");
    let book = large(CHAPTERS, PAGES);
    println!("{} words, {} turns", book.words(), book.pieces.len());
    drop(Store::create(&folder, &book).unwrap());
    let mut watch = Watch {
        rig: Rig::new(),
        slow: Vec::new(),
    };
    let first = book.chapters[0].id;
    let middle = Place {
        sheet: 5,
        at: 60_000,
    };
    watch.time("open the book", OTHER, |rig| {
        rig.follow(Command::Open(folder.clone()));
    });
    watch.time("settle after opening", OTHER, Rig::settle);
    watch.time("go to the middle", OTHER, |rig| {
        rig.project().page.go(middle);
        rig.tell(Message::Nothing);
    });
    watch.types("on the page", |rig, own| rig.act(Act::Put(own.into())));
    watch.time("a tick", TYPED, |rig| {
        rig.tell(Message::Tick(Instant::now()))
    });
    watch.time("save and settle", OTHER, Rig::settle);
    watch.time("20 steps of the wheel", TYPED * 10, |rig| {
        (0..20).for_each(|_| rig.act(Act::Wheel(-120.0)));
    });
    watch.time("the bar to the end", TYPED * 2, |rig| {
        rig.act(Act::Bar(0.95))
    });
    watch.time("undo", TYPED * 2, |rig| rig.follow(Command::Undo));
    watch.time("redo", TYPED * 2, |rig| rig.follow(Command::Redo));
    for section in Section::ALL {
        watch.time(&format!("section {}", section.name()), TYPED * 2, |rig| {
            rig.tell(Message::Section(section));
        });
        watch.types("with this section open", |rig, own| {
            rig.act(Act::Put(own.into()));
        });
    }
    for section in [Section::Chapters, Section::Characters, Section::Events] {
        rig_board(&mut watch, section);
    }
    watch.time("open a card", TYPED * 2, |rig| {
        rig.tell(Message::Board(false));
        rig.tell(Message::Section(Section::Characters));
        rig.tell(Message::Choose(Chosen::Card("Bardan".into())));
    });
    watch.types("in a card", |rig, own| {
        let action =
            text_editor::Action::Edit(text_editor::Edit::Insert(own.chars().next().unwrap()));
        rig.tell(Message::Field(Key::Card(Field::Look), action));
    });
    watch.types("in the name of a card", |rig, own| {
        let action =
            text_editor::Action::Edit(text_editor::Edit::Insert(own.chars().next().unwrap()));
        rig.tell(Message::Field(Key::Name, action));
    });
    watch.time("settle", OTHER, Rig::settle);
    watch.time("open the search", TYPED * 2, |rig| {
        rig.follow(Command::Seek)
    });
    let mut words = String::new();
    watch.types("in the search", |rig, own| {
        words.push_str(own);
        rig.tell(Message::Type(Line::Seek, words.clone()));
    });
    watch.time("search for a word", TYPED * 2, |rig| {
        rig.tell(Message::Type(Line::Seek, "lamp".into()));
    });
    watch.time("close the search", TYPED * 2, |rig| {
        rig.tell(Message::Close)
    });
    watch.time("find all \u{201c}the\u{201d}", OTHER, |rig| {
        rig.find_all("the", "der");
    });
    watch.types("with the list of hits open", |rig, own| {
        rig.act(Act::Put(own.into()));
    });
    watch.time("replace all", OTHER, |rig| {
        rig.follow(Command::Replace(true))
    });
    watch.time("undo it", OTHER, |rig| rig.follow(Command::Undo));
    watch.time("settle", OTHER, Rig::settle);
    watch.time("leave the list", TYPED * 2, |rig| rig.tell(Message::Escape));
    watch.time("open the role play", TYPED * 2, |rig| {
        rig.app.settings.is_play = true;
        rig.tell(own(Own::Tab(Tab::Story)));
    });
    watch.types("on the page beside the role play", |rig, own| {
        rig.act(Act::Put(own.into()));
    });
    watch.types("in the field of the role play", |rig, letter| {
        let letter = letter.chars().next().unwrap();
        let action = text_editor::Action::Edit(text_editor::Edit::Insert(letter));
        rig.tell(own(Own::Draft(action)));
    });
    watch.time("open the side chat", TYPED * 2, |rig| {
        rig.tell(own(Own::Tab(Tab::Talk)));
    });
    let pad = book.pads[0].id;
    watch.time("open a pad", TYPED * 2, |rig| {
        rig.follow(Command::OpenPad(pad))
    });
    watch.types("on a pad", |rig, own| rig.act(Act::Put(own.into())));
    watch.time("close the pad", TYPED * 2, |rig| {
        rig.follow(Command::ClosePad(pad))
    });
    watch.time("a new chapter", TYPED * 3, |rig| {
        rig.follow(Command::NewChapter)
    });
    watch.time("move a chapter", TYPED * 3, |rig| {
        rig.follow(Command::MoveChapter(first, true));
    });
    watch.time("settle", OTHER, Rig::settle);
    watch.time("open the export", OTHER * 3, Rig::open_press);
    for (kind, name) in [
        (FileKind::Epub, "a.epub"),
        (FileKind::Word, "a.docx"),
        (FileKind::Print, "a.pdf"),
    ] {
        let path = home.path().join(name);
        watch.time(&format!("write {name}"), OTHER * 3, |rig| {
            rig.pick(|choice| choice.format = kind);
            rig.write_file(path);
            rig.pressed();
        });
    }
    watch.time("close the book", OTHER, |rig| rig.app.end());
    assert!(watch.slow.is_empty(), "{:#?}", watch.slow);
}

fn rig_board(watch: &mut Watch, section: Section) {
    watch.time(&format!("board of {}", section.name()), TYPED * 2, |rig| {
        rig.tell(Message::Section(section));
        rig.tell(Message::Board(true));
    });
    watch.time("nothing on this board", TYPED, |rig| {
        rig.tell(Message::Nothing)
    });
}

#[test]
#[ignore = "measures with a book of 220,000 words"]
fn a_chapter_without_paragraphs_stays_quick() {
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().join("large");
    let mut book = large(CHAPTERS, PAGES);
    let ids: Vec<u32> = book.chapters.iter().map(|own| own.id).collect();
    for (place, id) in ids.into_iter().enumerate() {
        let text = book.text(id);
        book.rewrite(id, "x");
        let text = match place {
            0 => text.replace("\n\n", " "),
            1 => text.replace("\n\n", "\n"),
            _ => text,
        };
        book.rewrite(id, &text);
    }
    println!("{} words, {} turns", book.words(), book.pieces.len());
    drop(Store::create(&folder, &book).unwrap());
    let mut watch = Watch {
        rig: Rig::new(),
        slow: Vec::new(),
    };
    watch.time("open the book", OTHER, |rig| {
        rig.follow(Command::Open(folder.clone()));
    });
    for (sheet, what) in ["one paragraph", "lines without gaps", "paragraphs"]
        .iter()
        .enumerate()
    {
        watch.time(&format!("go to {what}"), OTHER, |rig| {
            rig.project().page.go(Place { sheet, at: 60_000 });
            rig.tell(Message::Nothing);
        });
        watch.types(&format!("in {what}"), |rig, own| {
            rig.act(Act::Put(own.into()));
        });
        watch.time("20 steps of the wheel", TYPED * 10, |rig| {
            (0..20).for_each(|_| rig.act(Act::Wheel(-120.0)));
        });
        watch.time("save and settle", OTHER, Rig::settle);
    }
    watch.time("close the book", OTHER, |rig| rig.app.end());
    assert!(watch.slow.is_empty(), "{:#?}", watch.slow);
}
