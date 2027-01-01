#[path = "lore/score.rs"]
mod score;

use quill_book::{Book, Stage};
use quill_local::{Desk, Mind, News, Places, Who};
use quill_mate::Question;
use quill_mate::lore::{Lore, Slot, Source, spoken};
use score::Key;
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

const PAUSE: Duration = Duration::from_millis(20);
const LONG: Duration = Duration::from_mins(30);

struct Kept {
    folder: Option<PathBuf>,
    key: &'static str,
}

impl Kept {
    fn path(&self, question: &Question) -> Option<PathBuf> {
        let mut hasher = DefaultHasher::new();
        let body = format!("{:?} {}", question.messages(), question.heat);
        let form = question.form.as_ref().map(|form| form.schema().to_string());
        (self.key, body, form).hash(&mut hasher);
        let folder = self.folder.as_ref()?;
        Some(folder.join(format!("{:016x}.txt", hasher.finish())))
    }
}

fn answer(desk: &Desk, who: &Who, question: &Question) -> Option<String> {
    let start = Instant::now();
    let book = Book::new("a");
    desk.ask(who, question, &book, true).unwrap();
    while start.elapsed() < LONG {
        for (number, news) in desk.take() {
            match news {
                News::End(text) if number == question.number => return Some(text),
                News::Failed(reason) => {
                    println!("failed: {reason}");
                    return None;
                }
                News::Waits(game) => println!("waits for {game}"),
                _ => {}
            }
        }
        std::thread::sleep(PAUSE);
    }
    None
}

fn run(desk: &Desk, mind: Mind, text: &str) -> (Lore, Duration) {
    let kept = Kept {
        folder: std::env::var_os("QUILL_KEPT").map(PathBuf::from),
        key: mind.entry().key,
    };
    let mut lore = Lore::new(vec![Source {
        name: "Notes".into(),
        text: text.into(),
    }]);
    let mut time = Duration::ZERO;
    let mut number = 0;
    while let Some(question) = lore.question(number, &Stage::default()) {
        number += 1;
        let path = kept.path(&question);
        let known = path.as_ref().and_then(|path| fs::read_to_string(path).ok());
        let known = known.and_then(|text| {
            let (took, text) = text.split_once('\n')?;
            Some((took.parse::<u64>().ok()?, text.to_owned()))
        });
        let start = Instant::now();
        let (took, text) = match known {
            Some((took, text)) => (Duration::from_millis(took), Some(text)),
            None => {
                let text = answer(desk, &Who::Own { mind }, &question);
                (start.elapsed(), text)
            }
        };
        time += took;
        match text {
            Some(text) => {
                if let Some(path) = &path {
                    fs::write(path, format!("{}\n{text}", took.as_millis())).unwrap();
                }
                lore.hear(&text);
            }
            None => lore.miss(),
        }
    }
    (lore, time)
}

fn show(lore: &Lore) {
    for found in lore.found() {
        let others = found.others.join(" | ");
        println!("\n[{}] {} ({others})", found.sort.word(), found.name);
        for field in &found.fields {
            let to = if field.to.is_empty() {
                String::new()
            } else {
                format!(" to {}", field.to)
            };
            println!("  {}{to}: {}", field.slot.word(), field.text);
            for way in &field.ways {
                let quote = spoken(way.spot, &lore.sources);
                println!("    or: {} <- {quote}", way.text);
            }
        }
        if let Some(first) = found.first().filter(|_| found.field(Slot::What).is_none()) {
            println!("  <- {}", spoken(first, &lore.sources));
        }
    }
    println!("\nNot sorted in:");
    for spot in lore.unsorted(lore.found()) {
        println!("  {}", spoken(spot, &lore.sources));
    }
}

#[test]
#[ignore = "needs a model"]
fn lore_is_read_by_the_real_model() {
    let lender = PathBuf::from(std::env::var_os("QUILL_LENDER").unwrap());
    let mind = std::env::var("QUILL_MIND").unwrap();
    let texts = std::env::var("QUILL_TEXTS").unwrap();
    let mind = Mind::ALL.into_iter().find(|own| own.entry().key == mind);
    let mind = mind.unwrap();
    let folder = tempfile::tempdir().unwrap();
    let mut places = Places::new(folder.path());
    places.lender = Some(lender);
    if let Some(program) = std::env::var_os("QUILL_PROGRAM") {
        places.programs = vec![PathBuf::from(program)];
    }
    let desk = Desk::start(places, Arc::new(|| ()));
    for name in texts.split(',') {
        let path = Path::new("tests/lore").join(name);
        let text = fs::read_to_string(path.with_extension("md")).unwrap();
        let key = Key::read(&fs::read_to_string(path.with_extension("toml")).unwrap());
        let (lore, time) = run(&desk, mind, &text);
        println!("\n===== {name} with {} =====", mind.entry().name);
        show(&lore);
        score::told(&lore, &key);
        let words = text.split_whitespace().count();
        println!("time: {} s for {words} words", time.as_secs());
    }
}

#[test]
fn the_keys_of_the_texts_are_readable() {
    for name in ["tidy", "loose", "mixed", "unseen"] {
        let path = Path::new("tests/lore").join(name);
        let key = Key::read(&fs::read_to_string(path.with_extension("toml")).unwrap());
        let text = fs::read_to_string(path.with_extension("md")).unwrap();
        assert!(key.is_in(&text), "{name}");
    }
}
