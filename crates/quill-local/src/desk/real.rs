use super::*;
use quill_mate::{Job, Side};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::thread;

const LONG: Duration = Duration::from_mins(3);
const HERS: &str = "Jem counts the letters again and puts them back into the bag, one after the \
other, and looks at the river while she does it.";
const ANSWER: &str = "Mara stirs the soup. \"The water is rising,\" she says. \"Eat, and then we \
talk about the ferry and what it costs.\"";

fn parent(id: u32) -> Option<u32> {
    let stat = fs::read_to_string(format!("/proc/{id}/stat")).ok()?;
    let (_, stat) = stat.rsplit_once(") ")?;
    stat.split(' ').nth(1)?.parse().ok()
}

fn is_ours(id: u32) -> bool {
    let mut above = std::iter::successors(Some(id), |id| parent(*id).filter(|id| *id > 1));
    above.any(|id| id == std::process::id())
}

fn on_card() -> HashMap<u32, u32> {
    let asked = Command::new("nvidia-smi")
        .args(["--query-compute-apps=pid,used_memory"])
        .arg("--format=csv,noheader,nounits")
        .output();
    let told = asked.map(|told| String::from_utf8_lossy(&told.stdout).into_owned());
    let told = told.unwrap_or_default();
    let lines = told.lines().filter_map(|line| {
        let (id, size) = line.split_once(", ")?;
        Some((id.parse().ok()?, size.parse().ok()?))
    });
    lines.filter(|(id, _)| is_ours(*id)).collect()
}

fn question(number: u32, turns: usize, length: u32) -> Question {
    let pair = [
        (Side::Asks, HERS.to_owned()),
        (Side::Answers, ANSWER.to_owned()),
    ];
    Question {
        number,
        job: Job::Tell,
        system: format!(
            "You write a novel. Write the next piece, about {} words.",
            length / 2
        ),
        turns: pair.into_iter().cycle().take(turns * 2).collect(),
        words: "Jem opens the door of the shed and finds an old boat.".into(),
        form: None,
        length,
        heat: 0.8,
        can_leave: false,
    }
}

fn answered(desk: &Desk, number: u32) -> (Duration, Duration, String) {
    let start = Instant::now();
    let mut first = None;
    loop {
        match desk.news.recv_timeout(LONG).unwrap() {
            (own, News::Piece(_)) if own == number => {
                first.get_or_insert_with(|| start.elapsed());
            }
            (own, News::End(text)) if own == number => {
                return (first.unwrap(), start.elapsed(), text);
            }
            (_, news) => panic!("{news:?}"),
        }
    }
}

fn until_free(start: Instant) -> Duration {
    while !on_card().is_empty() {
        assert!(start.elapsed() < LONG);
        thread::sleep(Duration::from_millis(50));
    }
    start.elapsed()
}

fn measure(mind: Mind, lender: &Path) {
    let folder = tempfile::tempdir().unwrap();
    let game = Arc::<Mutex<Option<String>>>::default();
    let playing = game.clone();
    let mut places = Places::new(folder.path());
    places.lender = Some(lender.to_owned());
    let desk = Desk::with(Ways {
        places,
        ring: Arc::new(|| ()),
        playing: Box::new(move || playing.lock().unwrap().clone()),
        patience: PATIENCE,
        unused: UNUSED,
        looks: LOOKS,
    });
    let ask = |number, turns, length| {
        let who = Who::Own { mind };
        let (question, book) = (question(number, turns, length), Book::new("a"));
        desk.ask(&who, &question, &book, true).unwrap();
    };
    println!("\n{}", mind.entry().name);
    for (number, turns, name) in [(1, 1, "cold"), (2, 1, "warm"), (3, 110, "full")] {
        ask(number, turns, 300);
        let (first, all, text) = answered(&desk, number);
        let words = text.split_whitespace().count();
        let speed = words as f32 / (all - first).as_secs_f32();
        println!("{name}: first {first:?}, all {all:?}, {words} words, {speed:.0} words/s");
    }
    println!("on the card: {} MiB", on_card().values().sum::<u32>());
    ask(4, 1, 4000);
    let is_begun = matches!(desk.news.recv_timeout(LONG), Ok((4, News::Piece(_))));
    assert!(is_begun);
    *game.lock().unwrap() = Some("A Game".into());
    let start = Instant::now();
    while !matches!(desk.news.recv_timeout(LONG).unwrap(), (4, News::Waits(_))) {}
    let told = start.elapsed();
    println!("a game: told {told:?}, card free {:?}", until_free(start));
    *game.lock().unwrap() = None;
    let start = Instant::now();
    assert!(matches!(
        desk.news.recv_timeout(LONG),
        Ok((4, News::Piece(_)))
    ));
    println!("after the game: first {:?}", start.elapsed());
    desk.stop(4);
    let start = Instant::now();
    drop(desk);
    println!("end: {:?}", until_free(start));
}

#[test]
#[ignore = "needs the models and the graphics card"]
fn each_model_answers_and_makes_room_for_a_game() {
    let lender = std::env::var("QUILL_LENDER").unwrap();
    let wanted = std::env::var("QUILL_MINDS").unwrap();
    for mind in Mind::ALL {
        if wanted.contains(mind.entry().key) {
            measure(mind, lender.as_ref());
        }
    }
}
