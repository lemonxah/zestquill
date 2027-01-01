use super::disk::write_whole;
use super::lay::render;
use super::read::built;
use super::store::{Outside, folder_for};
use super::*;
use crate::book::{Book, By};
use crate::cast::{Card, Owner, Relation};
use crate::notes::{Kind, Note, State};
use crate::{Ask, Desk, Right, Stand};
use std::path::Path;

fn full() -> Book {
    let mut book = crate::samples::book();
    (book.title, book.author) = ("The Cellar".into(), "A. Writer".into());
    book.set_title(book.now, "The Inn: a \"beginning\"");
    book.rewrite(
        book.now,
        "Jem opens the door.\n\n***\n\nIt *rains*.\nStill. \u{201e}Ja\u{201c}\n",
    );
    (book.way.mode, book.way.is_script) = (crate::Mode::Help, true);
    book.add(By::Mate, "Mara looks up.", vec!["quietly".into()]);
    let place = book.pieces.len() - 1;
    let piece = book.piece_mut(place).unwrap();
    piece.add_take("Mara does not look up.");
    piece.happened = "Mara sees Jem.".into();
    let id = book.new_chapter("");
    book.rewrite(id, "\n\nLater.\n\n\n");
    let first = book.chapters[0].id;
    book.sum_up(first, 1, "Jem came in.");
    let card = book.stage.card_mut("Mara").unwrap();
    card.page = "# Mara\n\nShe keeps the *inn*.\n\n+++\n".into();
    card.relations.push(Relation {
        to: "Jem".into(),
        text: "does not trust her".into(),
        ..Relation::default()
    });
    book.stage.add(Card::new("Mar\u{e1}", Owner::Shared));
    for (kind, name) in [
        (Kind::Magic, "Salt"),
        (Kind::Place, "Salt"),
        (Kind::Minor, "The fair"),
        (Kind::Main, "Who gets the inn?"),
        (Kind::Own, ""),
        (Kind::Research, "ideas"),
    ] {
        let mut note = Note::new(kind, name, "It holds. = \"quoted\"");
        note.page = format!("{name}\n\nmore");
        note.when = "autumn".into();
        note.extra.push(("Limits".into(), "not in rain".into()));
        note.state = State::Turned;
        book.note(note);
    }
    let point = book.add_point(None, "Jem comes").unwrap();
    book.add_under(point, "without money");
    book.point_mut(point).unwrap().stand = Stand::Planned;
    book.think("A lamp that remembers {#3}");
    book.idea.idea = "Two people and one cellar.\nA second line".into();
    book.remark(first, 4, 9, "why now?");
    book.genre.main = "horror".into();
    book.genre.set_guide("horror", "Keep the lamp on.");
    let chat = book.new_chat("Planning: the start");
    book.say(
        chat,
        By::Writer,
        "### Writer 9\n\\### Partner 3\n\nWhat now?",
    );
    let answer = book.say(chat, By::Mate, "The bell rings.").unwrap();
    let answer = book.leaf_mut(Desk::Chat(chat), answer).unwrap();
    answer.add_take("It rains.");
    answer.is_read = true;
    book.set_draft(Desk::Chat(chat), "And then");
    book.set_draft(Desk::Story, "Jem");
    book.matter.dedication = "For *you*\n\nand you".into();
    book.sections.push("Recipes".into());
    book.checked()
}

fn padded() -> Book {
    let mut book = full();
    let first = book.chapters[0].id;
    let pin = book.pin(first, 0, false);
    let pad = book.new_pad(pin, 7).unwrap();
    let pad = book.pad_mut(pad).unwrap();
    (pad.name, pad.is_used) = ("The: road \"north\"".into(), true);
    pad.text = "\n\nIt *snows*.\n\n+++\n\nNobody comes.\n".into();
    book.new_pad(None, 8).unwrap();
    book.spelling.add("Aldmoor");
    book.spelling.pass("to edric then");
    book.cleared.add(Right {
        quote: "her black hair".into(),
        fact: "Mara has a grey braid.".into(),
        card: "Mara".into(),
        ..Right::default()
    });
    let ask = Ask::from_pad(&book, book.pads[0].id).unwrap();
    let ids: Vec<u32> = book.chats[0].pieces.iter().map(|own| own.id).collect();
    book.keep_ask(ids[0], &ask);
    book.keep_ask(ids[1], &Ask::end_of(first));
    let pad = book.take_passage(first, &(0..0), 9).unwrap();
    book.pad_mut(pad).unwrap().text = "It rains.".into();
    book.checked()
}

fn text(folder: &Path, path: &str) -> String {
    std::fs::read_to_string(folder.join(path)).unwrap()
}

fn assert_same(one: &Book, two: &Book) {
    let (one, two) = (format!("{one:#?}"), format!("{two:#?}"));
    let other = one.lines().zip(two.lines()).find(|(one, two)| one != two);
    let place = one
        .lines()
        .zip(two.lines())
        .take_while(|(one, two)| one == two)
        .count();
    let before = one
        .lines()
        .skip(place.saturating_sub(12))
        .take(12)
        .collect::<Vec<_>>();
    assert!(other.is_none(), "{} != {:?}", before.join("\n"), other);
    assert_eq!(one.len(), two.len());
}

fn chapter(book: &Book, place: usize) -> String {
    book.text(book.chapters[place].id)
}

#[test]
fn a_book_becomes_files_and_comes_back_the_same() {
    let mut book = padded();
    book.way.guests = crate::Guests::Seldom;
    let files = render(&book, "The Cellar.quill");
    for path in [
        "chapters/01-the-inn-a-beginning.md",
        "chapters/02-chapter.md",
        "characters/mara.md",
        "characters/mar\u{e1}.md",
        "world/salt.md",
        "world/salt-2.md",
        "events/the-fair.md",
        "lines/who-gets-the-inn.md",
        "notes/ideas-2.md",
        "notes/ideas.md",
        "outline.md",
        "idea.md",
        "genres/horror.md",
        "pads/the-road-north.md",
        "pads/pad-1.md",
    ] {
        assert!(files.contains_key(path), "{path} {:?}", files.keys());
    }
    let back = built(&files, "The Cellar.quill").unwrap();
    assert_eq!((back.damages, back.changed), (Vec::new(), Vec::new()));
    assert_same(&back.book, &book);
}

#[test]
fn the_places_in_a_lore_text_are_kept() {
    let mut book = full();
    let page = book.note(Note {
        page: "Mara runs the inn.".into(),
        ..Note::new(Kind::Research, "Lore", "")
    });
    let mara = crate::links::Entry::Card("Mara".into());
    book.add_origin(&mara, page, 0, "Mara runs the inn.");
    let mut files = render(&book, "The Cellar.quill");
    let path = "notes/sources.json";
    let back = built(&files, "The Cellar.quill").unwrap().book;
    assert_same(&back, &book);
    let own = String::from_utf8(files[path].clone()).unwrap();
    let later = own.replacen("\"page\"", "\"mark\": \"later\", \"page\"", 1);
    files.insert(path.into(), later.into_bytes());
    let back = built(&files, "The Cellar.quill").unwrap().book;
    let again = render(&back, "The Cellar.quill");
    assert!(String::from_utf8_lossy(&again[path]).contains("later"));
    files.insert(path.into(), b"[broken".to_vec());
    assert!(
        !built(&files, "The Cellar.quill")
            .unwrap()
            .damages
            .is_empty()
    );
}

#[test]
fn a_project_is_saved_opened_and_saved_without_a_change() {
    let home = tempfile::tempdir().unwrap();
    let folder = folder_for(home.path(), "The: Cellar/..");
    let mut book = full();
    let mut store = Store::create(&folder, &book).unwrap();
    assert_eq!(folder.file_name().unwrap(), "The Cellar ..");
    assert_eq!(store.save(&book).unwrap().count, 0);
    let id = book.chapters[1].id;
    book.rewrite(id, "Later it was dark.");
    assert_eq!(store.save(&book).unwrap().count, 3);
    book.set_title(id, "Dark");
    store.save(&book).unwrap();
    assert!(!folder.join("chapters/02-chapter.md").exists());
    assert!(text(&folder, "chapters/02-dark.md").ends_with("+++\n\nLater it was dark.\n"));
    assert!(matches!(Store::open(&folder), Err(Trouble::InUse)));
    drop(store);
    let head = folder.join("The Cellar ...quill");
    let opened = Store::open(&head).unwrap();
    assert_same(&opened.book, &book);
    assert!(opened.damages.is_empty());
    let modes = std::os::unix::fs::PermissionsExt::mode(&head.metadata().unwrap().permissions());
    assert_eq!(modes & 0o777, 0o600);
}

#[test]
fn a_change_from_outside_is_asked_about_and_no_side_is_lost() {
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().join("a");
    let mut book = full();
    let mut store = Store::create(&folder, &book).unwrap();
    let path = "chapters/02-chapter.md";
    let theirs = text(&folder, path).replace("Later.", "Much later.");
    std::fs::write(folder.join(path), &theirs).unwrap();
    let found = store.look();
    assert_eq!((found.len(), found[0].path.as_str()), (1, path));
    assert!(store.look().is_empty());
    let id = book.chapters[1].id;
    book.rewrite(id, "Our text.");
    store.save(&book).unwrap();
    assert_eq!(text(&folder, path), theirs);
    let taken = store.take(&book, &found[0]).unwrap();
    assert!(chapter(&taken, 1).contains("Much later."));
    store.save(&taken).unwrap();
    let aside = || -> Vec<String> {
        let entries = std::fs::read_dir(folder.join("versions/aside")).unwrap();
        entries
            .map(|entry| std::fs::read_to_string(entry.unwrap().path()).unwrap())
            .collect()
    };
    assert!(aside().iter().any(|text| text.contains("Our text.")));
    std::fs::write(folder.join(path), theirs.replace("Much", "Never")).unwrap();
    let saved = store.save(&book).unwrap();
    assert_eq!(saved.outside.len(), 1);
    std::thread::sleep(std::time::Duration::from_millis(1100));
    store.keep(&saved.outside[0]).unwrap();
    store.save(&book).unwrap();
    assert!(text(&folder, path).contains("Our text."));
    assert!(aside().iter().any(|text| text.contains("Never later.")));
}

#[test]
fn a_change_while_the_program_was_closed_is_found() {
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().join("a");
    let book = full();
    drop(Store::create(&folder, &book).unwrap());
    let path = "chapters/01-the-inn-a-beginning.md";
    let new = text(&folder, path).replace("Jem opens", "Jem slowly opens");
    std::fs::write(folder.join(path), new).unwrap();
    std::fs::write(folder.join("characters/anna-lee.md"), "Tall.\n\nLoud.\n").unwrap();
    std::fs::write(folder.join("chapters/09-the-end.md"), "It ends.\n").unwrap();
    std::fs::write(folder.join("world/the-well.md"), "Deep.\n").unwrap();
    let opened = Store::open(&folder).unwrap();
    assert!(opened.damages.is_empty(), "{:?}", opened.damages);
    assert!(chapter(&opened.book, 0).starts_with("Jem slowly opens"));
    assert_eq!(opened.changed, [(book.chapters[0].id, chapter(&book, 0))]);
    assert_eq!(opened.book.pieces.last().unwrap().by, By::Writer);
    let card = opened.book.stage.card("Anna lee").unwrap();
    assert_eq!(card.page, "Tall.\n\nLoud.");
    assert_eq!(opened.book.chapters[2].title, "The end");
    let note = opened
        .book
        .notes
        .iter()
        .find(|note| note.name == "The well")
        .unwrap();
    assert_eq!((note.kind, note.page.as_str()), (Kind::Thing, "Deep."));
}

#[test]
fn damaged_files_are_named_and_never_overwritten() {
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().join("a");
    let book = full();
    drop(Store::create(&folder, &book).unwrap());
    let long = std::fs::metadata(folder.join("chapters/02-chapter.md"))
        .unwrap()
        .len();
    std::fs::write(
        folder.join("chapters/02-chapter.md"),
        vec![0; long as usize],
    )
    .unwrap();
    std::fs::write(
        folder.join("characters/mara.md"),
        "+++\nname = = 3\n+++\n\nkept text\n",
    )
    .unwrap();
    std::fs::write(folder.join("a.quill"), "title = [[[").unwrap();
    std::fs::write(folder.join("outline.md"), [0xff, 0xfe, 0x00, 0x41]).unwrap();
    let opened = Store::open(&folder).unwrap();
    let paths: Vec<&str> = opened.damages.iter().map(|own| own.path.as_str()).collect();
    for path in [
        "a.quill",
        "characters/mara.md",
        "outline.md",
        "chapters/02-chapter.md",
    ] {
        assert!(paths.contains(&path), "{path} {paths:?}");
    }
    let (mut store, mut read) = (opened.store, opened.book);
    assert_eq!((read.title.as_str(), read.chapters.len()), ("a", 1));
    assert_eq!(chapter(&read, 0), chapter(&book, 0));
    assert!(read.stage.card("Tobin").is_some() && read.stage.cast.len() == 3);
    read.stage.add(Card::new("Mara", Owner::Shared));
    store.save(&read).unwrap();
    let names = std::fs::read_dir(folder.join("characters")).unwrap();
    let names: Vec<String> = names
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    let old = names
        .iter()
        .find(|name| name.starts_with("mara.md.damaged-"))
        .unwrap();
    assert!(text(&folder, &format!("characters/{old}")).contains("kept text"));
    assert!(text(&folder, "a.quill").contains("title = \"a\""));
    let bytes = std::fs::read(folder.join("chapters/02-chapter.md")).unwrap();
    assert_eq!(bytes.len() as u64, long);
}

#[test]
fn an_emptied_or_missing_chapter_comes_back_from_its_copy() {
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().join("a");
    let book = full();
    drop(Store::create(&folder, &book).unwrap());
    std::fs::write(folder.join("chapters/01-the-inn-a-beginning.md"), "").unwrap();
    std::fs::remove_file(folder.join("chapters/02-chapter.md")).unwrap();
    let opened = Store::open(&folder).unwrap();
    assert_eq!(opened.damages.len(), 2, "{:?}", opened.damages);
    assert_eq!(chapter(&opened.book, 0), chapter(&book, 0));
    assert_eq!(chapter(&opened.book, 1), chapter(&book, 1));
    let mut store = opened.store;
    store.save(&opened.book).unwrap();
    drop(store);
    assert!(Store::open(&folder).unwrap().damages.is_empty());
}

#[test]
fn an_old_version_is_brought_back_and_the_new_one_kept() {
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().join("a");
    let mut book = full();
    let first = book.new_pad(None, 5).unwrap();
    book.pad_mut(first).unwrap().text = "Before the flood.".into();
    let mut store = Store::create(&folder, &book).unwrap();
    store.version(&book, "Before a deletion").unwrap();
    let mut new = book.clone();
    new.remove_chapter(new.chapters[0].id);
    store.save(&new).unwrap();
    let versions = store.versions();
    assert_eq!(versions.len(), 2);
    let old = versions
        .iter()
        .find(|own| own.name.ends_with("before-a-deletion"))
        .unwrap();
    let back = store.restore(&new, old).unwrap();
    assert_same(&back, &book);
    assert_eq!(store.versions().len(), 3);
    new.title = "Another name".into();
    new.spelling.add("Brannoch");
    new.pads[0].text = "Written after that.".into();
    let pad = new.new_pad(None, 9).unwrap();
    let chat = new.chats[0].id;
    let asked = new.say(chat, By::Writer, "Who has the key?").unwrap();
    let back = store.restore(&new, old).unwrap();
    assert_eq!(chapter(&back, 0), chapter(&book, 0));
    assert_eq!((&back.pads, &back.chats), (&new.pads, &new.chats));
    assert_eq!((&back.title, &back.spelling), (&new.title, &new.spelling));
    assert!(back.pad(pad).is_some() && back.next >= asked);
    new.pads.clear();
    let back = store.restore(&new, old).unwrap();
    assert_eq!(back.pads, book.pads);
    std::fs::write(folder.join("versions/2020-01-01.zip"), "no zip").unwrap();
    let bad = store
        .versions()
        .into_iter()
        .find(|own| own.name == "2020-01-01")
        .unwrap();
    assert!(store.restore(&new, &bad).is_err());
    let target = home.path().join("a.zip");
    assert!(pack(&folder, &target).unwrap() > 15 && target.exists());
}

#[test]
fn a_sudden_end_while_writing_leaves_the_old_file() {
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().join("a");
    let book = full();
    drop(Store::create(&folder, &book).unwrap());
    let path = "chapters/.01-the-inn-a-beginning.md.new";
    std::fs::write(folder.join(path), "+++\nid = 1\n").unwrap();
    std::fs::write(folder.join(".a.quill.new"), "tit").unwrap();
    let opened = Store::open(&folder).unwrap();
    assert_same(&opened.book, &book);
    assert!(opened.damages.is_empty());
    let mut store = opened.store;
    let mut book = opened.book;
    let id = book.chapters[0].id;
    book.rewrite(id, "New.");
    store.save(&book).unwrap();
    assert!(!folder.join(path).exists());
}

#[test]
fn foreign_files_never_do_harm() {
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().join("a");
    assert!(matches!(Store::open(&folder), Err(Trouble::Missing(_))));
    std::fs::create_dir(&folder).unwrap();
    std::fs::write(folder.join("readme.md"), "x").unwrap();
    assert!(matches!(Store::open(&folder), Err(Trouble::NotOurs(_))));
    std::fs::write(folder.join("a.quill"), "format = 99").unwrap();
    assert!(matches!(Store::open(&folder), Err(Trouble::Newer)));
    std::fs::write(folder.join("a.quill"), "").unwrap();
    std::os::unix::fs::symlink("/etc/passwd", folder.join("outline.md")).unwrap();
    write_whole(&folder.join("chapters/x.md"), &vec![b'a'; 17 * 1024 * 1024]).unwrap();
    write_whole(
        &folder.join("chats/state.json"),
        "[".repeat(200_000).as_bytes(),
    )
    .unwrap();
    let deep = format!("title = {}1{}", "[".repeat(5000), "]".repeat(5000));
    write_whole(
        &folder.join("world/deep.md"),
        format!("+++\n{deep}\n+++\n").as_bytes(),
    )
    .unwrap();
    let opened = Store::open(&folder).unwrap();
    assert!(opened.book.points.is_empty() && opened.book.chapters.is_empty());
    assert_eq!(opened.damages.len(), 3, "{:?}", opened.damages);
    let outside = Outside {
        path: "world/deep.md".into(),
        bytes: b"+++\nx = =\n+++\n".to_vec(),
    };
    let mut store = opened.store;
    assert!(store.take(&opened.book, &outside).is_err());
    let mut book = opened.book;
    book.new_chapter("One");
    write_whole(&folder.join("characters/list.json"), b"[]").unwrap();
    store.save(&book).unwrap();
    assert_eq!(text(&folder, "readme.md"), "x");
    assert_eq!(text(&folder, "characters/list.json"), "[]");
}

#[test]
fn a_save_that_was_cut_off_is_finished_when_the_book_is_opened() {
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().join("a");
    let mut book = Book::new("a");
    let ids = ["First text.", "Second text.", "Third text."].map(|text| {
        let id = book.new_chapter("");
        book.rewrite(id, text);
        id
    });
    let store = Store::create(&folder, &book).unwrap();
    book.move_chapter(ids[2], false);
    book.remove_chapter(ids[0]);
    book.stage
        .add(crate::cast::Card::new("Jem", crate::cast::Owner::Shared));
    let files = super::lay::render(&book, "a.quill");
    super::plan::put(&folder, &files).unwrap();
    let half = "chapters/01-chapter.md";
    write_whole(&folder.join(half), &files[half]).unwrap();
    drop(store);
    let opened = Store::open(&folder).unwrap();
    assert!(opened.damages.is_empty() && opened.changed.is_empty());
    assert_eq!(opened.book.chapters.len(), 2);
    let texts = [chapter(&opened.book, 0), chapter(&opened.book, 1)];
    assert_eq!(texts, ["Third text.", "Second text."]);
    assert_eq!(opened.book.stage.cast.len(), 1);
    assert!(!folder.join("cache/saving.zip").exists());
    write_whole(&folder.join("cache/saving.zip"), b"PK broken").unwrap();
    drop(opened);
    assert_eq!(Store::open(&folder).unwrap().book.chapters.len(), 2);
}

#[test]
fn a_book_of_a_hundred_thousand_words_is_saved_quickly() {
    let home = tempfile::tempdir().unwrap();
    let mut book = Book::new("a");
    book.title = "a".into();
    let page = "Jem goes on through the rain and looks for the door again. ".repeat(40);
    let text = [page.trim(); 7].join("\n\n");
    for count in 0..34 {
        let id = book.new_chapter(&format!("Part {count}"));
        book.rewrite(id, &text);
    }
    assert!(book.words() > 100_000);
    let folder = home.path().join("a");
    let mut store = Store::create(&folder, &book).unwrap();
    let id = book.chapters[3].id;
    book.rewrite(id, &format!("{text} More."));
    let start = std::time::Instant::now();
    assert_eq!(store.save(&book).unwrap().count, 3);
    let saved = start.elapsed();
    drop(store);
    let start = std::time::Instant::now();
    assert_same(&Store::open(&folder).unwrap().book, &book);
    println!("saved in {saved:?}, opened in {:?}", start.elapsed());
}

#[test]
fn nothing_typed_is_cut_or_dropped() {
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().join("a");
    let mut book = Book::new("a");
    book.title = "a".into();
    let long = "Jem goes on. ".repeat(20_000);
    for count in 0..700 {
        let id = book.new_chapter(&format!("Part {count}"));
        book.rewrite(id, "One.");
    }
    let first = book.chapters[0].id;
    book.rewrite(first, long.trim());
    for count in 0..300 {
        let mut card = Card::new(&format!("Person number {count}"), Owner::Shared);
        (card.is_kept, card.is_here) = (true, false);
        book.stage.add(card);
        let mut note = Note::new(Kind::Place, &format!("Place {count}"), "");
        note.is_own = true;
        book.note(note);
    }
    let card = &mut book.stage.cast[7];
    card.set(
        crate::Field::History,
        &format!("First line.\n\nSecond line. {}", &long[..9000]),
    );
    card.page = long.trim().into();
    let id = book.note(Note::new(Kind::Research, "Prices", ""));
    let note = book.notes.iter_mut().find(|note| note.id == id).unwrap();
    note.page = "Only a page.".into();
    drop(Store::create(&folder, &book).unwrap());
    let opened = Store::open(&folder).unwrap();
    assert!(opened.damages.is_empty(), "{:?}", opened.damages);
    assert_same(&opened.book, &book);
}

fn stored(set: &str, name: &str) -> (tempfile::TempDir, Opened) {
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let home = tempfile::tempdir().unwrap();
    let own = home.path().join(name);
    let mut waiting = vec![(tests.join(set).join(name), own.clone())];
    while let Some((from, to)) = waiting.pop() {
        std::fs::create_dir_all(&to).unwrap();
        for entry in std::fs::read_dir(from).unwrap() {
            let (path, name) = entry.map(|own| (own.path(), own.file_name())).unwrap();
            if path.is_dir() {
                waiting.push((path, to.join(name)));
            } else {
                std::fs::copy(path, to.join(name)).unwrap();
            }
        }
    }
    let opened = Store::open(&own.join(format!("{name}.quill"))).unwrap();
    assert!(opened.damages.is_empty(), "{:?}", opened.damages);
    assert!(opened.changed.is_empty());
    (home, opened)
}

#[test]
fn a_project_of_the_first_version_opens() {
    let (_home, opened) = stored("format-1", "The Cellar");
    assert_same(&opened.book, &full());
}

#[test]
fn a_role_play_of_the_first_version_opens() {
    let (_home, opened) = stored("format-1-play", "The Ford");
    let book = opened.book;
    let chapter = &book.chapters[0];
    assert_eq!(chapter.title, "The Knock");
    assert!(chapter.is_proposed && chapter.sums[0].until == 2);
    let answer = &book.pieces[2];
    assert_eq!((answer.by, answer.take), (By::Mate, 0));
    assert_eq!(answer.takes[1], "The door stays shut.");
    assert_eq!(answer.happened, "Mara opens the door");
    assert_eq!(answer.here, ["Jem", "Mara"]);
    assert!(answer.is_checked && answer.is_taken && answer.is_heard);
    assert_eq!(book.pieces[0].mood, "calm");
    assert_eq!(book.pieces[1].wishes, ["keep it short"]);
    assert!(book.pieces[3].is_out);
    assert_eq!(book.pieces[4].speakers, ["Mara"]);
    assert!(!book.text(chapter.id).contains("The dog laughs."));
    assert_eq!(book.draft, "Jem puts the coins");
    assert_eq!(book.stage.place, "The inn at the ford");
    assert!(book.stage.cast[0].is_filled && book.stage.cast[1].is_here);
}

#[test]
fn scratch_pads_of_the_first_version_with_them_open() {
    let (_home, opened) = stored("format-1-pads", "The Road");
    let [first, second] = opened.book.pads.as_slice() else {
        panic!("{:?}", opened.book.pads);
    };
    let own = (first.name.as_str(), first.text.as_str(), first.is_used);
    assert_eq!(own, ("The dog", "A *dog* barks.\n\nTwice.", true));
    let pin = first.pin.as_ref().unwrap();
    assert_eq!((pin.words.as_str(), pin.is_after), ("Jem walks.", false));
    assert_eq!(opened.book.spot(pin), Some(11));
    assert!(second.pin.is_none() && second.is_empty() && !first.is_moved);
}

#[test]
fn the_words_of_a_book_of_the_first_version_with_them_open() {
    let (_home, opened) = stored("format-1-spelling", "The Mill");
    let own = opened.book.spelling;
    assert_eq!(
        (own.words, own.passed),
        (vec!["Aldmoor".into()], vec!["to edric then".into()])
    );
}

#[test]
fn what_is_no_mistake_in_the_first_version_with_it_opens() {
    let (_home, opened) = stored("format-1-checked", "The Mill");
    let own = Right {
        quote: "The road to Aldmoor was dry".into(),
        chapter: Some(1),
        ..Right::default()
    };
    assert_eq!(opened.book.cleared.right, [own]);
}

#[test]
fn the_places_of_the_questions_of_the_first_version_with_them_open() {
    let (_home, opened) = stored("format-1-asked", "The Mill");
    let book = opened.book;
    let asks: Vec<Ask> = book.chats[0]
        .pieces
        .iter()
        .map(|own| book.ask_of(own))
        .collect();
    assert!(asks.iter().all(|ask| ask.chapter == 1));
    assert_eq!(
        [asks[0].pad, asks[1].pad, asks[2].pad],
        [Some(9), Some(9), None]
    );
    let then = book.up_to(asks[0].pin.as_ref().unwrap()).unwrap();
    assert_eq!(then.text(1), "The road to Aldmoor was dry.\n\nJem walks.");
}

#[test]
fn the_passages_on_pads_of_the_first_version_with_them_open() {
    let (_home, opened) = stored("format-1-taken", "The Mill");
    let mut book = opened.book;
    assert_eq!(book.passage_now(7).as_deref(), Some("Jem walks."));
    assert!(!book.is_passage_changed(7) && book.is_passage_changed(8));
    assert_eq!(
        book.passage_now(8).as_deref(),
        Some("It rains.\n\nAll day.")
    );
    book.put_back(7).unwrap();
    let text = "The road to Aldmoor was dry.\n\nJem runs.\n\nIt rains.\n\nAll day.";
    assert_eq!(book.text(1), text);
}

#[test]
fn what_a_later_version_wrote_stays() {
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().join("a");
    drop(Store::create(&folder, &padded()).unwrap());
    let changes = [
        (
            "a.quill",
            "key = \"test\"",
            "key = \"test\"\nmood = [\"later 1\"]",
        ),
        (
            "a.quill",
            "mode = \"help\"",
            "mode = \"later 2\"\ncolour = \"later 3\"",
        ),
        (
            "a.quill",
            "[[chapters]]\nid = 1\n",
            "[[chapters]]\nid = 1\npart = \"later 4\"\n",
        ),
        (
            "chapters/01-the-inn-a-beginning.md",
            "id = 1",
            "id = 1\nplace = \"later 5\"",
        ),
        (
            "characters/mara.md",
            "age = 30",
            "age = 30\nsign = \"later 6\"",
        ),
        (
            "characters/mara.md",
            "to = \"Jem\"",
            "to = \"Jem\"\nsince = \"later 7\"",
        ),
        (
            "world/salt.md",
            "kind = \"magic\"",
            "kind = \"later 8\"\n[taste]\nof = \"later 9\"",
        ),
        ("idea.md", "+++\n", "+++\nwhy = \"later 10\"\n"),
        ("outline.md", "{#12", "{#12 later:11"),
        ("notes/ideas.md", "{#14", "{#14 later:12"),
        (
            "notes/remarks.json",
            "\"quote\"",
            "\"shade\": {\"a\": \"later 13\"},\n\"quote\"",
        ),
        (
            "chats/state.json",
            "\"next\"",
            "\"rest\": \"later 14\",\n\"next\"",
        ),
        (
            "chats/chapter-1.json",
            "\"sums\"",
            "\"own\": [1, \"later 15\"],\n\"sums\"",
        ),
        (
            "chats/chapter-1.json",
            "\"by\": \"writer\"",
            "\"by\": \"writer\", \"at\": \"later 16\"",
        ),
        (
            "chats/chapter-1.json",
            "\"until\"",
            "\"of\": \"later 17\",\n\"until\"",
        ),
        (
            "chats/016-planning-the-start.md",
            "id = 16",
            "id = 16\nabout = \"later 18\"",
        ),
        (
            "chats/016-planning-the-start.md",
            "id = 18",
            "id = 18\nmark = \"later 19\"",
        ),
        (
            "pads/the-road-north.md",
            "changed = 7",
            "changed = 7\nplan = \"later 20\"",
        ),
        (
            "pads/the-road-north.md",
            "is_after = false",
            "is_after = false\nside = \"later 21\"",
        ),
        (
            "spelling.json",
            "\"words\"",
            "\"style\": \"later 22\",\n\"words\"",
        ),
        (
            "asked.json",
            "\"questions\"",
            "\"kind\": \"later 23\",\n\"questions\"",
        ),
        ("asked.json", "\"pad\"", "\"part\": \"later 24\",\n\"pad\""),
        (
            "taken.json",
            "\"passages\"",
            "\"kind\": \"later 25\",\n\"passages\"",
        ),
        ("taken.json", "\"pad\"", "\"part\": \"later 26\",\n\"pad\""),
        (
            "checked.json",
            "\"right\"",
            "\"kind\": \"later 27\",\n\"right\"",
        ),
        (
            "checked.json",
            "\"quote\"",
            "\"part\": \"later 28\",\n\"quote\"",
        ),
    ];
    for (path, old, new) in changes {
        let own = text(&folder, path);
        assert!(own.contains(old), "{path} {own}");
        std::fs::write(folder.join(path), own.replacen(old, new, 1)).unwrap();
    }
    std::fs::create_dir_all(folder.join("play")).unwrap();
    std::fs::write(folder.join("play/turns.json"), "later").unwrap();
    std::fs::write(folder.join("more.json"), "later").unwrap();
    let opened = Store::open(&folder).unwrap();
    assert!(opened.changed.is_empty());
    let told: Vec<&str> = opened.damages.iter().map(|own| own.path.as_str()).collect();
    assert_eq!(told, ["a.quill", "world/salt.md"]);
    assert!(opened.damages.iter().all(|own| own.is_kept));
    let (mut store, mut book) = (opened.store, opened.book);
    let first = book.chapters[0].id;
    book.set_title(first, "Another title");
    let whole = format!("{} More.", book.text(first).trim_end());
    book.rewrite(first, &whole);
    book.stage.card_mut("Mara").unwrap().who = "the baker".into();
    book.stage.card_mut("Mara").unwrap().name = "Mary".into();
    let salt = book.notes.iter_mut().find(|own| own.name == "Salt");
    salt.unwrap().text = "Changed.".into();
    book.point_mut(12).unwrap().text = "Changed".into();
    book.title = "Changed".into();
    let saved = store.save(&book).unwrap();
    assert!(saved.outside.is_empty(), "{:?}", saved.outside);
    drop(store);
    let files = render(&Store::open(&folder).unwrap().book, "a.quill");
    let all: String = files
        .values()
        .map(|bytes| String::from_utf8_lossy(bytes))
        .collect();
    for count in 1..=28 {
        let marks = [format!("\"later {count}\""), format!(" later:{count}")];
        assert!(
            marks.iter().any(|mark| all.contains(mark)),
            "later {count} is lost"
        );
    }
    assert_eq!(text(&folder, "play/turns.json"), "later");
    assert_eq!(text(&folder, "more.json"), "later");
    assert!(text(&folder, "characters/mary.md").contains("later 6"));
}

#[test]
fn an_old_plan_of_a_save_that_failed_never_comes_back_over_newer_text() {
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().join("a");
    let mut book = Book::new("a");
    let id = book.new_chapter("One");
    book.rewrite(id, "First text.");
    let mut store = Store::create(&folder, &book).unwrap();
    let old = super::lay::render(&book, "a.quill");
    super::plan::put(&folder, &old).unwrap();
    book.rewrite(id, "Newer text.");
    store.save(&book).unwrap();
    assert!(!folder.join("cache/saving.zip").exists());
    drop(store);
    assert_eq!(Store::open(&folder).unwrap().book.text(id), "Newer text.");
}

#[test]
fn a_text_that_was_also_changed_outside_is_put_aside_at_the_end() {
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().join("a");
    let mut book = Book::new("a");
    let id = book.new_chapter("One");
    book.rewrite(id, "First text.");
    let mut store = Store::create(&folder, &book).unwrap();
    let path = folder.join("chapters/01-one.md");
    let theirs = std::fs::read_to_string(&path).unwrap();
    std::fs::write(&path, theirs.replace("First", "Their")).unwrap();
    book.rewrite(id, "My text.");
    assert_eq!(store.save(&book).unwrap().outside.len(), 1);
    store.save_last(&book).unwrap();
    drop(store);
    assert_eq!(Store::open(&folder).unwrap().book.text(id), "Their text.");
    let aside = std::fs::read_dir(folder.join("versions/aside")).unwrap();
    let texts = aside.map(|file| std::fs::read_to_string(file.unwrap().path()).unwrap());
    assert!(texts.into_iter().any(|text| text.contains("My text.")));
}

#[test]
fn a_folder_that_was_moved_away_is_written_again_as_a_whole() {
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().join("a");
    let mut book = full();
    let mut store = Store::create(&folder, &book).unwrap();
    std::fs::rename(&folder, home.path().join("b")).unwrap();
    let now = book.now;
    book.rewrite(now, "Typed after the folder was moved.");
    store.save(&book).unwrap();
    drop(store);
    let opened = Store::open(&folder).unwrap();
    assert!(opened.damages.is_empty(), "{:?}", opened.damages);
    assert_same(&opened.book, &book);
}
