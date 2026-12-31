use super::*;
use crate::ask::{Job, Question};
use quill_book::book::Pronoun;
use quill_book::chats::Desk;
use quill_book::notes::Kind;
use quill_book::samples::book;
use serde_json::json;

fn play(is_large: bool) -> Play {
    Play::new(book(), Way { is_large }, Chance::from(2))
}

fn read() -> String {
    json!({"happened": "Something happened to Jem.", "place": "the old inn", "new": [], "here": ["Jem", "Mara"], "left": [], "open": "", "mood": "tense"}).to_string()
}

fn usual(question: &Question, piece: &str) -> String {
    match question.job {
        Job::Tell => piece.to_owned(),
        Job::Read => read(),
        Job::Plan => {
            json!({"open": "What is it?", "event": "A goose sits in the box."}).to_string()
        }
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
    assert_eq!(jobs, [Job::Read, Job::Plan, Job::Tell, Job::Read]);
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
        [Job::Tell, Job::Tell, Job::Read]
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
    play.go_on("");
    assert_eq!(play.ask().unwrap().job, Job::Tell);
}

#[test]
fn a_co_writer_goes_on_with_the_text_and_may_move_everybody() {
    let mut play = play(false);
    play.book.way.mode = quill_book::Mode::Help;
    play.book.genre.main = "horror".into();
    play.write("Jem opens the door.");
    let question = play.ask().unwrap();
    play.answer(question.number, &read());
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
    let jobs = [play.ask().unwrap(), {
        play.answer(1, &read());
        play.ask().unwrap()
    }];
    assert_eq!(jobs[1].job, Job::Plan);
    let names = jobs[1].form.as_ref().unwrap().schema();
    let names = names["properties"].as_object().unwrap();
    assert!(names.contains_key("Tobin") && !names.contains_key("Mara"));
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
    play.way.is_large = true;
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
    assert!(question.words.contains("Let the scene end"));
    play.answer(question.number, RAIN);
    assert_eq!(play.book.pieces[1].text, RAIN);
    assert!(!play.book.pieces[1].is_intimate);
}

#[test]
fn a_new_story_makes_its_cards_by_itself() {
    let answers = ["Jem, a thief", "", "", ""];
    let mut play = Play::new(Book::new("a"), Way::default(), Chance::from(1));
    play.begin(answers);
    assert!(play.is_starting());
    let jobs = run(&mut play, &[]);
    assert_eq!(jobs, [Job::Start]);
    assert_eq!(play.book.stage.cast.len(), 2);
    play.go_on("");
    let jobs = run(
        &mut play,
        &["The rain comes in through the roof, and nobody minds it."],
    );
    assert_eq!(jobs, [Job::Card, Job::Plan, Job::Tell, Job::Read]);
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
    assert!(play.talk(chat, "What could the goose want?"));
    let question = play.ask().unwrap();
    assert_eq!(
        (question.job, question.words.as_str()),
        (Job::Talk, "What could the goose want?")
    );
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
fn a_book_begins_with_a_talk_and_without_a_chapter() {
    let mut play = Play::new(Book::new("a"), Way { is_large: true }, Chance::from(1));
    let chat = play.book.new_chat("Planning");
    play.talk(chat, "A book about a lighthouse.");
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
