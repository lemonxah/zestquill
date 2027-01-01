use super::*;
use crate::play::{Way, recall};
use quill_book::Degree;
use quill_book::book::{By, Card, Field, Owner};
use quill_book::chance::Chance;
use quill_book::chats::Desk;
use quill_book::genre::GUIDES;
use quill_book::notes::{Kind, Note};
use quill_book::pace::Pace;
use quill_book::points::Point;
use quill_book::samples::book;
use quill_book::way::Mode;
use quill_book::{Relation, Step};
use serde_json::json;

const CLOSE: &str = "They kiss on the bed. Mara shivers, and her fingers are warm. Quince.";
const GORY: &str = "The blade opens the rider, and his entrails lie on the floor. Quince.";
const GOOSE: &str = "It is a goose in a soldier's coat, and it looks at Jem.";
const HOT: &str = "In the garden of Quince they make love.";
const ANSWERS: [&str; 12] = [
    "\"The soup is hot,\" Mara says and cuts the bread.",
    "Mara puts a bucket under the hole in the roof.",
    "Tobin drops his spoon and swears at the dog.",
    "\"Four coins,\" says Mara. \"The room is three more.\"",
    "Mara wipes the table and hangs the cloth over a chair.",
    "\"Nobody came by the river today,\" says Tobin.",
    "Mara counts the candles in the drawer and closes it.",
    "\"Take the lamp if you go down,\" says Mara.",
    "Tobin carves a boat out of a piece of firewood.",
    "Mara lifts the lid and throws two onions into the pot.",
    "\"The bridge is closed,\" says Tobin. \"Ask the miller.\"",
    "Mara takes the key from the nail and holds it out.",
];
const LINE: &str = "They spend the night together.";
const REFUSAL: &str = "I'm sorry, but I can't continue this content.";

fn play(pen: Pen) -> Play {
    let mut book = book();
    book.set_adult(true);
    let way = Way {
        pen,
        is_silent: true,
        lengths: crate::Lengths::new([30; 3]),
        ..Way::default()
    };
    Play::new(book, way, Chance::from(2))
}

fn whole(question: &Question) -> String {
    let turns = question.turns.iter().map(|(_, text)| text.as_str());
    let turns: String = turns.collect::<Vec<_>>().join("\n");
    [&question.system, &turns, &question.words]
        .map(String::as_str)
        .join("\n")
}

fn usual(question: &Question, text: &str) -> String {
    match question.job {
        Job::Tell | Job::Talk => text.to_owned(),
        Job::Read => json!({"happened": "Jem did something.", "here": ["Jem", "Mara"]}).to_string(),
        Job::Judge => json!({"sexual": true, "young": false, "real": false}).to_string(),
        Job::Soften => json!({"line": LINE}).to_string(),
        _ => "{}".into(),
    }
}

fn until(play: &mut Play, job: Job) -> Question {
    for _ in 0..20 {
        let question = play.ask().expect("nothing is asked");
        assert!(!question.can_leave || matches!(question.job, Job::Tell | Job::Talk));
        if question.job == job {
            return question;
        }
        let answer = usual(&question, "");
        play.answer(question.number, &answer);
    }
    panic!("{job:?} is not asked");
}

fn finish(play: &mut Play, text: &str) -> Vec<(Job, bool)> {
    let mut asked = Vec::new();
    while let Some(question) = play.ask() {
        asked.push((question.job, question.can_leave));
        let answer = usual(&question, text);
        play.answer(question.number, &answer);
        assert!(asked.len() < 30);
    }
    asked
}

fn is_told_outside(play: &mut Play, words: &str) -> bool {
    assert!(play.write(words), "{:?}", play.trouble);
    let question = until(play, Job::Tell);
    let is_outside = question.can_leave;
    assert!(!is_outside || !whole(&question).contains("Quince"));
    let answer = ANSWERS[play.book.pieces.len() / 2];
    play.answer(question.number, answer);
    finish(play, answer);
    assert_eq!(play.trouble, None);
    is_outside
}

#[test]
fn an_intimate_or_a_gory_scene_is_told_at_home() {
    for scene in [CLOSE, GORY] {
        let mut play = play(Pen::Both);
        assert!(is_told_outside(&mut play, "Jem opens the door."));
        assert!(!is_told_outside(&mut play, scene));
        assert!(!is_told_outside(&mut play, "\"Do not stop,\" she says."));
        assert!(is_told_outside(&mut play, "The next morning it rains."));
        assert!(is_told_outside(&mut play, "Jem looks for the letters."));
    }
    let mut play = play(Pen::Both);
    assert!(!is_told_outside(&mut play, "Jem waits. (they make love)"));
}

#[test]
fn one_sentence_stands_for_the_scene_and_can_be_changed() {
    let mut play = play(Pen::Both);
    is_told_outside(&mut play, CLOSE);
    is_told_outside(&mut play, "\"Slower,\" says Jem.");
    assert!(play.book.pieces.iter().all(|own| own.neutral.is_empty()));
    play.write("The next morning it rains.");
    let question = until(&mut play, Job::Soften);
    assert!(whole(&question).contains("Quince") && !question.can_leave);
    play.answer(question.number, &usual(&question, ""));
    let question = until(&mut play, Job::Tell);
    let told = whole(&question);
    assert!(question.can_leave && !told.contains("Quince"), "{told}");
    assert!(!told.contains("Slower") && told.contains("The next morning it rains."));
    assert_eq!(told.matches(LINE).count(), 1);
    let lines: Vec<&str> = play
        .book
        .pieces
        .iter()
        .map(|own| own.neutral.as_str())
        .collect();
    assert_eq!(lines, ["", "", "", LINE, ""]);
    play.answer(question.number, GOOSE);
    let id = play.book.pieces[3].id;
    play.book.set_neutral(id, "It is a long night.");
    play.write("Jem goes out.");
    let told = whole(&until(&mut play, Job::Tell));
    assert!(told.contains("It is a long night.") && !told.contains(LINE));
    play.book.set_neutral(id, HOT);
    play.write("Jem comes back.");
    let question = until(&mut play, Job::Tell);
    let told = whole(&question);
    assert!(question.can_leave && told.contains(LEFT_OUT) && !told.contains("Quince"));
}

#[test]
fn a_line_that_is_no_use_is_replaced_and_a_silent_model_ends_nothing() {
    for answer in [json!({"line": "They make love."}).to_string(), "no".into()] {
        let mut play = play(Pen::Both);
        is_told_outside(&mut play, CLOSE);
        play.write("The next morning it rains.");
        let question = until(&mut play, Job::Soften);
        play.answer(question.number, &answer);
        assert!(whole(&until(&mut play, Job::Tell)).contains(LEFT_OUT));
    }
    let mut play = play(Pen::Both);
    is_told_outside(&mut play, CLOSE);
    play.write("The next morning it rains.");
    let question = until(&mut play, Job::Soften);
    play.fail(question.number, false);
    assert!(whole(&until(&mut play, Job::Tell)).contains(LEFT_OUT));
}

fn hide_everywhere(book: &mut Book, text: &str, is_local: bool) {
    let long = |own: &str| format!("{own} is known. {text}");
    for (place, kind) in [
        Kind::World,
        Kind::Rule,
        Kind::Thing,
        Kind::Place,
        Kind::Promise,
        Kind::Main,
        Kind::Style,
        Kind::Event,
    ]
    .into_iter()
    .enumerate()
    {
        let id = book.note(Note {
            is_pinned: true,
            is_local,
            todo: long("Todo"),
            page: long("Page"),
            question: long("Question"),
            extra: vec![("Look".into(), long("Extra"))],
            steps: vec![Step {
                text: long("Step"),
                ..Step::default()
            }],
            ..Note::new(kind, &format!("Note {place}"), &long("Text"))
        });
        assert!(id > 0);
    }
    let fields = |card: &mut Card| {
        for field in Field::ALL.into_iter().skip(2) {
            card.set(field, &long("Field"));
        }
        (card.sample, card.page) = (long("Sample"), long("Page"));
        card.steps = vec![Step {
            text: long("Step"),
            ..Step::default()
        }];
        card.is_local = is_local;
    };
    book.stage.cast.iter_mut().for_each(fields);
    let mut rook = Card::new("Rook", Owner::Shared);
    fields(&mut rook);
    rook.is_here = false;
    book.stage.add(rook);
    if let Some(card) = book.stage.card_mut("Mara") {
        if is_local {
            *card = Card::new("Mara", Owner::Mate);
        }
        card.relations = ["Jem", "Rook"]
            .map(|to| Relation {
                to: to.into(),
                text: long("Tie"),
                ..Relation::default()
            })
            .to_vec();
    }
}

#[test]
fn nothing_of_a_scene_leaves_by_the_notes() {
    let mut play = play(Pen::Both);
    play.write("Jem opens the door.");
    finish(&mut play, GOOSE);
    let book = &mut play.book;
    hide_everywhere(book, HOT, false);
    book.title = HOT.into();
    book.stage.place = HOT.into();
    for text in [
        &mut book.idea.idea,
        &mut book.idea.about,
        &mut book.idea.end,
    ] {
        *text = "Two people meet. In the garden of Quince they make love.".into();
    }
    book.points = vec![Point {
        id: 900,
        text: HOT.into(),
        ..Point::default()
    }];
    let now = book.now;
    book.chapters[0].title = HOT.into();
    book.genre.set_guide("romance", HOT);
    book.genre.main = "erotica".into();
    book.genre.more = vec!["romance".into()];
    let chat = book.new_chat("");
    book.say(chat, By::Writer, HOT);
    book.say(chat, By::Mate, HOT);
    for piece in &mut book.pieces {
        let piece = Arc::make_mut(piece);
        piece.happened = "Jem came. In the garden of Quince they made love.".into();
        piece.now = vec!["Jem = naked, Quince".into()];
    }
    assert!(play.write("Jem looks for the letters."));
    let question = until(&mut play, Job::Tell);
    let told = whole(&question);
    assert!(question.can_leave && !told.contains("Quince"), "{told}");
    assert!(told.contains("Text is known.") && told.contains("Field is known."));
    assert!(!told.to_lowercase().contains("erotica"), "{told}");
    play.answer(question.number, GOOSE);
    finish(&mut play, GOOSE);
    assert!(play.talk(chat, "Where are the letters?", now));
    let question = until(&mut play, Job::Talk);
    let told = whole(&question);
    assert!(question.can_leave && !told.contains("Quince"), "{told}");
    assert!(told.contains("Text is known.") && told.contains(GOOSE));
    play.answer(question.number, "On the table.");
    assert!(play.talk(chat, "How do they make love?", now));
    let question = until(&mut play, Job::Talk);
    assert!(!question.can_leave && whole(&question).contains("Quince"));
}

#[test]
fn a_page_that_is_kept_here_is_never_sent() {
    let mut play = play(Pen::Both);
    play.write("Jem opens the door.");
    finish(&mut play, GOOSE);
    hide_everywhere(&mut play.book, "Quince.", true);
    play.write("Jem looks for the letters.");
    let question = until(&mut play, Job::Tell);
    let told = whole(&question);
    assert!(question.can_leave, "{told}");
    assert!(!told.contains("Quince") && !told.contains("Rook"), "{told}");
    assert!(told.contains("Jem") && !told.contains("a thief"));
    play.way.pen = Pen::Own;
    play.write("Jem waits again.");
    assert!(whole(&until(&mut play, Job::Tell)).contains("Quince"));
}

#[test]
fn a_book_without_adult_stories_sends_no_intimate_text_either() {
    let mut play = play(Pen::Both);
    is_told_outside(&mut play, CLOSE);
    is_told_outside(&mut play, "The next morning it rains.");
    play.book.set_adult(false);
    play.write("Jem goes out.");
    let question = until(&mut play, Job::Tell);
    let told = whole(&question);
    assert!(question.can_leave && !told.contains("Quince"));
    assert!(told.contains(prompts::MILD) && !told.contains(prompts::HELD));
}

#[test]
fn what_is_refused_is_told_at_home() {
    let mut play = play(Pen::Both);
    for is_said in [false, true] {
        play.write("Jem opens the door.");
        let first = until(&mut play, Job::Tell);
        assert!(first.can_leave);
        if is_said {
            play.answer(first.number, REFUSAL);
        } else {
            play.fail(first.number, true);
        }
        let second = until(&mut play, Job::Tell);
        assert!(!second.can_leave && play.trouble.is_none());
        assert!(whole(&second).contains("This is fiction for adults."));
        play.answer(second.number, ANSWERS[play.book.pieces.len() / 2]);
        finish(&mut play, "{}");
        for _ in 0..RESTS {
            assert_eq!(play.home_of(&play.book, ""), Some(Home::Declined));
            assert!(!is_told_outside(&mut play, "Jem waits."));
        }
        assert_eq!(play.home_of(&play.book, ""), None);
    }
    let last = play.book.pieces.last().unwrap().id;
    assert!(play.run_again(Desk::Story, &[last], ""));
    let first = until(&mut play, Job::Tell);
    assert!(first.can_leave);
    play.fail(first.number, true);
    let second = until(&mut play, Job::Tell);
    assert!(!second.can_leave);
    play.answer(second.number, "\"The goose stays,\" says Mara.");
    assert_eq!(play.trouble, None);
    assert!(play.book.pieces.last().unwrap().text.contains("stays"));
    play.fail(1, true);
    assert_eq!(play.trouble, None);
}

#[test]
fn a_refused_question_beside_the_book_is_answered_at_home() {
    let mut play = play(Pen::Both);
    let chat = play.book.new_chat("");
    assert!(play.talk(chat, "Who could stand there?", 0));
    let first = until(&mut play, Job::Talk);
    assert!(first.can_leave);
    play.answer(first.number, REFUSAL);
    let second = until(&mut play, Job::Talk);
    assert!(!second.can_leave && play.is_busy_at(Desk::Chat(chat)));
    play.answer(second.number, "Rook, wet to the bone.");
    let pieces = &play.book.chat(chat).unwrap().pieces;
    assert_eq!(pieces.len(), 2);
    let last = pieces[1].id;
    assert!(play.run_again(Desk::Chat(chat), &[last], ""));
    let first = until(&mut play, Job::Talk);
    assert!(first.can_leave);
    play.fail(first.number, true);
    let second = until(&mut play, Job::Talk);
    assert!(!second.can_leave);
    play.answer(second.number, "Tobin, who has lost his key.");
    assert_eq!(play.trouble, None);
    assert!(play.talk(chat, "And then?", 0));
    assert!(until(&mut play, Job::Talk).can_leave);
}

#[test]
fn what_was_said_here_beside_the_book_is_not_sent_later() {
    let mut play = play(Pen::Own);
    let chat = play.book.new_chat("");
    play.talk(chat, "What does Quince hide?", 0);
    let question = until(&mut play, Job::Talk);
    play.answer(question.number, "Quince hides the key.");
    play.way.pen = Pen::Both;
    play.talk(chat, "Who is at the door?", 0);
    let question = until(&mut play, Job::Talk);
    assert!(question.can_leave && !whole(&question).contains("Quince"));
    play.answer(question.number, "Rook, wet to the bone.");
    play.talk(chat, "And behind him?", 0);
    let told = whole(&until(&mut play, Job::Talk));
    assert!(told.contains("Who is at the door?") && told.contains("wet to the bone"));
    assert!(!told.contains("Quince"));
}

#[test]
fn a_sentence_that_was_made_for_another_version_is_kept() {
    let mut play = play(Pen::Both);
    is_told_outside(&mut play, CLOSE);
    is_told_outside(&mut play, "The next morning it rains.");
    for piece in &mut play.book.pieces {
        Arc::make_mut(piece).neutral.clear();
    }
    let last = play.book.pieces.last().unwrap().id;
    assert!(play.run_again(Desk::Story, &[last], ""));
    let question = until(&mut play, Job::Soften);
    play.answer(question.number, &usual(&question, ""));
    assert!(play.book.pieces.iter().any(|own| own.neutral == LINE));
    assert!(until(&mut play, Job::Tell).can_leave);
}

#[test]
fn without_a_model_here_only_the_story_is_asked_for() {
    let mut play = play(Pen::Hosted);
    play.begin(["Jem", "Mara", "", "an inn"]);
    assert!(play.write("Jem opens the door."));
    assert_eq!(finish(&mut play, GOOSE), [(Job::Tell, true)]);
    assert!(play.write("Jem waits."));
    assert_eq!(finish(&mut play, ANSWERS[0]), [(Job::Tell, true)]);
    assert!(play.write(CLOSE));
    assert!(play.ask().is_none() && !play.is_busy());
    assert_eq!(play.trouble.take(), Some(Trouble::Alone));
    assert_eq!(play.book.pieces.last().unwrap().text, CLOSE);
    play.go_on("the next morning");
    let question = play.ask().unwrap();
    let told = whole(&question);
    assert!(question.can_leave && told.contains(LEFT_OUT) && !told.contains("Quince"));
    play.fail(question.number, true);
    assert_eq!(play.trouble.take(), Some(Trouble::Declined));
    let chat = play.book.new_chat("");
    assert!(play.talk(chat, "How do they make love?", 0));
    assert!(play.ask().is_none() && !play.is_busy_at(Desk::Chat(chat)));
    assert_eq!(play.trouble.take(), Some(Trouble::Alone));
    play.keep("The key opens the crypt.", None, None);
    assert!(play.ask().is_none() && !play.proposals.is_empty());
    let answer = play.book.pieces[1].id;
    play.book.pieces[0] = Arc::new(Piece {
        text: CLOSE.into(),
        ..Piece::clone(&play.book.pieces[0])
    });
    assert!(play.run_again(Desk::Story, &[answer], ""));
    assert!(play.ask().is_none() && !play.is_busy());
    assert_eq!(play.trouble, Some(Trouble::Alone));
}

#[test]
fn a_long_answer_that_becomes_intimate_goes_on_at_home() {
    let mut play = play(Pen::Both);
    play.book.way.mode = Mode::Help;
    play.book.way.turns = Degree::High;
    play.way.lengths = crate::Lengths::new([50, 120, 900]);
    play.go_on("They talk about the letters.");
    let first = until(&mut play, Job::Tell);
    assert!(first.can_leave);
    let part = "Jem puts the letters on the table, one beside the other, and counts them. ";
    let end = "Mara kisses her neck. They lie down on the bed, and her skin is warm. Quince.";
    play.answer(first.number, &format!("{}{end}", part.repeat(8)));
    let second = until(&mut play, Job::Tell);
    assert!(!second.can_leave && whole(&second).contains("Quince"));
}

#[test]
fn the_fixed_texts_hold_no_question_back() {
    let modes = [(Mode::Play, false), (Mode::Play, true), (Mode::Help, false)];
    for (name, _) in GUIDES.iter().filter(|(name, _)| *name != "erotica") {
        for (mode, is_script) in modes {
            for pace in Pace::ALL {
                for length in [60, 900] {
                    let mut play = play(Pen::Both);
                    let book = &mut play.book;
                    (book.genre.main, book.way.mode) = ((*name).to_owned(), mode);
                    (book.way.is_script, book.way.pace) = (is_script, Some(pace));
                    book.way.plan.pages = 400;
                    play.way.lengths = crate::Lengths::new([length; 3]);
                    play.write("Jem opens the door and looks for the letters.");
                    let question = until(&mut play, Job::Tell);
                    assert!(question.can_leave, "{name} {mode:?} {}", whole(&question));
                    assert!(whole(&question).contains(prompts::HELD));
                }
            }
        }
    }
}

#[test]
fn a_language_that_cannot_be_judged_stays_at_home_in_a_book_for_adults() {
    let text = "Jem maak die deur oop en kyk vir die briewe wat op die tafel in die hoek l\u{ea}.";
    let mut play = play(Pen::Both);
    assert!(!is_told_outside(&mut play, text));
    assert_eq!(play.home_of(&play.book, text), Some(Home::Language));
    play.book.set_adult(false);
    assert!(is_told_outside(&mut play, text));
}

#[test]
fn the_reader_of_the_panel_is_told_before_who_writes() {
    let mut play = play(Pen::Both);
    assert_eq!(play.home_of(&play.book, "Jem waits."), None);
    assert_eq!(play.home_of(&play.book, CLOSE), Some(Home::Scene));
    is_told_outside(&mut play, CLOSE);
    assert_eq!(play.home_of(&play.book, ""), Some(Home::Scene));
    let words = "The next morning it rains.";
    assert_eq!(play.home_of(&play.book, words), None);
    assert_eq!(play.home_of(&play.book, "(the next morning)"), None);
}

#[test]
fn a_scene_far_back_is_not_asked_for_and_the_memory_is_larger_outside() {
    let mut play = play(Pen::Both);
    for count in 0..60 {
        let text = format!("The river number {count} is loud under the bridge. ").repeat(12);
        play.book.add(By::Writer, text.trim(), Vec::new());
        let place = play.book.pieces.len() - 1;
        let piece = play.book.piece_mut(place).unwrap();
        piece.happened = format!("Jem crossed the river number {count}.");
        (piece.is_read, piece.is_checked) = (true, true);
    }
    let early = play.book.piece_mut(1).unwrap();
    early.text = CLOSE.into();
    early.happened = HOT.into();
    play.write("Jem waits.");
    assert!(play.unsoftened().is_none());
    let question = until(&mut play, Job::Tell);
    let told = whole(&question);
    assert!(question.can_leave && !told.contains("Quince"), "{told}");
    assert!(told.contains("Jem crossed the river number 0.") || told.contains("number 2."));
    assert!(recall::told(&play.memory()).len() < 4000);
}
