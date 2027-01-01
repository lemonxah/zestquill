use super::*;
use quill_book::book::By;
use quill_book::notes::{Kind, Note};
use quill_book::samples::{book as small, long};
use quill_book::{Relation, Step};
use serde_json::json;

fn no_word(_: &str) -> bool {
    false
}

fn told(proof: &Proof) -> String {
    proof.ask().unwrap().words
}

fn quotes(proof: &Proof) -> Vec<&str> {
    proof.found().iter().map(|own| own.quote.as_str()).collect()
}

fn entry(quote: &str, says: &str) -> Value {
    json!({
        "quote": quote,
        "says": says,
        "result": "different",
    })
}

fn with_pages() -> Book {
    let mut book = small();
    let mara = book.stage.card_mut("Mara").unwrap();
    mara.age = Some(41);
    mara.look = "Tall, green eyes, grey braid".into();
    mara.arc = "Leaves the inn in the end".into();
    mara.relations = vec![Relation {
        to: "Jem".into(),
        text: "her sister".into(),
        ..Relation::default()
    }];
    book.note(Note::new(
        Kind::Rule,
        "Iron",
        "No iron may be carried over the bridge.",
    ));
    book.note(Note::new(Kind::Thing, "The bell", "It has no clapper."));
    book.note(Note::new(Kind::Place, "The harbour", "Far in the south."));
    book.add(By::Mate, "Mara opens the door.", Vec::new());
    book
}

#[test]
fn what_the_program_can_see_comes_without_a_model() {
    let book = with_pages();
    let text = "Mara, 52, pushed her black hair back. Marra laughed.\n\nIt was *late*.";
    let proof = Proof::new(&book, Origin::Pad(0), text, &no_word);
    assert_eq!(quotes(&proof), ["Mara, 52", "her black hair", "Marra"]);
    assert_eq!(proof.found()[0].known, "Mara is 41 years old.");
    assert_eq!(proof.count(), (0, 1));
    assert!(!proof.is_over());
}

#[test]
fn the_model_gets_what_fits_to_the_text_and_no_plans() {
    let book = with_pages();
    let text = "Mara gave Jem the iron key. The bell rang.";
    let proof = Proof::new(&book, Origin::Pad(0), text, &no_word);
    let told = told(&proof);
    for part in [
        "Mara is 41 years old.",
        "Mara, look: Tall, green eyes, grey braid.",
        "Mara to Jem: her sister.",
        "Iron: No iron may be carried over the bridge.",
        "The bell: It has no clapper.",
        "The bell rang.\n\"\"\"",
    ] {
        assert!(told.contains(part), "{part}\n{told}");
    }
    assert!(!told.contains("Leaves the inn") && told.contains("harbour"));
    let mut book = book;
    for count in 0..80 {
        let text =
            format!("A town of the {count}th kind, and nobody goes there by day or by night.");
        book.note(Note::new(Kind::Place, &format!("Town {count}"), &text));
    }
    let proof = Proof::new(&book, Origin::Pad(0), text, &no_word);
    let many = proof.ask().unwrap().words;
    assert!(many.contains("It has no clapper") && many.contains("Mara to Jem"));
    assert!(many.contains("Town 3") && !many.contains("Town 70"));
}

#[test]
fn an_entry_counts_only_if_both_sides_can_be_found() {
    let book = with_pages();
    let text = "Mara gave Jem the iron key.\n\nThe bell *rang* and Jem smiled at her aunt.";
    let mut proof = Proof::new(&book, Origin::Pad(0), text, &no_word);
    let wrong = [
        entry("The bell was loud and cold", "It has no clapper"),
        entry("The bell rang", "It hangs in the tower of the inn"),
        entry("The bell rang", "the well is dry"),
        entry("Mara gave Jem the iron key", "Jem"),
    ];
    let mut agrees = entry("The bell rang", "It has no clapper");
    agrees["result"] = "same".into();
    let mut all = wrong.to_vec();
    all.push(agrees);
    all.push(entry("\"the bell rang\"", "has no clapper"));
    all.push(entry("Jem smiled at her aunt", "Mara to Jem: her sister"));
    proof.hear(Some(&json!({ "found": all })));
    assert!(proof.found().is_empty() && !proof.is_over());
    let mut pairs = Vec::new();
    while let Some(errand) = proof.ask() {
        let pair = errand.words.split("pair to compare:\n").nth(1).unwrap();
        let is_bell = pair.contains("no clapper.\nNew line: The bell rang and");
        let answer = if is_bell && pairs.is_empty() {
            "contradiction"
        } else {
            "fits"
        };
        pairs.push(pair.to_owned());
        proof.hear(Some(&json!({"about": "the bell", "answer": answer})));
    }
    let has = |words: &str| pairs.iter().any(|pair| pair.contains(words));
    assert!(has("her sister.\nNew line: The bell rang and Jem smiled"));
    assert!(!has("iron key.") && pairs.len() < 6, "{pairs:#?}");
    assert_eq!(quotes(&proof), ["The bell rang"]);
    let own = &proof.found()[0];
    assert_eq!(&text[own.at.clone()], "The bell *rang");
    assert!(matches!(own.page, Basis::Note(_)));
    assert_eq!((own.why.as_str(), own.sure), ("The bell.", Sure::Likely));
    assert!(proof.is_over() && proof.missed() == 0);
}

#[test]
fn a_part_without_an_answer_is_tried_twice_and_then_counted() {
    let book = with_pages();
    let text = ["Mara waits. ".repeat(200), "Jem waits. ".repeat(200)].join("\n\n");
    let mut proof = Proof::new(&book, Origin::Pad(0), &text, &no_word);
    assert_eq!(proof.count(), (0, 2));
    proof.hear(None);
    assert_eq!((proof.count(), proof.missed()), ((0, 2), 0));
    proof.hear(None);
    assert_eq!((proof.count(), proof.missed()), ((1, 2), 1));
    proof.stop();
    assert!(proof.is_over());
    assert_eq!(proof.missed(), 2);
}

#[test]
fn what_counts_now_stands_above_what_is_older() {
    let mut book = with_pages();
    let last = book.pieces.len() - 1;
    let from = book.pieces[last].id;
    book.piece_mut(last).unwrap().now = vec!["Mara: in the cellar".into()];
    let mara = book.stage.card_mut("Mara").unwrap();
    mara.look = "Tall, green eyes. She wears a blue coat.".into();
    for text in ["Mara cuts her braid.", "Mara loses the coat."] {
        mara.steps.push(Step {
            from,
            text: text.into(),
            ..Step::default()
        });
    }
    let proof = Proof::new(&book, Origin::Pad(0), "Mara took her coat.", &no_word);
    let told = told(&proof);
    let at = |words: &str| {
        told.find(words)
            .unwrap_or_else(|| panic!("{words}\n{told}"))
    };
    let places = [
        at("what counts now"),
        at("Just before, Mara: in the cellar"),
        at("Mara loses the coat"),
        at("Mara cuts her braid"),
        at("no longer true where they differ"),
        at("a blue coat"),
        at("The passage:"),
    ];
    assert!(places.is_sorted(), "{told}");
    let mut proof = proof;
    let all = [entry("Mara took her coat", "She wears a blue coat")];
    proof.hear(Some(&json!({ "found": all })));
    proof.hear(None);
    proof.hear(None);
    let found = &proof.found()[0];
    assert_eq!(found.compared, "She wears a blue coat.");
    assert_eq!(found.sure, Sure::Perhaps);
}

#[test]
fn what_comes_later_never_counts_against_an_earlier_place() {
    let book = long();
    let text = "Tobin laughed and pushed the boat out. The bridge burned.";
    let of = |number: usize| {
        let chapter = book.chapters[number - 1].id;
        Proof::new(&book, Origin::Chapter(chapter, 0), text, &no_word)
    };
    let early = of(10);
    assert!(early.found().is_empty());
    let known = told(&early);
    assert!(
        !known.contains("dead") && !known.contains("deserter"),
        "{known}"
    );
    let late = of(17);
    assert_eq!(quotes(&late), ["Tobin laughed"]);
    assert_eq!(late.found()[0].known, "In the evening Tobin is dead.");
    assert!(told(&late).contains("deserter"), "{}", told(&late));
}

#[test]
fn a_turn_does_not_count_against_its_own_first_half() {
    let mut book = small();
    let text = "Mara opens the door.\n\nMara has one arm and counts the coins.";
    book.add(By::Writer, text, Vec::new());
    book.add(By::Writer, "Rain.", Vec::new());
    let own = book.pieces[0].id;
    let step = Step {
        from: own,
        text: "Mara has one arm.".into(),
        ..Step::default()
    };
    book.stage.card_mut("Mara").unwrap().steps.push(step);
    let chapter = book.now;
    let at = text.find("Mara has").unwrap();
    let half = Proof::new(&book, Origin::Chapter(chapter, at), &text[at..], &no_word);
    assert!(!told(&half).contains("Mara has one arm.\n"));
    let after = book.text(chapter).find("Rain").unwrap();
    let after = Proof::new(
        &book,
        Origin::Chapter(chapter, after),
        "Mara waves.",
        &no_word,
    );
    assert!(told(&after).contains("Mara has one arm.\n"));
}
