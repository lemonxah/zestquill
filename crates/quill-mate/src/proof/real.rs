mod light;
mod salt;

use super::*;
use crate::ask;
use crate::play::{Play, Way};
use quill_book::book::{By, Pronoun};
use quill_book::chance::Chance;
use quill_book::{Card, Owner, Relation};
use serde_json::json;
use std::io::Write;
use std::process::{Command, Stdio};
use std::time::Instant;

type Planted = (&'static str, &'static [&'static str], &'static str);

struct Case {
    book: Book,
    text: &'static str,
    planted: &'static [Planted],
}

fn card(name: &str, age: u16, pronoun: Pronoun, who: &str, look: &str) -> Card {
    let mut card = Card::new(name, Owner::Shared);
    (card.age, card.pronoun) = (Some(age), pronoun);
    (card.who, card.look) = (who.into(), look.into());
    card
}

fn tie(to: &str, text: &str) -> Relation {
    Relation {
        to: to.into(),
        text: text.into(),
        ..Relation::default()
    }
}

fn past(book: &mut Book, all: &[&str]) {
    for happened in all {
        book.add(By::Writer, "It rained.", Vec::new());
        let last = book.pieces.len() - 1;
        book.piece_mut(last).unwrap().happened = (*happened).into();
    }
}

pub fn asked(play: &mut Play, errand: Errand) -> Value {
    play.send(errand);
    let question = play.ask().unwrap();
    let layers = std::env::var("QUILL_LAYERS").ok();
    let layers = layers.and_then(|own| own.parse::<u32>().ok());
    let layers = layers.unwrap_or(0);
    let body = json!({
        "model": std::env::var("QUILL_MODEL").unwrap_or("mistral-nemo:12b".into()),
        "messages": question.messages(),
        "stream": false,
        "think": false,
        "keep_alive": "2m",
        "format": question.form.as_ref().unwrap().schema(),
        "options": {
            "num_ctx": 8192,
            "num_predict": question.length,
            "temperature": question.heat,
            "min_p": 0.05,
            "num_gpu": layers,
            "num_thread": 12,
        },
    });
    let place = std::env::var("QUILL_MODEL_AT").unwrap();
    let mut curl = Command::new("curl")
        .args([
            "--silent",
            "--data-binary",
            "@-",
            &format!("{place}/api/chat"),
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let text = body.to_string();
    curl.stdin
        .take()
        .unwrap()
        .write_all(text.as_bytes())
        .unwrap();
    let start = Instant::now();
    let told = curl.wait_with_output().unwrap().stdout;
    let told: Value = serde_json::from_slice(&told).unwrap();
    assert!(told["error"].is_null(), "{}", told["error"]);
    let text = told["message"]["content"].as_str().unwrap_or_default();
    println!("{:.0} s: {text}\n", start.elapsed().as_secs_f32());
    ask::read(text).unwrap_or_default()
}

fn run(case: &Case) {
    let mut play = Play::new(case.book.clone(), Way::default(), Chance::from(3));
    let mut proof = Proof::new(&case.book, Origin::Pad(0), case.text, &|_| true);
    let bare = proof.found().len();
    let start = Instant::now();
    while let Some(errand) = proof.ask() {
        let words = errand.words.split("pair to compare:\n").last();
        println!("{}\n", words.unwrap_or_default());
        let value = asked(&mut play, errand);
        proof.hear(Some(&value).filter(|value| value.is_object()));
    }
    let hit = |own: &Doubt| {
        case.planted.iter().position(|(_, words, known)| {
            let is_there = words.iter().any(|word| own.quote.contains(word));
            is_there && own.known.contains(known)
        })
    };
    let mut wrong = 0;
    for (place, own) in proof.found().iter().enumerate() {
        let name = hit(own).map_or("FALSE ALARM", |place| case.planted[place].0);
        wrong += usize::from(hit(own).is_none());
        let by = if place < bare { "program" } else { "model" };
        println!(
            "{name} ({by}, {:?}): \"{}\" / {} / {}",
            own.sure, own.quote, own.known, own.why
        );
    }
    let found = |place: usize| proof.found().iter().any(|own| hit(own) == Some(place));
    let missed = (0..case.planted.len()).filter(|place| !found(*place));
    let missed: Vec<&str> = missed.map(|place| case.planted[place].0).collect();
    println!(
        "found {} of {}, false {wrong}, missed {missed:?}, {:.0} s\n",
        case.planted.len() - missed.len(),
        case.planted.len(),
        start.elapsed().as_secs_f32()
    );
}

#[test]
#[ignore = "needs a model at QUILL_MODEL_AT"]
fn planted_contradictions_are_found() {
    run(&salt::case());
    run(&light::case());
}
