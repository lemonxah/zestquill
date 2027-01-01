use quill_book::Book;
use quill_book::files::Store;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

const FOLDER: &str = "QUILL_KILLED_FOLDER";
const NAME: &str = "a_book_is_whole_after_the_program_was_killed_while_it_saved";
const ROUNDS: u64 = 25;

fn write_on(folder: &Path) -> ! {
    let opened = Store::open(folder).unwrap();
    let (mut store, mut book) = (opened.store, opened.book);
    let ids: Vec<u32> = book.chapters.iter().map(|own| own.id).collect();
    let mut count = number(&book.text(ids[0]));
    loop {
        count += 1;
        for id in &ids {
            book.rewrite(*id, &format!("Text {count}."));
        }
        book.pads[0].text = format!("Text {count}.");
        store.save(&book).unwrap();
        println!("\nsaved {count}");
    }
}

fn number(text: &str) -> u64 {
    let digits = text.trim_start_matches("Text ").trim_end_matches('.');
    digits.parse().unwrap()
}

fn killed(folder: &Path, pause: Duration) -> u64 {
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([NAME, "--exact", "--nocapture"])
        .env(FOLDER, folder)
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let lines = BufReader::new(child.stdout.take().unwrap()).lines();
    let mut saved = lines.map_while(Result::ok).filter_map(|line| {
        let (_, count) = line.split_once("saved ")?;
        count.parse::<u64>().ok()
    });
    let first = saved.next().unwrap();
    std::thread::sleep(pause);
    child.kill().unwrap();
    child.wait().unwrap();
    saved.last().unwrap_or(first)
}

#[test]
fn a_book_is_whole_after_the_program_was_killed_while_it_saved() {
    if let Some(folder) = std::env::var_os(FOLDER) {
        write_on(&PathBuf::from(folder));
    }
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().join("a");
    let mut book = Book::new("a");
    for _ in 0..6 {
        let id = book.new_chapter("");
        book.rewrite(id, "Text 0.");
    }
    let pad = book.new_pad(None, 1).unwrap();
    book.pad_mut(pad).unwrap().text = "Text 0.".into();
    drop(Store::create(&folder, &book).unwrap());
    for round in 0..ROUNDS {
        let told = killed(&folder, Duration::from_micros(round * 1370));
        let opened = Store::open(&folder).unwrap();
        assert!(opened.damages.is_empty(), "{:?}", opened.damages);
        let book = opened.book;
        let chapters = book.chapters.iter().map(|own| book.text(own.id));
        let texts = chapters.chain([book.pads[0].text.clone()]);
        let counts: Vec<u64> = texts.map(|text| number(&text)).collect();
        let is_whole = counts.iter().all(|count| *count == counts[0]);
        assert!(is_whole && counts[0] >= told, "{counts:?} after {told}");
    }
}
