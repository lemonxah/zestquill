use quill_book::Book;
use quill_book::files::Store;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

const FOLDER: &str = "QUILL_WRITER";
const CHAPTERS: usize = 6;

static TURN: Mutex<()> = Mutex::new(());

fn alone() -> MutexGuard<'static, ()> {
    TURN.lock().unwrap_or_else(PoisonError::into_inner)
}

fn line(round: usize, own: &str) -> String {
    format!("Round {round}. Text of {own}. ").repeat(400)
}

fn round_in(text: &str) -> usize {
    let words = text.strip_prefix("Round ").unwrap();
    words.split('.').next().unwrap().parse().unwrap()
}

fn child(test: &str, folder: &Path) -> Command {
    let mut child = Command::new(std::env::current_exe().unwrap());
    child.args(["--exact", test, "--nocapture", "--test-threads", "1"]);
    child.env(FOLDER, folder).stdin(Stdio::null());
    child.stdout(Stdio::piped()).stderr(Stdio::null());
    child
}

fn made(folder: &Path) {
    let mut book = Book::new("a");
    for place in 0..CHAPTERS {
        let id = book.new_chapter("");
        book.rewrite(id, &line(0, &format!("chapter {place}")));
    }
    drop(Store::create(folder, &book).unwrap());
}

#[test]
fn writes_until_it_is_killed() {
    let Some(folder) = std::env::var_os(FOLDER).map(PathBuf::from) else {
        return;
    };
    let opened = Store::open(&folder).unwrap();
    let (mut store, mut book) = (opened.store, opened.book);
    let first = round_in(&book.text(book.chapters[0].id));
    let mut out = std::io::stdout();
    for round in first + 1..first + 100_000 {
        let ids: Vec<u32> = book.chapters.iter().map(|chapter| chapter.id).collect();
        for id in &ids {
            let text = book.text(*id);
            let own = text
                .split(" of ")
                .nth(1)
                .unwrap()
                .split('.')
                .next()
                .unwrap();
            let new = line(round, own);
            book.rewrite(*id, &new);
        }
        book.move_chapter(ids[round % CHAPTERS], round % 2 == 0);
        if round % 5 == 0 {
            book.set_title(ids[round % CHAPTERS], &format!("Title {round}"));
        }
        store.save(&book).unwrap();
        writeln!(out, "saved {round}").unwrap();
        out.flush().unwrap();
    }
}

fn last_saved(child: &mut Child, pause: Duration) -> Option<usize> {
    let output = child.stdout.take().unwrap();
    let mut lines = BufReader::new(output).lines().map_while(Result::ok);
    let round = |line: String| line.split("saved ").nth(1).and_then(|own| own.parse().ok());
    let first = lines.by_ref().find_map(round);
    std::thread::sleep(pause);
    child.kill().unwrap();
    child.wait().unwrap();
    lines.filter_map(round).last().or(first)
}

#[test]
fn a_kill_while_saving_loses_no_chapter() {
    if std::env::var_os(FOLDER).is_some() {
        return;
    }
    let _turn = alone();
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().join("a");
    made(&folder);
    let mut cut = 0;
    for time in 0..40 {
        let mut writer = child("writes_until_it_is_killed", &folder);
        let mut writer = writer.spawn().unwrap();
        let pause = Duration::from_micros(700 * time);
        let saved = last_saved(&mut writer, pause).expect("nothing saved");
        cut += usize::from(folder.join("cache/saving.zip").exists());
        let opened = Store::open(&folder).unwrap();
        assert!(opened.damages.is_empty(), "{:?}", opened.damages);
        let book = opened.book;
        assert_eq!(book.chapters.len(), CHAPTERS, "time {time}");
        let mut owners = Vec::new();
        let mut rounds = Vec::new();
        for chapter in &book.chapters {
            let text = book.text(chapter.id);
            let round = round_in(&text);
            let own = text
                .split(" of ")
                .nth(1)
                .unwrap()
                .split('.')
                .next()
                .unwrap();
            assert_eq!(text.trim(), line(round, own).trim());
            owners.push(own.to_owned());
            rounds.push(round);
        }
        owners.sort();
        owners.dedup();
        assert_eq!(owners.len(), CHAPTERS, "time {time}");
        rounds.dedup();
        assert_eq!(rounds.len(), 1, "time {time}: {rounds:?}");
        assert!(rounds[0] >= saved, "time {time}: {rounds:?} after {saved}");
    }
    println!("{cut} of 40 were cut off in the middle of saving");
}

#[test]
fn writes_on_a_small_disk() {
    let Some(folder) = std::env::var_os(FOLDER).map(PathBuf::from) else {
        return;
    };
    made(&folder);
    let opened = Store::open(&folder).unwrap();
    let (mut store, mut book) = (opened.store, opened.book);
    let id = book.chapters[0].id;
    let mut known = book.text(id);
    let mut rounds = 1;
    let error = loop {
        let mut seed = rounds as u32;
        let mut letter = |_| {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            char::from(b'a' + (seed >> 16) as u8 % 26)
        };
        let text: String = (0..rounds * 4000).map(&mut letter).collect();
        book.rewrite(id, &text);
        match store.save(&book) {
            Ok(_) => known = text,
            Err(error) => break error.to_string(),
        }
        rounds += 1;
        assert!(rounds < 2000);
    };
    drop(store);
    let mut opened = Store::open(&folder).unwrap();
    assert_eq!(opened.book.chapters.len(), CHAPTERS);
    assert!(opened.damages.is_empty(), "{:?}", opened.damages);
    let text = opened.book.text(id);
    assert!(text.trim() == known.trim() || text.trim() == book.text(id).trim());
    opened.book.rewrite(id, "Short.");
    opened.store.save(&opened.book).unwrap();
    println!("refused in round {rounds}: {error}");
}

#[test]
fn a_full_disk_leaves_the_last_text() {
    if std::env::var_os(FOLDER).is_some() {
        return;
    }
    let _turn = alone();
    let home = tempfile::tempdir().unwrap();
    let test = child("writes_on_a_small_disk", &home.path().join("small/a"));
    let small = home.path().join("small");
    std::fs::create_dir(&small).unwrap();
    let mut space = Command::new("unshare");
    space.args(["-rm", "sh", "-c"]);
    space.arg("mount -t tmpfs -o size=1200k tmpfs \"$1\" || exit 77; shift; exec \"$@\"");
    space.args(["sh".as_ref(), small.as_os_str(), test.get_program()]);
    space.args(test.get_args()).env(FOLDER, small.join("a"));
    let Ok(output) = space.stdin(Stdio::null()).output() else {
        return;
    };
    if output.status.code() == Some(77) {
        return;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{text}");
    assert!(text.contains("refused in round"), "{text}");
    println!("{text}");
}
