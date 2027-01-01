use super::*;
use crate::ask;
use crate::play::{Play, Way};
use quill_book::book::{By, Pronoun};
use quill_book::chance::Chance;
use quill_book::notes::{Kind, Note};
use quill_book::{Card, Owner, Relation, Step};
use serde_json::json;
use std::io::Write;
use std::process::{Command, Stdio};
use std::time::Instant;

const TEXT: &str = "Both wheels of the mill were turning when Dorrit came up the path with her \
stick. The mill stood dark on the south bank, and the salt dust lay on the grass around it.\n\n\
Ansa Bret, thirty-six, waited in the door. She had her red hair in a knot and rubbed the scar on \
her left hand, as she did when the weather changed. Her blue eyes were on the river.\n\n\
\u{201c}You taught me to read the water,\u{201d} Ansa said. \u{201c}Tell me what it says \
now.\u{201d}\n\n\
\u{201c}That your son should come inside,\u{201d} said Dorrit. Ilo, nineteen years old, sat on \
the wall with his broken arm in a sling.\n\n\
It was Friday, and the yard was full of people from Harrow who had come to buy salt. Ansa sold \
them six sacks before noon. Harrow was a town of three thousand, and it lay half a day to the \
west.\n\n\
In the afternoon a hat blew off the wall. Ilo laughed, jumped into the river and swam after it to \
the other side. Then he walked home over the bridge with the wet hat on his head.\n\n\
Ansa put a bowl of soup before him and said nothing. Outside the wheels turned, and Dorrit's stick \
went down the path, slower than it had come.";
const PLANTED: [(&str, &[&str]); 8] = [
    ("the mill on the south bank", &["south"]),
    ("the age of Ansa", &["thirty-six"]),
    ("the eyes of Ansa", &["blue eyes"]),
    ("Ilo as a son", &["your son"]),
    ("salt on a Friday", &["Friday", "sold", "buy salt"]),
    ("the way to Harrow", &["half a day", "west"]),
    ("Ilo swims", &["swam", "jumped into the river"]),
    ("the bridge", &["over the bridge"]),
];

fn card(name: &str, age: u16, pronoun: Pronoun, who: &str, look: &str) -> Card {
    let mut card = Card::new(name, Owner::Shared);
    (card.age, card.pronoun) = (Some(age), pronoun);
    (card.who, card.look) = (who.into(), look.into());
    card
}

fn salt() -> Book {
    let mut book = Book::new("salt");
    book.new_chapter("One");
    let mut ansa = card(
        "Ansa Bret",
        44,
        Pronoun::She,
        "Keeps the salt mill",
        "Short, brown eyes, red hair in a knot, a scar on the left hand",
    );
    let tie = |to: &str, text: &str| Relation {
        to: to.into(),
        text: text.into(),
        ..Relation::default()
    };
    ansa.relations = vec![tie("Dorrit", "was her pupil")];
    let mut ilo = card(
        "Ilo",
        19,
        Pronoun::He,
        "Learns the trade in the mill. He cannot swim and is afraid of deep water",
        "Thin, black hair",
    );
    ilo.relations = vec![tie("Ansa Bret", "her nephew, the son of her brother")];
    let dorrit = card(
        "Dorrit",
        67,
        Pronoun::She,
        "The ferrywoman",
        "Grey hair, walks with a stick",
    );
    let mill = Note::new(
        Kind::Place,
        "The mill",
        "Stands on the north bank of the river. It has two wheels.",
    );
    let town = Note::new(
        Kind::Place,
        "Harrow",
        "A town of three thousand people, two days to the east of the mill.",
    );
    let salt = Note::new(Kind::Rule, "Salt", "Salt may only be sold on Mondays.");
    for note in [mill, town, salt] {
        book.note(note);
    }
    for (text, happened) in [
        (
            "The flood came in April.",
            "The flood takes the bridge. Since then the ferry is the only way over the river.",
        ),
        (
            "Ilo fell from the ladder.",
            "Ilo falls from the ladder in the mill and breaks his right arm.",
        ),
    ] {
        book.add(By::Writer, text, Vec::new());
        let last = book.pieces.len() - 1;
        book.piece_mut(last).unwrap().happened = happened.into();
    }
    ilo.steps.push(Step {
        from: book.pieces[1].id,
        text: "Ilo has a broken right arm.".into(),
        ..Step::default()
    });
    book.stage.cast = vec![ansa, ilo, dorrit];
    book
}

pub fn asked(play: &mut Play, errand: Errand) -> Value {
    play.send(errand);
    let question = play.ask().unwrap();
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
            "num_gpu": 0,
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
    let text = told["message"]["content"].as_str().unwrap_or_default();
    println!("{:.0} s: {text}\n", start.elapsed().as_secs_f32());
    ask::read(text).unwrap_or_default()
}

#[test]
#[ignore = "needs a model at QUILL_MODEL_AT"]
fn planted_contradictions_are_found() {
    let book = salt();
    let mut play = Play::new(book.clone(), Way::default(), Chance::from(3));
    let is_word = |word: &str| !["marra"].contains(&word);
    let mut proof = Proof::new(&book, Origin::Pad(0), TEXT, &is_word);
    let bare = proof.found().len();
    while let Some(errand) = proof.ask() {
        println!("{}\n", errand.words);
        let value = asked(&mut play, errand);
        proof.hear(Some(&value).filter(|value| value.is_object()));
    }
    let hit = |own: &Doubt| {
        let has = |words: &&[&str]| words.iter().any(|word| own.quote.contains(word));
        PLANTED.iter().position(|(_, words)| has(words))
    };
    for (place, own) in proof.found().iter().enumerate() {
        let name = hit(own).map_or("FALSE ALARM", |place| PLANTED[place].0);
        let by = if place < bare { "program" } else { "model" };
        println!(
            "{name} ({by}, {:?}): \"{}\" / {} / {}",
            own.sure, own.quote, own.known, own.why
        );
    }
    for (place, (name, _)) in PLANTED.iter().enumerate() {
        if !proof.found().iter().any(|own| hit(own) == Some(place)) {
            println!("MISSED: {name}");
        }
    }
}
