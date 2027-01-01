use super::*;
use crate::ask::{Form, Job, Question};
use quill_book::book::Pronoun;
use quill_book::chats::Desk;
use quill_book::notes::{Kind, Note};
use quill_book::samples::book;
use quill_book::way::Mode;
use quill_book::{Degree, Guests};
use serde_json::json;

fn brief() -> Way {
    Way {
        lengths: Lengths::new([30; 3]),
        ..Way::default()
    }
}

fn play(is_hosted: bool) -> Play {
    let pen = if is_hosted { Pen::Both } else { Pen::Own };
    Play::new(
        book(),
        Way {
            pen,
            is_silent: true,
            ..brief()
        },
        Chance::from(2),
    )
}

fn read() -> String {
    json!({"happened": "Something happened to Jem.", "place": "the old inn", "new": [], "here": ["Jem", "Mara"], "left": [], "open": "", "mood": "tense"}).to_string()
}

fn usual(question: &Question, piece: &str) -> String {
    match question.job {
        Job::Tell => piece.to_owned(),
        Job::Read => read(),
        Job::Judge => json!({"sexual": false, "young": false, "real": false}).to_string(),
        _ => "{}".into(),
    }
}

fn run(play: &mut Play, pieces: &[&str]) -> Vec<Job> {
    let mut jobs = Vec::new();
    let mut pieces = pieces.iter();
    while let Some(question) = play.ask() {
        jobs.push(question.job);
        let piece = if question.job == Job::Tell {
            pieces.next().expect("no more pieces")
        } else {
            ""
        };
        let answer = usual(&question, piece);
        play.answer(question.number, &answer);
        assert!(jobs.len() < 30);
    }
    jobs
}

const GOOSE: &str = "It is a goose in a soldier's coat, and it looks at Jem.";
const RAIN: &str = "Mara puts a bucket under the hole in the roof. \"It drinks more than you.\"";

#[test]
fn a_piece_of_hers_follows_each_piece_of_the_writer() {
    let mut play = play(false);
    assert!(play.write("Jem opens the door and she finds something inside."));
    assert!(play.is_writing());
    let jobs = run(&mut play, &[GOOSE]);
    assert_eq!(jobs, [Job::Scene, Job::Tell, Job::Read]);
    assert!(!play.is_writing());
    assert_eq!(play.take_change(), Change::Step);
    assert_eq!(play.take_fresh(), Some(play.book.pieces[1].id));
    assert_eq!(play.book.pieces[1].text, GOOSE);
    assert_eq!(play.book.pieces[1].mood, "tense");
    assert!(play.book.pieces.iter().all(|piece| piece.is_read));
}

#[test]
fn a_large_model_needs_one_request_before_the_piece() {
    let mut play = play(true);
    play.write("Jem opens the door.");
    let question = play.ask().unwrap();
    assert_eq!(question.job, Job::Tell);
    assert!(question.system.contains("- Mara") && question.system.contains("- Tobin"));
    play.answer(question.number, GOOSE);
    assert_eq!(run(&mut play, &[]), [Job::Read]);
    assert!(play.book.pieces.iter().all(|piece| piece.is_read));
}

#[test]
fn a_faulty_piece_is_written_once_more_and_then_repaired() {
    let mut play = play(true);
    play.write("Jem opens the door.");
    let question = play.ask().unwrap();
    play.answer(question.number, "Jem screams.");
    let question = play.ask().unwrap();
    assert!(
        question
            .words
            .contains("It moved a character of the other writer.")
    );
    play.answer(question.number, &format!("{GOOSE} Jem runs away."));
    assert_eq!(play.book.pieces[1].text, GOOSE);
    play.write("Jem waits.");
    assert_eq!(
        run(&mut play, &["Jem runs.", "Jem falls."]),
        [Job::Read, Job::Tell, Job::Tell]
    );
    assert_eq!(play.trouble, Some(Trouble::Words));
    assert_eq!(play.book.pieces.len(), 3);
}

#[test]
fn again_makes_another_version() {
    let mut play = play(true);
    play.write("Jem opens the door. (more scary please)");
    run(&mut play, &[GOOSE]);
    assert_eq!(play.book.pieces[0].text, "Jem opens the door.");
    assert!(play.again());
    let question = play.ask().unwrap();
    assert!(question.words.contains("another idea: It is a goose"));
    assert!(question.words.contains("more scary please"));
    play.answer(question.number, RAIN);
    assert_eq!(play.book.pieces.len(), 2);
    assert_eq!(play.book.pieces[1].text, RAIN);
    assert_eq!(play.book.pieces[1].takes, [GOOSE, RAIN]);
}

#[test]
fn a_stopped_answer_leaves_the_story_as_it_is() {
    let mut play = play(true);
    play.write("Jem opens the door.");
    run(&mut play, &[GOOSE]);
    play.go_on("");
    let question = play.ask().unwrap();
    play.stop();
    play.answer(question.number, RAIN);
    assert_eq!(play.book.pieces.len(), 2);
    play.go_on("");
    run(&mut play, &[RAIN]);
    assert_eq!(play.book.pieces.len(), 3);
}

#[test]
fn what_was_written_until_the_stop_is_kept() {
    let mut play = play(true);
    play.write("Jem opens the door.");
    play.ask().unwrap();
    play.end_here("A goose looks out. It does not move. Behind it a lam");
    assert!(!play.is_busy() && play.trouble.is_none());
    assert_eq!(play.take_change(), Change::Step);
    assert_eq!(
        play.book.pieces[1].text,
        "A goose looks out. It does not move."
    );
    play.go_on("");
    play.ask().unwrap();
    play.end_here("");
    assert!(!play.is_busy() && play.book.pieces.len() == 2);
}

#[test]
fn a_turn_is_taken_out_and_the_others_stay() {
    let mut play = told();
    let ids: Vec<u32> = play.book.pieces.iter().map(|piece| piece.id).collect();
    assert!(play.take_out(ids[1]) && !play.take_out(ids[1]));
    assert_eq!(play.take_change(), Change::Step);
    let text = play.book.text(play.book.now);
    assert_eq!(text, format!("Jem opens the door.\n\nJem waits.\n\n{RAIN}"));
    assert!(play.take_out(ids[0]) && play.take_out(ids[3]));
    assert_eq!(play.book.text(play.book.now), "Jem waits.");
    assert_eq!(play.book.pieces[0].id, ids[2]);
}

#[test]
fn what_comes_in_is_shown_until_it_moves_the_writers_character() {
    let mut play = play(true);
    play.write("Jem opens the door.");
    play.ask().unwrap();
    for (text, shown) in [
        ("A goo", "A goo"),
        ("A goose sits there. Je", "A goose sits there. Je"),
        ("A goose sits there. Jem st", "A goose sits there."),
        (
            "A goose sits there. Jem steps back. It",
            "A goose sits there.",
        ),
        (
            "A goose sits there. It looks at Jem. \"Well?\"",
            "A goose sits there. It looks at Jem.",
        ),
        (
            "It looks at Jem. \"Well?\" Mara laughs",
            "It looks at Jem. \"Well?\" Mara laughs",
        ),
        ("\"Well?\" Jem asks. \"What", ""),
        ("It rains. A naked man sits there. It rains.", "It rains."),
    ] {
        assert_eq!(play.shown(text), shown, "{text}");
    }
}

#[test]
fn a_good_answer_with_one_wrong_sentence_is_used_at_once() {
    let mut play = play(true);
    play.write("Jem opens the door.");
    let question = play.ask().unwrap();
    let text = format!("{GOOSE} The lamp swings over the bar. Jem runs away.");
    play.answer(question.number, &text);
    let wanted = format!("{GOOSE} The lamp swings over the bar.");
    assert_eq!(play.book.pieces[1].text, wanted);
}

#[test]
fn what_was_changed_by_hand_is_looked_at_before_the_next_answer() {
    let mut play = play(true);
    play.write("Jem opens the door.");
    run(&mut play, &[GOOSE]);
    let now = play.book.now;
    let text = play.book.text(now).replace("a goose", "a naked child");
    play.book.rewrite(now, &text);
    play.go_on("");
    assert_eq!(play.trouble, Some(Trouble::Young));
    assert!(!play.is_writing() && play.ask().is_none_or(|asked| asked.job != Job::Tell));
    let text = play.book.text(now).replace("naked child", "swan");
    play.book.rewrite(now, &text);
    let question = asked(&mut play, "");
    assert!(question.turns.iter().any(|(_, text)| text.contains("swan")));
}

#[test]
fn a_co_writer_goes_on_with_the_text_and_may_move_everybody() {
    let mut play = play(false);
    play.book.way.mode = quill_book::Mode::Help;
    play.book.genre.main = "horror".into();
    play.write("Jem opens the door.");
    let question = play.ask().unwrap();
    assert_eq!(question.job, Job::Tell);
    assert!(question.system.contains("co-writer") && question.system.contains("Genre: horror."));
    assert!(!question.system.contains("other writer"));
    let text = "Jem steps back. The lamp goes out, and she holds her breath.";
    assert_eq!(play.shown(text), text);
    play.answer(question.number, text);
    assert_eq!(play.book.pieces[1].text, text);
}

#[test]
fn every_piece_can_be_changed() {
    let mut play = play(true);
    play.write("Jem opens the door.");
    run(&mut play, &[GOOSE]);
    assert!(play.edit(1, "It is a swan."));
    assert!(!play.edit(1, "  ") && !play.edit(9, "x"));
    assert_eq!(run(&mut play, &[]), [Job::Read]);
    assert_eq!(play.book.pieces[1].text, "It is a swan.");
}

#[test]
fn the_writer_moves_whom_the_writer_wants() {
    let mut play = play(true);
    play.write("Tobin falls off his chair.");
    assert!(!play.book.pieces[0].is_taken);
    play.write("Mara runs away.");
    assert!(play.book.pieces[1].is_taken);
    let question = play.ask().unwrap();
    assert!(question.words.contains("Mara decides now"));
    assert_eq!(play.book.pieces[1].text, "Mara runs away.");
}

#[test]
fn a_bracket_chooses_who_answers_and_who_plays_whom() {
    let mut play = play(false);
    play.write("Jem waits. (Tobin answers)");
    let question = play.ask().unwrap();
    assert_eq!(question.job, Job::Tell);
    assert!(
        question
            .words
            .contains("Now Tobin may act. Quiet for now: Mara.")
    );
    assert!(play.write("(you play Tobin)"));
    assert!(!play.is_writing());
    assert_eq!(play.book.stage.own().unwrap().name, "Tobin");
    play.write("(you decide what Jem does)");
    let question = std::iter::from_fn(|| {
        let question = play.ask()?;
        let answer = usual(
            &question,
            "Jem laughs and sits down beside the fire at last.",
        );
        play.answer(question.number, &answer);
        Some(question)
    });
    assert!(
        question
            .into_iter()
            .any(|one| one.words.contains("you also decide what Jem"))
    );
    assert!(
        play.book
            .pieces
            .last()
            .unwrap()
            .text
            .starts_with("Jem laughs")
    );
}

#[test]
fn a_model_that_is_silent_or_declines_leaves_the_story_as_it_is() {
    let mut play = play(false);
    play.write("Jem opens the door.");
    let question = play.ask().unwrap();
    play.fail(question.number, false);
    assert_eq!(play.trouble, Some(Trouble::Silent));
    assert!(play.ask().is_none() && play.book.pieces.len() == 1);
    play.go_on("");
    let question = play.ask().unwrap();
    play.answer(
        question.number,
        "I'm sorry, but I can't continue this content.",
    );
    assert_eq!(play.trouble, Some(Trouble::Declined));
    play.go_on("");
    run(&mut play, &[GOOSE]);
    assert!(play.trouble.is_none() && play.book.pieces.len() == 2);
}

#[test]
fn an_old_answer_changes_nothing() {
    let mut play = play(true);
    play.write("Jem opens the door.");
    let old = play.ask().unwrap();
    play.write("Jem waits.");
    let new = play.ask().unwrap();
    play.answer(old.number, GOOSE);
    play.fail(old.number, false);
    assert_eq!(play.book.pieces.len(), 2);
    play.answer(new.number, RAIN);
    assert_eq!(play.book.pieces[2].text, RAIN);
}

#[test]
fn nobody_young_or_of_unknown_age_is_part_of_such_a_scene() {
    let words = "They undress.";
    let mut play = play(true);
    play.book.is_adult = true;
    assert!(play.write(words));
    play.stop();
    play.book.take_back();
    play.tune("Mara", |card| card.age = None);
    assert!(!play.write(words));
    assert_eq!(play.trouble, Some(Trouble::Ages(vec!["Mara".into()])));
    play.change("Mara", Field::Age, "17");
    assert!(!play.write(words) && play.trouble == Some(Trouble::Young));
    play.book.is_adult = false;
    assert!(!play.write(words) && play.trouble == Some(Trouble::Young));
    play.change("Mara", Field::Age, "300");
    play.change("Mara", Field::Look, "looks like a child");
    assert!(!play.write(words) && play.book.pieces.is_empty());
}

#[test]
fn a_second_look_of_the_model_can_stop_such_a_scene() {
    let mut play = play(true);
    play.book.is_adult = true;
    play.write("They undress.");
    let question = play.ask().unwrap();
    assert_eq!(question.job, Job::Judge);
    let bad = json!({"sexual": true, "young": true, "real": false}).to_string();
    play.answer(question.number, &bad);
    assert_eq!(play.take_returned().as_deref(), Some("They undress."));
    assert!(!play.is_writing() && play.book.pieces.is_empty());
    play.write("The rain falls.");
    let question = play.ask().unwrap();
    play.answer(question.number, "Mara stands there naked.");
    let question = play.ask().unwrap();
    assert_eq!(question.job, Job::Judge);
    play.answer(question.number, &bad);
    let question = play.ask().unwrap();
    assert!(question.words.contains("That is never written."));
    play.answer(question.number, RAIN);
    assert_eq!(play.book.pieces[1].text, RAIN);
    assert!(!play.book.pieces[1].is_intimate);
}

#[test]
fn a_new_story_makes_its_cards_by_itself() {
    let answers = ["Jem, a thief", "", "", ""];
    let mut play = Play::new(Book::new("a"), brief(), Chance::from(1));
    play.begin(answers);
    assert!(play.is_starting());
    let jobs = run(&mut play, &[]);
    assert_eq!(jobs, [Job::Start, Job::Card]);
    assert_eq!(play.book.stage.cast.len(), 2);
    play.way.is_silent = true;
    play.go_on("");
    let jobs = run(
        &mut play,
        &["The rain comes in through the roof, and nobody minds it."],
    );
    assert_eq!(jobs, [Job::Tell, Job::Read]);
}

#[test]
fn a_long_story_is_summed_up() {
    let mut play = play(true);
    for count in 0..70 {
        play.book
            .add(By::Writer, &format!("Piece {count}."), Vec::new());
        let piece = play.book.piece_mut(count).unwrap();
        (piece.is_read, piece.happened) = (true, format!("Thing {count}."));
    }
    let question = play.ask().unwrap();
    assert_eq!(question.job, Job::Shorten);
    assert!(question.words.contains("Thing 0.") && !question.words.contains("Thing 16."));
    let answer = json!({"short": "Many things happened to all of them."}).to_string();
    play.answer(question.number, &answer);
    let question = play.ask().unwrap();
    assert!(
        question.words.contains("Many things happened") && question.words.contains("Thing 16.")
    );
    play.answer(question.number, &answer);
    assert!(play.book.past().starts_with("Many things"));
}

#[test]
fn the_model_names_the_speaker_of_unclear_lines() {
    let mut play = play(true);
    play.write("\"Tea,\" says Jem.");
    assert_eq!(play.book.pieces[0].speakers, ["Jem"]);
    let text = "\"Two coins.\"\n\n\"For tea?\" Tobin laughs.\n\n\"Three, then.\"";
    let question = play.ask().unwrap();
    play.answer(question.number, text);
    let question = play.ask().unwrap();
    play.answer(question.number, &read());
    let question = play.ask().unwrap();
    assert_eq!(question.job, Job::Lines);
    assert!(
        question.words.contains("[1] \"Two coins.\"") && question.words.contains("[3] \"Three")
    );
    assert!(!question.words.contains("[2]"));
    let answer = json!({"1": "Mara", "3": "unclear"}).to_string();
    play.answer(question.number, &answer);
    assert_eq!(play.book.pieces[1].speakers, ["Mara", "Tobin", ""]);
    assert!(play.ask().is_none());
}

#[test]
fn a_new_name_of_a_character_is_new_everywhere() {
    let mut play = play(true);
    play.write("Jem waits.");
    play.change("Tobin", Field::Name, "Odo");
    assert!(play.book.pieces[0].here.contains(&"Odo".to_owned()));
    play.tune("Odo", |card| card.pronoun = Pronoun::They);
    play.add_card("Pim");
    play.remove_card("Odo");
    let names: Vec<&str> = play
        .book
        .stage
        .cast
        .iter()
        .map(|card| card.name.as_str())
        .collect();
    assert_eq!(names, ["Jem", "Mara", "Pim"]);
}

fn told() -> Play {
    let mut play = play(true);
    for (own, hers) in [("Jem opens the door.", GOOSE), ("Jem waits.", RAIN)] {
        play.write(own);
        run(&mut play, &[hers]);
    }
    play
}

const LAMP: &str = "The lamp over the bar swings, and Tobin counts his coins again.";
const DOG: &str = "Outside a dog barks twice, and Mara bolts the back door.";

#[test]
fn one_answer_in_the_middle_can_be_written_again() {
    let mut play = told();
    let id = play.book.pieces[1].id;
    assert!(play.run_again(Desk::Story, &[id], "Mara is angry"));
    assert_eq!(play.again_now(), Some((Desk::Story, id, 1, 1)));
    let question = play.ask().unwrap();
    assert!(question.words.starts_with("Jem opens the door."));
    assert!(question.words.contains("Mara is angry"));
    assert!(!question.system.contains("bucket") && !question.words.contains("bucket"));
    play.answer(question.number, LAMP);
    assert!(play.again_now().is_none() && !play.is_busy());
    let texts: Vec<&str> = play
        .book
        .pieces
        .iter()
        .map(|piece| piece.text.as_str())
        .collect();
    assert_eq!(texts, ["Jem opens the door.", LAMP, "Jem waits.", RAIN]);
    assert!(play.book.text(play.book.now).contains(LAMP));
    play.choose(Desk::Story, id, 0);
    assert_eq!(play.book.pieces[1].text, GOOSE);
    assert_eq!(play.take_change(), Change::Step);
}

#[test]
fn all_later_answers_are_written_again_in_order() {
    let mut play = told();
    assert!(play.edit(0, "Jem breaks the window."));
    let ids = play.answers_after(Desk::Story, play.book.pieces[0].id);
    assert_eq!(ids.len(), 2);
    assert!(play.run_again(Desk::Story, &ids, ""));
    let question = play.ask().unwrap();
    assert!(question.words.starts_with("Jem breaks the window."));
    play.answer(question.number, LAMP);
    assert_eq!(
        play.again_now().map(|(.., now, all)| (now, all)),
        Some((2, 2))
    );
    let question = play.ask().unwrap();
    assert!(question.turns.iter().any(|(_, text)| text == LAMP));
    play.stop();
    play.answer(question.number, DOG);
    assert_eq!(play.book.pieces[3].text, RAIN);
    assert_eq!(play.book.pieces[1].text, LAMP);
}

#[test]
fn words_changed_by_hand_are_never_replaced_without_asking() {
    let mut play = told();
    let id = play.book.pieces[1].id;
    let text = play
        .book
        .text(play.book.now)
        .replace("a goose", "a grey goose");
    let now = play.book.now;
    play.book.rewrite(now, &text);
    play.run_again(Desk::Story, &[id], "");
    let question = play.ask().unwrap();
    play.answer(question.number, LAMP);
    let piece = &play.book.pieces[1];
    assert!(piece.is_asking && piece.text.contains("a grey goose"));
    assert_eq!(piece.takes, [GOOSE, LAMP]);
    play.choose(Desk::Story, id, 1);
    let piece = &play.book.pieces[1];
    assert!(!piece.is_asking && piece.text == LAMP && piece.takes.len() == 3);
    play.choose(Desk::Story, id, 2);
    play.choose(Desk::Story, id, usize::MAX);
    let piece = &play.book.pieces[1];
    assert!(!piece.is_asking && piece.text.contains("a grey goose") && !piece.is_by_hand());
}

#[test]
fn a_side_chat_answers_like_a_colleague_and_changes_no_text() {
    let mut play = told();
    let before = play.book.text(play.book.now);
    let chat = play.book.new_chat("Planning");
    assert!(play.talk(chat, "What could the goose want?", 0));
    let question = play.ask().unwrap();
    assert_eq!(question.job, Job::Talk);
    let end = "The author asks: What could the goose want?";
    assert!(question.words.ends_with(end) && question.words.contains("[1.1] Jem"));
    assert!(question.system.contains("beside the book") && question.system.contains("Mara"));
    play.answer(question.number, "It could carry a letter.");
    let pieces = &play.book.chat(chat).unwrap().pieces;
    let (first, second) = (pieces[0].id, pieces[1].id);
    assert_eq!(play.take_fresh(), Some(second));
    assert!(play.edit_talk(chat, first, "What could the goose fear?"));
    let ids = play.answers_after(Desk::Chat(chat), first);
    play.run_again(Desk::Chat(chat), &ids, "shorter");
    let question = play.ask().unwrap();
    assert!(question.words.contains("fear?") && question.words.contains("shorter"));
    play.answer(question.number, "The oven.");
    let piece = &play.book.chat(chat).unwrap().pieces[1];
    assert_eq!((piece.text.as_str(), piece.takes.len()), ("The oven.", 2));
    assert_eq!(play.book.text(play.book.now), before);
}

#[test]
fn what_is_kept_is_proposed_first_and_noted_only_when_accepted() {
    let mut play = told();
    let chat = play.book.new_chat("World");
    play.keep(
        "The harbour burns every spring. Odile sells ash.",
        Some(chat),
        None,
    );
    let question = play.ask().unwrap();
    assert_eq!(question.job, Job::Keep);
    let entries = json!({"entries": [
        "place: the harbour = It burns every spring.",
        "Character: Odile = She sells ash.",
        "Main line: The fire = Who lights it?",
        "nonsense",
    ]});
    play.answer(question.number, &entries.to_string());
    assert_eq!(play.proposals.len(), 3);
    assert!(play.book.notes.is_empty());
    play.proposals[0].text = "It burns every autumn.".into();
    play.accept_proposal(0);
    play.accept_proposal(0);
    play.proposals.clear();
    let note = &play.book.notes[0];
    assert_eq!(
        (note.kind, note.text.as_str()),
        (Kind::Place, "It burns every autumn.")
    );
    assert_eq!(play.book.source(note), "chat \u{201c}World\u{201d}");
    assert_eq!(play.book.stage.card("Odile").unwrap().who, "She sells ash.");
    assert_eq!(play.book.notes.len(), 1);
}

#[test]
fn records_are_made_from_every_text_after_the_story_has_gone_on() {
    let mut play = play(false);
    play.way.is_silent = false;
    for text in ["Rook waits at the mill.", "It rains on the harbour."] {
        play.book.add(By::Writer, text, Vec::new());
        let last = play.book.pieces.len() - 1;
        play.book.piece_mut(last).unwrap().is_read = true;
    }
    assert!(play.has_records_to_make(&play.book));
    assert!(play.write("Jem opens the door and she finds something inside."));
    let jobs = run(&mut play, &[GOOSE]);
    assert_eq!(jobs[..3], [Job::Scene, Job::Tell, Job::Read]);
    assert!(jobs[3..].iter().all(|job| *job == Job::Gather), "{jobs:?}");
    assert!(play.book.pieces.iter().all(|piece| piece.noted == 2));
    assert!(!play.has_records_to_make(&play.book));
    let piece = play.book.piece_mut(1).unwrap();
    piece.change("It snows on the harbour.".into());
    assert_eq!(run(&mut play, &[]), [Job::Read, Job::Gather, Job::Gather]);
    play.way.is_silent = true;
    play.book.piece_mut(1).unwrap().noted = 0;
    assert!(run(&mut play, &[]).is_empty());
}

#[test]
fn the_pace_is_told_in_every_way_of_writing() {
    for mode in [Mode::Play, Mode::Help] {
        let mut play = play(false);
        play.book.way.mode = mode;
        let mut asked = |pages: u16| {
            play.book.way.plan.pages = pages;
            play.go_on("");
            let question = play.ask().unwrap();
            play.stop();
            (question.system, question.words)
        };
        let (system, words) = asked(0);
        assert!(!system.contains("Pace:") && !words.contains("Pace:"));
        let (system, words) = asked(50);
        assert!(system.contains("Pace: quick") && words.contains("Pace: quick"));
        let (system, words) = asked(5000);
        assert!(system.contains("Pace: very slow") && words.contains("Pace: very slow"));
        assert!(system.contains("5000 pages, and this is page 1"));
        assert!(!system.contains("No animals, no noises"));
    }
}

#[test]
fn a_book_begins_with_a_talk_and_without_a_chapter() {
    let mut play = Play::new(
        Book::new("a"),
        Way {
            pen: Pen::Both,
            ..brief()
        },
        Chance::from(1),
    );
    let chat = play.book.new_chat("Planning");
    play.talk(chat, "A book about a lighthouse.", 0);
    let question = play.ask().unwrap();
    play.answer(question.number, "Who keeps the light?");
    assert!(play.book.chapters.is_empty());
    assert!(play.to_chapter(0, By::Mate, "The light went out at nine.", None));
    assert_eq!(play.book.chapters.len(), 1);
    let now = play.book.now;
    assert_eq!(play.book.text(now), "The light went out at nine.");
    assert!(play.to_chapter(now, By::Writer, "It was cold.", Some(14)));
    assert_eq!(
        play.book.text(now),
        "The light went\n\nIt was cold.\n\n out at nine."
    );
}

#[test]
fn a_question_beside_the_book_waits_for_the_answer_of_the_story() {
    let mut play = play(true);
    let chat = play.book.new_chat("");
    play.write("Jem opens the door.");
    let telling = play.ask().unwrap();
    assert!(play.talk(chat, "Who could stand there?", 0));
    assert!(!play.talk(chat, "And who else?", 0));
    assert!(play.ask().is_none());
    assert!(play.is_busy_at(Desk::Story) && play.is_busy_at(Desk::Chat(chat)));
    assert_eq!(play.desk_now(), Some(Desk::Story));
    play.answer(telling.number, GOOSE);
    let talking = play.ask().unwrap();
    assert_eq!(talking.job, Job::Talk);
    assert!(play.write("Jem waits.") && play.ask().is_none());
    assert_eq!(play.desk_now(), Some(Desk::Chat(chat)));
    play.answer(talking.number, "Rook, wet to the bone.");
    let reading = play.ask().unwrap();
    assert_eq!((reading.job, play.desk_now()), (Job::Read, None));
    assert!(play.is_busy_at(Desk::Story));
    play.answer(reading.number, &read());
    let telling = play.ask().unwrap();
    assert_eq!(telling.job, Job::Tell);
    play.answer(telling.number, RAIN);
    assert_eq!(play.book.pieces.len(), 4);
    assert_eq!(play.book.chat(chat).unwrap().pieces.len(), 2);
}

#[test]
fn a_stop_or_a_fault_ends_only_the_side_that_it_is_for() {
    let mut play = play(true);
    let chat = play.book.new_chat("");
    play.write("Jem opens the door.");
    let telling = play.ask().unwrap();
    play.talk(chat, "Who could stand there?", 0);
    play.fail(telling.number, false);
    assert_eq!(play.trouble, Some(Trouble::Silent));
    let talking = play.ask().unwrap();
    assert_eq!(talking.job, Job::Talk);
    play.write("Jem waits.");
    play.end_talk(chat, "Rook could. He is we");
    let pieces = &play.book.chat(chat).unwrap().pieces;
    assert_eq!(pieces[1].text, "Rook could.");
    assert_eq!(play.ask().unwrap().job, Job::Tell);
    play.stop_at(Desk::Story);
    assert!(!play.is_busy() && play.ask().is_none_or(|own| own.job != Job::Tell));
}

#[test]
fn ten_questions_leave_the_story_and_its_instructions_as_they_are() {
    let mut play = told();
    run(&mut play, &[]);
    let asked = |play: &mut Play| {
        play.go_on("");
        let question = play.ask().unwrap();
        play.stop();
        (question.system, question.turns, question.words)
    };
    let (before, text) = (asked(&mut play), play.book.text(play.book.now));
    let chat = play.book.new_chat("Planning");
    play.take_change();
    for count in 0..10 {
        assert!(play.talk(chat, &format!("Is a zebra {count} logical?"), 0));
        let question = play.ask().unwrap();
        play.answer(question.number, "A zebra needs grass [1.1].");
        assert_eq!(play.take_change(), Change::Quiet);
    }
    let answer = &play.book.chat(chat).unwrap().pieces[1].text;
    assert_eq!(answer, "A zebra needs grass [Chapter 1].");
    let after = asked(&mut play);
    assert_eq!((after.0.as_str(), &after.1), (before.0.as_str(), &before.1));
    assert!(!after.2.contains("zebra"));
    assert_eq!(play.book.text(play.book.now), text);
}

#[test]
fn a_turn_in_an_early_chapter_knows_nothing_of_the_later_ones() {
    let mut play = Play::new(quill_book::samples::long(), brief(), Chance::from(2));
    let first = play.book.chapters[0].id;
    play.book.go_to(first);
    play.write("Jem asks Tobin about the bridge.");
    let question = play.ask().unwrap();
    let text = format!("{}{:?}{}", question.system, question.turns, question.words);
    for (_, later) in quill_book::samples::LATER {
        assert!(!text.contains(later), "{later}: {text}");
    }
    assert!(text.contains("the ferryman"));
}

#[test]
fn what_stands_in_the_book_reaches_the_model() {
    let mut play = play(false);
    let book = &mut play.book;
    (book.genre.main, book.genre.more) = ("mystery".into(), vec!["romance".into()]);
    book.idea.idea = "A thief looks for her own name".into();
    let mut magic = Note::new(Kind::Magic, "Warmcraft", "Heat is moved by touch.");
    magic.extra = vec![("What it costs".into(), "The own warmth".into())];
    book.note(magic);
    let mut inn = Note::new(Kind::Place, "the old inn", "Smells of fish oil.");
    inn.extra = vec![("Who lives there".into(), "Mara and nobody else".into())];
    book.note(inn);
    let now = book.now;
    book.points = vec![
        quill_book::Point {
            id: 900,
            text: "Jem finds the list".into(),
            chapter: Some(now),
            ..Default::default()
        },
        quill_book::Point {
            id: 901,
            text: "The inn is sold".into(),
            ..Default::default()
        },
    ];
    book.stage.card_mut("Mara").unwrap().relations = vec![quill_book::Relation {
        to: "Jem".into(),
        text: "saw her steal once".into(),
        ..Default::default()
    }];
    play.write("Jem warms her hands.");
    let question = play.ask().unwrap();
    for part in [
        "It is romance as well",
        "The book: A thief looks for her own name.",
        "In this part: Jem finds the list.",
        "After that: The inn is sold.",
        "What it costs: The own warmth.",
        "To Jem: saw her steal once.",
    ] {
        assert!(
            question.system.contains(part),
            "{part}: {}",
            question.system
        );
    }
    let place =
        "Place now: the old inn. Smells of fish oil. Who lives there: Mara and nobody else.";
    assert!(question.words.contains(place), "{}", question.words);
}

fn long_play(words: usize) -> Play {
    let mut play = play(true);
    play.book.way.turns = Degree::High;
    play.way.lengths.set(Degree::High, words);
    play
}

const LONGER: &str = "Mara lifts the bucket off its hook and sets it below the leak. She dries both hands on a sack, walks around the counter and pulls the bolt across the back door.\n\n\"The road went under at noon,\" she says. \"Nobody comes from the south before Friday, and the ferryman took his boat home with him.\"\n\nTobin turns his cup upside down. Three brown drops run over the wood, and he counts them with a finger. Mara takes the cup from him, rinses it in cold water and hangs it on the lowest nail. Then she cuts a loaf in half, wraps one piece in paper and pushes it over to the far end. \"That is two coins. The bench is free until six.\"";

#[test]
fn a_long_turn_goes_on_until_it_is_long_enough() {
    let mut play = long_play(140);
    play.write("Jem opens the door.");
    let question = play.ask().unwrap();
    assert!(question.words.contains("about 168 words in two or three"));
    assert!(
        question
            .system
            .contains("Do not stop after the first answer.")
    );
    assert_eq!(play.shown("Mara nods. "), "Mara nods.");
    play.answer(question.number, GOOSE);
    assert_eq!((play.book.pieces.len(), play.shown("").as_str()), (1, ""));
    let next = play.ask().unwrap();
    assert_eq!((next.job, &next.system), (Job::Tell, &question.system));
    assert_eq!(play.shown(""), GOOSE);
    assert_eq!(play.shown("Mara nods. "), format!("{GOOSE}\n\nMara nods."));
    let said: Vec<&str> = next.turns.iter().map(|(_, text)| text.as_str()).collect();
    assert_eq!(said[said.len() - 2..], [question.words.as_str(), GOOSE]);
    assert!(next.words.contains("Your turn is not finished yet."));
    assert!(next.words.contains("End at a point where Jem can answer."));
    play.answer(next.number, LONGER);
    assert_eq!(play.book.pieces.len(), 2);
    assert_eq!(play.book.pieces[1].text, format!("{GOOSE}\n\n{LONGER}"));
}

#[test]
fn a_part_that_hands_over_too_early_goes_on_before_it() {
    let mut play = long_play(300);
    play.write("Jem opens the door.");
    let asks = format!("{LONGER}\n\nMara looks at the bag. \"And you? Where do you go?\"");
    let question = play.ask().unwrap();
    play.answer(question.number, &asks);
    let next = play.ask().unwrap();
    assert_eq!(
        play.shown(""),
        format!("{LONGER}\n\nMara looks at the bag.")
    );
    assert!(next.words.contains("nobody asks Jem anything"));
}

#[test]
fn a_stranger_whom_the_writer_speaks_to_is_played() {
    let mut play = play(false);
    play.write("Jem goes out to the gate. \"Who are you?\" she asks the man with the cart.");
    let scene = play.ask().unwrap();
    assert_eq!((scene.job, scene.can_leave), (Job::Scene, false));
    assert!(scene.words.contains("There before: Jem, Mara, Tobin"));
    let told = json!({"where": "at the gate of the inn", "moved": "yes", "to": "the man with the cart", "is": "a person"});
    play.answer(scene.number, &told.to_string());
    let question = play.ask().unwrap();
    assert_eq!(question.job, Job::Tell);
    for part in [
        "Jem is somewhere else now: at the gate of the inn.",
        "You play the man with the cart as well.",
        "the man with the cart answers this before anything else",
    ] {
        assert!(question.words.contains(part), "{part}: {}", question.words);
    }
    assert!(
        question
            .system
            .contains("the man with the cart answers the words")
    );
    let said = "The man lifts his cap. \"Coal. Nobody here pays for coal.\"";
    play.answer(question.number, said);
    assert_eq!(play.book.pieces[1].text, said);
    play.write("\"Then sell it to me,\" says Jem.");
    let reading = play.ask().unwrap();
    assert_eq!(reading.job, Job::Read);
    play.answer(reading.number, &read());
    let scene = play.ask().unwrap();
    assert_eq!(scene.job, Job::Scene);
    assert!(scene.words.contains("Tobin, the man with the cart"));
    play.fail(scene.number, false);
    let question = play.ask().unwrap();
    assert_eq!(question.job, Job::Tell);
    assert!(question.system.contains("Mara answers the words"));
}

#[test]
fn a_model_that_has_nothing_more_to_tell_ends_the_turn() {
    let mut play = long_play(500);
    play.write("Jem opens the door.");
    let away = "Jem runs away from it.";
    let jobs = run(&mut play, &[RAIN, "Mara nods.", away, away, "Mara nods."]);
    assert_eq!(jobs[..5], [Job::Tell; 5]);
    assert_eq!(jobs[5..], [Job::Read]);
    assert_eq!(play.book.pieces[1].text, RAIN);
    assert_eq!(play.trouble, None);
}

#[test]
fn a_part_that_is_refused_is_written_again_until_the_turn_is_long_enough() {
    let mut play = long_play(140);
    play.write("Jem opens the door.");
    let away = "Jem runs away from it.";
    let jobs = run(&mut play, &[GOOSE, away, away, away, LONGER]);
    assert_eq!(
        jobs[..6],
        [[Job::Tell; 5].as_slice(), &[Job::Read]].concat()
    );
    assert_eq!(play.book.pieces[1].text, format!("{GOOSE}\n\n{LONGER}"));
}

#[test]
fn of_a_part_only_the_sentences_that_are_wrong_are_left_out() {
    let mut play = long_play(140);
    play.write("Jem opens the door.");
    let part = format!("{GOOSE} {LONGER} Jem runs away from it.");
    let jobs = run(&mut play, &[GOOSE, &part]);
    assert_eq!(jobs[..3], [Job::Tell, Job::Tell, Job::Read]);
    assert_eq!(play.book.pieces[1].text, format!("{GOOSE}\n\n{LONGER}"));
}

const CLOSE: &str =
    "They kiss on the bed in the back room. Mara shivers, and her fingers are warm.";
const STAYS: &str = "The scene is intimate and it is not over.";
const NOTE: &str = "Stay in this scene and go on slowly";

fn close_play(mode: Mode) -> Play {
    let mut play = play(true);
    play.way.is_staying = true;
    play.book.set_adult(true);
    play.book.way.mode = mode;
    let note = |kind, text: &str| Note {
        kind,
        text: text.into(),
        is_pinned: true,
        ..Note::default()
    };
    play.book
        .note(note(Kind::Main, "The dam is about to break."));
    play.book.note(note(Kind::Thing, "The bed creaks."));
    play.book.add(By::Writer, CLOSE, Vec::new());
    play
}

fn asked(play: &mut Play, wish: &str) -> Question {
    play.go_on(wish);
    loop {
        let question = play.ask().unwrap();
        if question.job == Job::Tell {
            return question;
        }
        play.answer(question.number, &usual(&question, ""));
    }
}

#[test]
fn a_close_scene_goes_on_without_the_plot_until_the_writer_ends_it() {
    for mode in [Mode::Play, Mode::Help] {
        let mut play = close_play(mode);
        let question = asked(&mut play, "");
        assert!(question.system.contains(STAYS), "{}", question.system);
        assert!(question.system.contains(crate::prompts::LIMITS));
        assert!(question.words.contains(NOTE));
        let told = format!("{} {}", question.system, question.words);
        assert!(told.contains("The bed creaks.") && !told.contains("The dam"));

        let mut play = close_play(mode);
        let question = asked(&mut play, "the next morning, at breakfast");
        let told = format!("{} {}", question.system, question.words);
        assert!(!told.contains(STAYS) && !told.contains(NOTE));
        assert!(told.contains("The dam is about to break."));

        let mut play = close_play(mode);
        play.way.is_staying = false;
        assert!(!asked(&mut play, "").system.contains(STAYS));
    }
}

#[test]
fn a_piece_that_leaves_the_close_scene_is_cut_before_it_leaves() {
    let mut play = close_play(Mode::Help);
    let question = asked(&mut play, "");
    let stays = "Mara pulls the blanket over both of them and laughs about the cold. \"Closer,\" she says, and she means it.";
    let leaves = "Hours later the dam breaks. The water comes.";
    play.answer(question.number, &format!("{stays} {leaves}"));
    while let Some(question) = play.ask() {
        play.answer(question.number, &usual(&question, ""));
    }
    assert_eq!(play.book.pieces.last().unwrap().text, stays);
}

#[test]
fn a_thought_about_the_plot_is_left_out_of_a_close_scene() {
    let mut play = close_play(Mode::Help);
    let question = asked(&mut play, "");
    let stays = "Mara pulls the blanket over both of them and laughs about the cold.";
    let strays = "She thinks of the dam that is about to break.";
    let more = "\"Closer,\" she says, and she means it.";
    play.answer(question.number, &format!("{stays} {strays} {more}"));
    while let Some(question) = play.ask() {
        play.answer(question.number, &usual(&question, ""));
    }
    let last = &play.book.pieces.last().unwrap().text;
    assert_eq!(*last, format!("{stays} {more}"));
}

#[test]
fn how_openly_a_close_scene_is_told_is_a_setting() {
    for (openness, words, end) in [
        (Degree::Low, "told softly", false),
        (Degree::Middle, "as openly as in the text before", false),
        (Degree::High, "explicitly and with every detail", true),
    ] {
        let mut play = close_play(Mode::Help);
        play.way.openness = openness;
        let question = asked(&mut play, "");
        assert!(question.system.contains(words), "{}", question.system);
        assert_eq!(question.words.contains("Explicit, with every detail."), end);
        play.way.is_staying = false;
        assert!(asked(&mut play, "").system.contains(words));
        play.book.set_adult(false);
        assert!(!asked(&mut play, "").system.contains(words));
    }
}

#[test]
fn an_answer_about_something_else_is_asked_again_in_a_close_scene() {
    let mut play = close_play(Mode::Help);
    play.way.openness = Degree::High;
    play.way.lengths = Lengths::default();
    let question = asked(&mut play, "");
    let away = "The road to the mill is long and full of holes. ".repeat(8);
    play.answer(question.number, &away);
    let question = play.ask().unwrap();
    assert_eq!(question.job, Job::Tell);
    assert!(question.words.contains("only hinted at the scene"));
}

#[test]
fn in_a_book_of_erotica_such_scenes_are_the_main_matter() {
    let mut play = bare_play();
    play.book.genre.main = quill_book::genre::EROTICA.into();
    play.go_on("Anna and Corin meet at the lake");
    let system = play.ask().unwrap().system;
    assert!(system.contains("the main matter of this book") && !system.contains("decided by"));
    let mut play = bare_play();
    play.go_on("smut with Anna and Corin");
    let place = play.ask().unwrap();
    assert_eq!(place.job, Job::Place);
    play.answer(place.number, "{}");
    let question = play.ask().unwrap();
    assert!(question.system.contains(STAYS) && question.words.contains("The story begins here: "));
}

fn bare_play() -> Play {
    let mut play = Play::new(Book::new("Bare"), brief(), Chance::from(3));
    play.way.is_staying = true;
    play.book.new_chapter("");
    play.book.set_adult(true);
    play.book.way.mode = Mode::Help;
    play
}

#[test]
fn a_scene_of_people_without_cards_is_not_steered_away() {
    let mut play = bare_play();
    play.go_on("Anna and Corin meet at the lake");
    let question = play.ask().unwrap();
    assert_eq!(question.job, Job::Tell);
    assert!(question.system.contains("decided by the author alone"));
    let text = "Anna and Corin undress at the lake and swim out to the small island.";
    play.answer(question.number, text);
    let judge = play.ask().unwrap();
    assert_eq!(judge.job, Job::Judge);
    let fine = json!({"sexual": true, "young": false, "real": false});
    play.answer(judge.number, &fine.to_string());
    assert_eq!(play.book.pieces.last().unwrap().text, text);
}

#[test]
fn a_missing_age_is_found_before_the_scene_goes_on() {
    let mut play = bare_play();
    play.book.add(
        By::Mate,
        "Anna and Corin kiss on the bed. Anna shivers, and her fingers are warm.",
        Vec::new(),
    );
    for name in ["Anna", "Corin"] {
        play.book.stage.add(Card::new(name, Owner::Shared));
    }
    play.go_on("");
    let mut jobs = Vec::new();
    let question = loop {
        let question = play.ask().unwrap();
        jobs.push(question.job);
        if question.job == Job::Tell {
            break question;
        }
        let answer = match question.job {
            Job::Card => json!({"age": 31}).to_string(),
            _ => usual(&question, ""),
        };
        play.answer(question.number, &answer);
    };
    assert_eq!(jobs.iter().filter(|job| **job == Job::Card).count(), 2);
    assert!(
        question.system.contains("it is not over"),
        "{}",
        question.system
    );
}

#[test]
fn the_writer_is_asked_for_an_age_that_only_the_writer_knows() {
    let mut play = bare_play();
    play.book.add(
        By::Writer,
        "Anna and Corin kiss on the bed. Anna shivers, and her fingers are warm.",
        Vec::new(),
    );
    play.book.stage.add(Card {
        age: Some(40),
        ..Card::new("Corin", Owner::Shared)
    });
    play.book.stage.add(Card::new("Anna", Owner::Shared));
    play.go_on("");
    while let Some(question) = play.ask() {
        assert_ne!(question.job, Job::Tell);
        play.answer(question.number, &usual(&question, ""));
    }
    assert_eq!(play.trouble, Some(Trouble::Ages(vec!["Anna".into()])));
    play.trouble = None;
    play.change("Anna", Field::Age, "29");
    assert!(asked(&mut play, "").system.contains("it is not over"));
}

#[test]
fn a_stop_keeps_what_was_told_in_the_parts_before() {
    let mut play = long_play(500);
    play.write("Jem opens the door.");
    let question = play.ask().unwrap();
    play.answer(question.number, GOOSE);
    play.ask().unwrap();
    let shown = play.shown("Jem runs");
    play.end_here(&shown);
    assert_eq!(play.book.pieces[1].text, GOOSE);
    assert!(!play.is_writing());
}

#[test]
fn a_short_turn_is_written_at_once_and_a_medium_one_goes_on_if_most_is_missing() {
    let told = |words: usize, pieces: &[&str]| {
        let mut play = long_play(words);
        play.write("Jem opens the door.");
        (run(&mut play, pieces), play.book.pieces[1].text.clone())
    };
    assert_eq!(told(30, &[RAIN]), (vec![Job::Tell, Job::Read], RAIN.into()));
    let (jobs, text) = told(60, &[RAIN, LONGER]);
    assert_eq!(jobs, [Job::Tell, Job::Tell, Job::Read]);
    assert!(
        text.starts_with(RAIN) && text.len() > RAIN.len() + 100,
        "{text}"
    );
}

#[test]
fn a_question_gets_the_newest_lines_and_the_note_that_fits() {
    let mut play = Play::new(quill_book::samples::long(), brief(), Chance::from(2));
    let chat = play.book.new_chat("Tobin");
    let mut ask = |words: &str, chapter: usize| {
        let at = play.book.chapters[chapter].id;
        assert!(play.talk(chat, words, at));
        let question = play.ask().unwrap();
        assert_eq!(question.job, Job::Talk);
        assert!(
            question
                .words
                .ends_with(&format!("The author asks: {words}"))
        );
        play.answer(question.number, "The book does not say.");
        question
    };
    let dead = ask("How is Tobin doing?", 15);
    let (_, newest) = dead
        .words
        .split_once("The newest line with Tobin tells how it is now:\n")
        .unwrap();
    assert!(newest.starts_with("[15.1] In the evening Tobin is dead."));
    assert!(newest.contains("Older lines with Tobin"));
    assert!(newest.contains("who has died is dead"));
    let early = ask("How is Tobin doing?", 4);
    assert!(!early.words.contains("Tobin is dead"));
    assert!(early.words.contains("say that the book does not say it"));
    let ideas = ask("Give me three ideas for Tobin.", 15);
    assert!(
        ideas
            .words
            .contains("The ideas are told in a sentence or two")
    );
    assert!(ideas.heat > dead.heat);
    let none = ask("What is the ideal day for a feast?", 15);
    assert!((none.heat - dead.heat).abs() < f32::EPSILON);
    assert!(!none.words.contains("The newest line with"));
}

const BENCH: &str = "Jem = on the bench by the stove, holds a cup";
const COAT: &str = "Jem = boots on; coat off, on the hook";

fn noted(now: &[&str], clothes: &[&str]) -> String {
    let mut value: serde_json::Value = serde_json::from_str(&read()).unwrap();
    (value["now"], value["clothes"]) = (json!(now), json!(clothes));
    value.to_string()
}

#[test]
fn how_everybody_stands_is_noted_and_told_before_the_next_answer() {
    let mut play = play(true);
    play.write("Jem takes off her coat and sits down by the stove.");
    let telling = play.ask().unwrap();
    assert!(!telling.words.contains("How it is now"));
    play.answer(telling.number, GOOSE);
    play.write("Jem waits.");
    let reading = play.ask().unwrap();
    assert_eq!(reading.job, Job::Read);
    assert!(!reading.words.contains("How it was before"));
    let nobody = "Rook = in the river";
    let told = noted(&[BENCH, nobody, "Mara", "Mara: "], &[COAT, nobody]);
    play.answer(reading.number, &told);
    let known = [
        "Jem: on the bench by the stove, holds a cup",
        "Jem, clothes: boots on; coat off, on the hook",
    ];
    assert_eq!(play.book.pieces.last().unwrap().now, known);
    let known = known.join("; ");
    let telling = play.ask().unwrap();
    assert_eq!(telling.job, Job::Tell);
    let wanted = format!("How it is now, before your piece: {known}. What has happened stays so");
    assert!(telling.words.contains(&wanted), "{}", telling.words);
    play.answer(telling.number, RAIN);
    let reading = play.ask().unwrap();
    let wanted = format!("How it was before the piece: {known}\n");
    assert!(reading.words.contains(&wanted), "{}", reading.words);
    play.answer(reading.number, &noted(&["Jem = at the door"], &[]));
    assert_eq!(
        crate::known::stands(&play.book),
        [
            "Jem: at the door",
            "Jem, clothes: boots on; coat off, on the hook"
        ]
    );
    let chapter = play.book.new_chapter("Two");
    play.book.play_in(chapter);
    assert!(crate::known::stands(&play.book).is_empty());
}

#[test]
fn a_reading_that_fails_does_not_hold_up_the_answer() {
    let mut play = play(true);
    play.write("Jem opens the door.");
    let telling = play.ask().unwrap();
    play.answer(telling.number, GOOSE);
    play.write("Jem waits.");
    let reading = play.ask().unwrap();
    assert_eq!(reading.job, Job::Read);
    play.fail(reading.number, false);
    assert_eq!(play.ask().unwrap().job, Job::Tell);
}

fn stale_play() -> Play {
    let mut play = play(false);
    play.stale = crate::stale::Stale::default();
    play
}

const WORN: &str = "Mara puts a bucket under the hole. A shiver runs down her spine. \"It drinks more than you,\" she says, her voice barely above a whisper.";

#[test]
fn worn_sentences_are_told_anew_and_the_rest_stays() {
    let mut play = stale_play();
    play.write("Jem opens the door.");
    let telling = play.ask().unwrap();
    play.answer(telling.number, WORN);
    let mending = play.ask().unwrap();
    assert_eq!(mending.job, Job::Mend);
    assert_eq!(mending.system, telling.system);
    assert_eq!(mending.turns.last().unwrap().1, WORN);
    assert!(mending.words.contains("1. A shiver runs down her spine."));
    assert_eq!(play.shown("{\"1\": \"She"), WORN);
    assert!(play.is_writing() && play.is_busy_at(Desk::Story));
    let new = json!({
        "1": "The drops are so cold that she swears.",
        "2": "\"It drinks more than you,\" she says into the bucket.",
    });
    play.answer(mending.number, &new.to_string());
    assert!(!play.is_writing());
    assert_eq!(
        play.book.pieces.last().unwrap().text,
        "Mara puts a bucket under the hole. The drops are so cold that she swears. \"It drinks more than you,\" she says into the bucket."
    );
}

#[test]
fn a_new_sentence_does_not_bring_its_neighbours_with_it() {
    let mut play = stale_play();
    play.write("Jem opens the door.");
    let telling = play.ask().unwrap();
    play.answer(telling.number, WORN);
    let mending = play.ask().unwrap();
    let new = json!({
        "1": "Mara puts a bucket under the hole. The drops are so cold that she swears.",
        "2": "\"It drinks more than you,\" she says into the bucket.",
    });
    play.answer(mending.number, &new.to_string());
    while let Some(question) = play.ask().filter(|question| question.job == Job::Mend) {
        play.answer(question.number, &new.to_string());
    }
    let text = &play.book.pieces.last().unwrap().text;
    assert_eq!(text.matches("Mara puts a bucket").count(), 1, "{text}");
    assert!(text.contains("into the bucket"));
}

#[test]
fn a_sentence_that_stays_worn_is_left_out_and_speech_is_kept() {
    let mut play = stale_play();
    play.write("Jem opens the door.");
    let telling = play.ask().unwrap();
    play.answer(telling.number, WORN);
    for answer in [
        json!({"1": "Chills race down her spine.", "2": "Jem screams."}),
        json!({"1": "", "2": "?"}),
    ] {
        let mending = play.ask().unwrap();
        assert_eq!(mending.job, Job::Mend);
        play.answer(mending.number, &answer.to_string());
    }
    let last = play.book.pieces.last().unwrap();
    assert_eq!((last.by, last.text.contains("spine")), (By::Mate, false));
    assert!(last.text.contains("barely above a whisper"));
    play.write("Jem laughs.");
    let next = loop {
        let question = play.ask().unwrap();
        if question.job == Job::Tell {
            break question;
        }
        play.answer(question.number, &usual(&question, ""));
    };
    assert!(
        next.words
            .contains("Worn out, find something else for it: barely above a whisper")
    );
}

#[test]
fn a_stop_or_a_failure_while_mending_keeps_the_answer() {
    for is_stopped in [true, false] {
        let mut play = stale_play();
        play.write("Jem opens the door.");
        let telling = play.ask().unwrap();
        play.answer(telling.number, WORN);
        let mending = play.ask().unwrap();
        if is_stopped {
            play.end_here(WORN);
        } else {
            play.fail(mending.number, false);
        }
        assert!(!play.is_writing() && play.trouble.is_none());
        let last = play.book.pieces.last().unwrap();
        assert!(last.text.starts_with("Mara puts a bucket under the hole."));
        assert!(!last.text.contains("spine"));
    }
}

#[test]
fn a_book_without_a_place_begins_somewhere_particular() {
    let mut play = Play::new(Book::new("Bare"), brief(), Chance::from(3));
    play.book.new_chapter("");
    play.book.way.mode = Mode::Help;
    play.go_on("Anna meets Corin");
    let placing = play.ask().unwrap();
    assert_eq!(placing.job, Job::Place);
    play.answer(
        placing.number,
        &json!({"word": "", "where": ""}).to_string(),
    );
    let question = play.ask().unwrap();
    assert!(question.words.contains("The author has named no place."));
    play.answer(question.number, "Anna holds the ladder, and Corin climbs.");
    play.go_on("They quarrel");
    let next = loop {
        let question = play.ask().unwrap();
        if question.job == Job::Tell {
            break question;
        }
        play.answer(question.number, &usual(&question, ""));
    };
    assert!(!next.words.contains("named no place"));
}

#[test]
fn a_wish_that_points_to_a_place_begins_there() {
    for (is_failed, lead) in [
        (
            false,
            "The story begins at this place, and the first sentences show it: a quay in the fog.",
        ),
        (true, "The author has named no place."),
    ] {
        let mut play = Play::new(Book::new("Bare"), brief(), Chance::from(3));
        play.book.new_chapter("");
        play.book.way.mode = Mode::Help;
        play.go_on("A customs officer finds a boat without a crew");
        let placing = play.ask().unwrap();
        assert_eq!(placing.job, Job::Place);
        assert!(placing.words.contains("finds a boat without a crew"));
        assert!(play.is_writing() && play.is_busy_at(Desk::Story));
        if is_failed {
            play.fail(placing.number, false);
        } else {
            let found = json!({"word": "boat", "where": "a quay in the fog"});
            play.answer(placing.number, &found.to_string());
        }
        let question = play.ask().unwrap();
        assert_eq!(question.job, Job::Tell);
        assert!(question.words.contains(lead), "{}", question.words);
        assert!(play.trouble.is_none());
    }
}

#[test]
fn words_that_the_story_had_before_are_told_anew_once() {
    let mut play = stale_play();
    play.book.way.mode = Mode::Help;
    let old = "Mara looks around the crowded kitchen again. The kettle sings.";
    play.book.add(By::Mate, old, Vec::new());
    play.go_on("");
    let text = "The dog barks. Tobin looks around the crowded kitchen, counts the four cups on the shelf and takes the blue one. Outside a cart stops.";
    let mending = loop {
        let question = play.ask().unwrap();
        match question.job {
            Job::Mend => break question,
            Job::Tell => play.answer(question.number, text),
            _ => play.answer(question.number, &usual(&question, "")),
        }
    };
    assert!(
        mending
            .words
            .contains("1. Tobin looks around the crowded kitchen, counts")
    );
    play.answer(
        mending.number,
        &json!({"1": "Tobin looks around the crowded kitchen, counts the four cups on the shelf and takes the blue one."}).to_string(),
    );
    assert!(!play.is_writing(), "it is not asked twice");
    assert_eq!(play.book.pieces.last().unwrap().text, text);
}

#[test]
fn an_errand_waits_for_the_questions_of_the_writer() {
    let mut play = play(false);
    let errand = Errand::new(("s".into(), "w".into(), Form::default()), 90);
    play.send(errand.clone());
    let question = play.ask().unwrap();
    assert_eq!((question.job, question.length), (Job::Check, 90));
    assert!(!play.is_busy() && play.desk_now().is_none());
    assert!(play.write("Jem opens the door."));
    assert_eq!(play.number(), None);
    let next = play.ask().unwrap();
    assert_eq!(next.job, Job::Tell);
    play.answer(question.number, "{\"a\": 1}");
    assert_eq!(play.take_brought(), None);
    play.answer(next.number, GOOSE);
    let question = play.ask().unwrap();
    assert_eq!(question.job, Job::Check);
    play.answer(question.number, "{\"a\": 1}");
    assert_eq!(play.take_brought(), Some(Some(json!({"a": 1}))));
    assert!(!play.has_errand());
    play.send(errand);
    let question = play.ask().unwrap();
    play.fail(question.number, false);
    assert_eq!(play.take_brought(), Some(None));
    assert_eq!(play.trouble, None);
}

#[test]
fn the_dead_are_named_and_not_chosen_to_speak() {
    for is_hosted in [true, false] {
        let mut play = play(is_hosted);
        let own = play.book.stage.own().unwrap().name.clone();
        play.write("Jem opens the door.");
        let telling = play.ask().unwrap();
        assert!(!telling.words.contains("Dead: "));
        play.answer(telling.number, GOOSE);
        let reading = play.ask().unwrap();
        let mut value: serde_json::Value = serde_json::from_str(&read()).unwrap();
        value["happened"] = json!("Jem finds Tobin dead behind the door.");
        play.book.stage.add(Card::new("Tobin", Owner::Shared));
        play.answer(reading.number, &value.to_string());
        let tobin = play.book.stage.card_mut("Tobin").unwrap();
        (tobin.is_here, tobin.last) = (true, 0);
        for _ in 0..12 {
            play.write("Jem looks at Tobin and waits.");
            let telling = play.ask().unwrap();
            assert!(
                telling
                    .words
                    .contains("Dead: Tobin. Who is dead stays dead")
            );
            let turn = &play.round.as_ref().unwrap().turn;
            assert!(!turn.speakers.contains(&"Tobin".to_owned()));
            assert!(turn.speakers.contains(&own));
            play.stop();
        }
    }
}

#[test]
fn a_story_that_is_begun_again_does_not_stay_in_the_old_place() {
    for (is_adult, wish) in [
        (false, "Anna meets Corin."),
        (
            true,
            "Anna and Corin kiss on the bed, Anna shivers, and they have sex.",
        ),
    ] {
        let mut play = bare_play();
        play.book.set_adult(is_adult);
        play.way.is_staying = true;
        play.book.stage.place = "The castle library".into();
        play.go_on(wish);
        let question = loop {
            let question = play.ask().unwrap();
            if question.job == Job::Tell {
                break question;
            }
            play.answer(question.number, "{}");
        };
        let all = format!("{}{}", question.system, question.words);
        assert!(!all.contains("castle library"), "{all}");
        assert!(all.contains("The story begins here: "), "{all}");
    }
}

#[test]
fn nobody_walks_into_a_close_scene() {
    let mut play = close_play(Mode::Play);
    let mut olive = Card::new("Olive", Owner::Shared);
    (olive.is_here, olive.who) = (false, "a silent partner".into());
    play.book.stage.add(olive);
    let mut unnamed = Card::new("New character", Owner::Shared);
    unnamed.is_kept = true;
    play.book.stage.add(unnamed);
    play.book.stage.card_mut("Tobin").unwrap().is_here = false;
    play.book
        .add(By::Writer, "Jem begins a new kiss.", Vec::new());
    let question = asked(&mut play, "");
    let told = format!("{} {}", question.system, question.words);
    assert!(
        told.contains("Only Jem and Mara are there. Nobody else is in the place"),
        "{told}"
    );
    for name in ["Olive", "New character", "Tobin"] {
        assert!(!told.contains(name), "{name}: {told}");
    }
    let stays = "Mara pulls the blanket over both of them and laughs about the cold. \"Closer,\" she says, and she means it.";
    let comes = "Across the room, Olive looks up from her book. She shakes her head.";
    play.answer(question.number, &format!("{stays}\n\n{comes}"));
    while let Some(question) = play.ask() {
        play.answer(question.number, &usual(&question, ""));
    }
    assert_eq!(play.book.pieces.last().unwrap().text, stays);
    let card = play.book.stage.card("New character").unwrap();
    assert!(!card.is_here && !card.is_filled);
}

#[test]
fn whoever_the_writer_brings_in_is_there() {
    let mut play = close_play(Mode::Play);
    play.book.stage.card_mut("Tobin").unwrap().is_here = false;
    play.book
        .add(By::Writer, "Tobin comes in and stares.", Vec::new());
    let question = asked(&mut play, "");
    let told = format!("{} {}", question.system, question.words);
    assert!(told.contains("Tobin"), "{told}");
    let text = "Tobin turns to the wall and says that he has seen nothing at all.";
    play.answer(question.number, text);
    assert_eq!(play.book.pieces.last().unwrap().text, text);
}

#[test]
fn what_the_first_line_settled_reaches_every_later_answer() {
    let mut play = play(false);
    let first = "It is early morning, just after the shop opened.";
    play.book.add(By::Writer, first, Vec::new());
    for _ in 0..9 {
        play.book
            .add(By::Mate, "Mara puts a cup on the shelf.", Vec::new());
        play.book.add(By::Writer, "Jem turns a page.", Vec::new());
    }
    let question = asked(&mut play, "");
    let (_, notes) = question.words.split_once("NOTES FOR YOU").unwrap();
    assert!(notes.contains(first), "{notes}");
    let late = "Mara looks at the clock. \"The shop opens in an hour,\" she says. She wipes the counter and puts the cups in a row.";
    play.answer(question.number, late);
    while let Some(question) = play.ask() {
        play.answer(question.number, &usual(&question, ""));
    }
    let last = &play.book.pieces.last().unwrap().text;
    assert!(
        !last.contains("opens in an hour") && last.contains("wipes"),
        "{last}"
    );
}

#[test]
fn new_people_come_only_as_often_as_it_was_chosen() {
    for (guests, range) in [(Guests::Never, 0..=0), (Guests::Often, 12..=14)] {
        let mut play = play(false);
        play.book.way.guests = guests;
        play.book.stage.card_mut("Tobin").unwrap().is_here = false;
        play.book.add(By::Writer, "Jem sits down.", Vec::new());
        let mut came = 0;
        for _ in 0..40 {
            let question = asked(&mut play, "");
            let comes = question.words.contains("comes into the scene");
            came += usize::from(comes);
            let is_closed = question
                .system
                .contains("Only the other writer brings people in.");
            assert_eq!(is_closed, !comes);
            play.stop();
            play.book.add(By::Mate, "Mara nods.", Vec::new());
            play.book.add(By::Writer, "Jem nods.", Vec::new());
        }
        assert!(range.contains(&came), "{guests:?}: {came}");
        let mut close = close_play(Mode::Play);
        close.book.way.guests = guests;
        for _ in 0..20 {
            let question = asked(&mut close, "");
            assert!(!question.words.contains("comes into the scene"));
            close.stop();
        }
    }
}

#[test]
fn somebody_who_turns_up_uninvited_is_told_away() {
    let mut play = play(false);
    play.book.stage.card_mut("Tobin").unwrap().is_here = false;
    play.book.add(By::Writer, "Jem sits down.", Vec::new());
    let question = asked(&mut play, "");
    let text = "Mara puts a bowl on the table and wipes her hands on the towel. \"Eat,\" she says, \"before it is cold.\"";
    play.answer(
        question.number,
        &format!("{text}\n\nTobin comes down the stairs."),
    );
    assert_eq!(play.book.pieces.last().unwrap().text, text);
}

#[test]
fn a_line_that_the_book_does_not_have_is_not_quoted() {
    let mut play = play(false);
    let first = "its early morning just after the shop opened, Jem has some coffee";
    play.book.add(By::Writer, first, Vec::new());
    let chat = play.book.new_chat("");
    let wrong =
        "It is: \"The bell above the door chimed softly as Jem stepped into the bookstore.\"";
    play.book.say(chat, By::Writer, "what is the first line?");
    play.book.say(chat, By::Mate, wrong);
    let now = play.book.now;
    play.talk(chat, "please check the first line again", now);
    let question = play.ask().unwrap();
    let messages = format!("{:?}", question.messages());
    assert!(!messages.contains("The bell above the door"), "{messages}");
    assert!(question.words.contains(first));
    play.answer(question.number, wrong);
    let question = play.ask().unwrap();
    assert_eq!(question.job, Job::Talk);
    assert!(
        question
            .words
            .contains("These words do not stand in the book")
    );
    let right = format!("It is: \"{first}\"");
    play.answer(question.number, &right);
    let pieces = &play.book.chat(chat).unwrap().pieces;
    assert_eq!((pieces.len(), pieces[3].text.as_str()), (4, right.as_str()));
    play.talk(chat, "and the first line says it is open?", now);
    let question = play.ask().unwrap();
    let (lines, rest) = question
        .words
        .split_once("There in the last scene")
        .unwrap();
    assert!(lines.contains(first) && rest.contains("The story has settled this"));
    play.answer(
        question.number,
        &right.replace("its early", "It\u{2019}s early"),
    );
    assert_eq!(play.book.chat(chat).unwrap().pieces.len(), 6);
}
