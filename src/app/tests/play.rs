use super::*;
use crate::play::{DRAFT, FOOT, Message as Own, TURNS};
use iced::Event;
use iced::widget::text_editor::{Action, Edit};
use iced::window::Event::RedrawRequested;
use quill_book::{By, Degree, Desk, Guests, Mode, Owner};
use quill_local::{Mind, News as Heard, State};
use quill_mate::{Job, Question};
use serde_json::json;
use std::sync::Arc;

pub const GOOSE: &str = "Mara does not look up. The knife goes through the bread as if there were \
nobody at the door. \u{201c}The soup is hot,\u{201d} she says. \u{201c}That is all it is.\u{201d}";
pub const RAIN: &str = "She puts a bucket under the hole in the roof and listens to it for a while. \
\u{201c}It drinks more than the guests do.\u{201d}";
const LAMP: &str = "The lamp swings. For a moment there are two of her on the wall, and only one \
of them is cutting bread.";
const FIRST: &str = "The door is heavier than it looks. I push it with my shoulder and stand in \
the light with the rain still running out of my sleeves. \u{201c}Is there *anything* warm \
left?\u{201d}";

pub const HERS: &str = "I sit down where the fire can see me. \u{201c}Soup, then.\u{201d}";

pub fn own(message: Own) -> Message {
    Message::Play(message)
}

fn usual(question: &Question, text: &str) -> String {
    match question.job {
        Job::Tell => text.to_owned(),
        Job::Read => json!({
            "happened": "Jem came in from the rain.", "place": "the inn", "new": [],
            "here": ["Jem", "Mara"], "left": [], "open": "", "mood": "tense"
        })
        .to_string(),
        _ => "{}".into(),
    }
}

impl Rig {
    pub fn draft(&mut self, text: &str) {
        let paste = Edit::Paste(Arc::new(text.into()));
        self.tell(own(Own::Draft(Action::SelectAll)));
        self.tell(own(Own::Draft(Action::Edit(paste))));
    }

    pub fn say(&mut self, text: &str) {
        self.draft(text);
        self.tell(own(Own::Enter));
    }

    pub fn until(&mut self, job: Job) -> Question {
        for _ in 0..12 {
            let question = self.app.play_asked().expect("nothing is asked");
            if question.job == job {
                return question;
            }
            let answer = usual(&question, "");
            self.app.play_heard(question.number, Heard::End(answer));
        }
        panic!("{job:?} is not asked");
    }

    pub fn answer(&mut self, text: &str) {
        let question = self.until(Job::Tell);
        let end = Heard::End(text.into());
        self.app.play_heard(question.number, end);
        while let Some(question) = self.app.play_asked() {
            let answer = usual(&question, "");
            self.app.play_heard(question.number, Heard::End(answer));
        }
        self.app.seat().fresh = None;
    }

    fn fill_start(&mut self) {
        let lines = [
            "Jem, 26, carries letters between towns that no longer talk to each other",
            "Mara, 51, keeps the inn at the ford",
            "",
            "The inn at the ford, a night in November",
        ];
        for (place, line) in lines.into_iter().enumerate() {
            let paste = Edit::Paste(Arc::new(line.into()));
            self.tell(own(Own::Start(place, Action::Edit(paste))));
        }
    }

    pub fn at_play() -> Self {
        let mut rig = Self::new();
        rig.app.play_on_paper();
        rig.make("The Post Comes on Thursdays");
        rig.fill_start();
        rig.draft(FIRST);
        rig.tell(own(Own::Press));
        rig
    }

    pub fn bounds(&self, id: impl Into<iced::widget::Id>) -> Rectangle {
        let mut shown = self.simulator();
        shown.find(selector::id(id.into())).unwrap().bounds()
    }

    pub fn turns(&self) -> Vec<(By, String)> {
        let pieces = self.book().pieces.iter();
        pieces.map(|own| (own.by, own.text.clone())).collect()
    }
}

#[test]
fn a_play_begins_with_a_few_lines() {
    let mut rig = Rig::new();
    rig.app.play_on_paper();
    rig.make("The Post Comes on Thursdays");
    rig.show("play-start");
    rig.tell(own(Own::Press));
    rig.show("play-start-asks");
    rig.fill_start();
    rig.draft(FIRST);
    rig.show("play-start-filled");
    rig.tell(own(Own::Press));
    let stage = &rig.book().stage;
    let owner = |name: &str| stage.card(name).map(|card| (card.owner, card.age));
    assert_eq!(owner("Jem"), Some((Owner::Writer, Some(26))));
    assert_eq!(owner("Mara"), Some((Owner::Mate, Some(51))));
    assert_eq!(rig.turns(), [(By::Writer, FIRST.to_owned())]);
    let question = rig.until(Job::Tell);
    rig.app.play_heard(
        question.number,
        Heard::Piece("Mara does not look up. The knife goes through ".into()),
    );
    rig.show("play-writes");
    rig.app
        .play_heard(question.number, Heard::End(GOOSE.into()));
    assert_eq!(rig.turns()[1], (By::Mate, GOOSE.to_owned()));
    rig.say("I sit down where the fire can see me. \u{201c}Soup, then.\u{201d}");
    rig.answer(RAIN);
    rig.show("play-turns");
    rig.tell(Message::Shade(Shade::Light));
    rig.show("play-light");
}

#[test]
fn adult_stories_are_a_switch_of_the_book() {
    let mut rig = Rig::at_play();
    assert!(!rig.book().is_adult);
    rig.tell(own(Own::Way));
    rig.show("play-way");
    rig.tell(own(Own::Adult(true)));
    assert!(rig.book().is_adult);
    rig.show("play-way-adult");
    rig.tell(own(Own::Adult(false)));
    rig.tell(Message::Audience(quill_book::Audience::Teenagers));
    rig.tell(own(Own::Adult(true)));
    assert!(!rig.book().is_adult);
}

#[test]
fn the_turns_are_the_text_of_the_chapter_and_come_back_with_it() {
    let mut rig = Rig::at_play();
    rig.answer(GOOSE);
    rig.say("I sit down.\n\n\u{201c}Soup, then.\u{201d}");
    rig.answer(RAIN);
    let wanted = [
        (By::Writer, FIRST.to_owned()),
        (By::Mate, GOOSE.to_owned()),
        (
            By::Writer,
            "I sit down.\n\n\u{201c}Soup, then.\u{201d}".to_owned(),
        ),
        (By::Mate, RAIN.to_owned()),
    ];
    assert_eq!(rig.turns(), wanted);
    let whole: Vec<&str> = wanted.iter().map(|(_, text)| text.as_str()).collect();
    assert_eq!(rig.text(0), whole.join("\n\n"));
    rig.draft("I look at the floor and");
    let cast = rig.book().stage.cast.clone();
    let folder = rig.project().folder.clone();
    let mut rig = rig.again();
    rig.app.play_on_paper();
    rig.follow(Command::Open(folder));
    assert_eq!(rig.turns(), wanted);
    assert_eq!(rig.book().stage.cast, cast);
    assert_eq!(rig.app.seat().story.draft.text(), "I look at the floor and");
    rig.tell(own(Own::Press));
    let question = rig.until(Job::Tell);
    assert_eq!(question.turns.len(), 4);
    assert!(question.system.contains("You play Mara"));
}

#[test]
fn undo_takes_the_turns_back_in_order_and_gives_her_words_back() {
    let mut rig = Rig::at_play();
    rig.answer(GOOSE);
    rig.say(HERS);
    rig.answer(RAIN);
    assert!(rig.app.seat().story.draft.is_empty());
    rig.follow(Command::Undo);
    assert_eq!(rig.turns().last().unwrap().1, HERS);
    rig.follow(Command::Undo);
    assert_eq!(rig.turns().last().unwrap().1, GOOSE);
    assert_eq!(rig.app.seat().story.draft.text(), HERS);
    rig.follow(Command::Redo);
    rig.follow(Command::Redo);
    assert_eq!(rig.turns().last().unwrap().1, RAIN);
    assert_eq!(rig.turns().len(), 4);
}

#[test]
fn a_stop_keeps_the_whole_sentences_that_were_there() {
    let mut rig = Rig::at_play();
    let question = rig.until(Job::Tell);
    rig.app.seat().story.since = None;
    rig.tell(own(Own::Press));
    assert_eq!(rig.turns().len(), 1);
    assert!(!rig.app.seat().is_busy());
    rig.app
        .play_heard(question.number, Heard::End(GOOSE.into()));
    assert_eq!(rig.turns().len(), 1);
    rig.tell(own(Own::Press));
    let question = rig.until(Job::Tell);
    let piece = "Mara does not look up. The knife goes through the bread as if there were nobody \
                 at the door. She has";
    rig.app
        .play_heard(question.number, Heard::Piece(piece.into()));
    rig.app.seat().story.since = None;
    rig.tell(own(Own::Press));
    let text = "Mara does not look up. The knife goes through the bread as if there were nobody \
                at the door.";
    assert_eq!(rig.turns()[1], (By::Mate, text.to_owned()));
    rig.app
        .play_heard(question.number, Heard::End(GOOSE.into()));
    assert_eq!(rig.turns().len(), 2);
}

#[test]
fn her_character_is_never_moved_by_an_answer() {
    let mut rig = Rig::at_play();
    let bad = "\u{201c}Letters,\u{201d} Jem says, and sits down by the fire.";
    let question = rig.until(Job::Tell);
    rig.app
        .play_heard(question.number, Heard::Piece(bad.into()));
    assert_eq!(rig.app.seat().shown, "");
    rig.app.play_heard(question.number, Heard::End(bad.into()));
    let question = rig.until(Job::Tell);
    rig.app.play_heard(question.number, Heard::End(bad.into()));
    assert_eq!(rig.turns().len(), 1);
    let trouble = rig.app.seat().story.trouble.clone();
    assert!(trouble.is_some_and(|told| !told.is_empty()));
    rig.show("play-refused");
    rig.tell(own(Own::Press));
    let question = rig.until(Job::Tell);
    let half = format!("{GOOSE} I walk over to the fire.");
    rig.app.play_heard(question.number, Heard::End(half));
    assert_eq!(rig.turns()[1].1, GOOSE);
}

#[test]
fn an_answer_is_asked_again_and_every_version_stays() {
    let mut rig = Rig::at_play();
    rig.answer(GOOSE);
    let id = rig.book().pieces[1].id;
    rig.tell(own(Own::Again(id)));
    let question = rig.until(Job::Tell);
    rig.app
        .play_heard(question.number, Heard::Piece("The lamp ".into()));
    assert_eq!(rig.text(0), format!("{FIRST}\n\n{GOOSE}"));
    rig.app.play_heard(question.number, Heard::End(LAMP.into()));
    assert_eq!(rig.text(0), format!("{FIRST}\n\n{LAMP}"));
    rig.show("play-versions");
    rig.tell(own(Own::Choose(id, 0)));
    assert_eq!(rig.text(0), format!("{FIRST}\n\n{GOOSE}"));
    rig.tell(own(Own::Choose(id, 1)));
    assert_eq!(rig.turns()[1].1, LAMP);
    rig.follow(Command::Undo);
    assert_eq!(rig.turns()[1].1, GOOSE);
}

#[test]
fn turns_are_corrected_and_taken_out_with_undo() {
    let mut rig = Rig::at_play();
    rig.answer(GOOSE);
    for (place, text) in [(0, HERS), (1, LAMP)] {
        let id = rig.book().pieces[place].id;
        rig.tell(own(Own::Edit(id)));
        rig.tell(own(Own::Edited(Action::SelectAll)));
        let paste = Edit::Paste(Arc::new(text.into()));
        rig.tell(own(Own::Edited(Action::Edit(paste))));
        if place == 1 {
            rig.show("play-correct");
        }
        rig.tell(own(Own::Keep));
        assert_eq!(rig.turns()[place].1, text);
    }
    assert_eq!(rig.text(0), format!("{HERS}\n\n{LAMP}"));
    let id = rig.book().pieces[1].id;
    rig.tell(own(Own::TakeOut(id)));
    assert_eq!(rig.text(0), HERS);
    rig.follow(Command::Undo);
    rig.follow(Command::Undo);
    assert_eq!(rig.text(0), format!("{HERS}\n\n{GOOSE}"));
    rig.follow(Command::Undo);
    assert_eq!(rig.text(0), format!("{FIRST}\n\n{GOOSE}"));
}

#[test]
fn nothing_moves_while_an_answer_comes_in() {
    let mut rig = Rig::at_play();
    rig.answer(GOOSE);
    rig.say(HERS);
    let question = rig.until(Job::Tell);
    let (frames, foot) = (rig.frames(), rig.bounds(FOOT));
    let field = rig.bounds(DRAFT);
    for piece in ["She puts ", "a bucket ", "under the hole in the roof. "] {
        rig.app
            .play_heard(question.number, Heard::Piece(piece.into()));
        assert_eq!((rig.frames(), rig.bounds(FOOT)), (frames.clone(), foot));
        assert_eq!(rig.bounds(DRAFT), field);
    }
    rig.app.play_heard(question.number, Heard::End(RAIN.into()));
    assert_eq!((rig.frames(), rig.bounds(FOOT)), (frames.clone(), foot));
    rig.app.seat().story.trouble = Some("The partner did not answer.".into());
    assert_eq!((rig.frames(), rig.bounds(DRAFT)), (frames, field));
    let turns = rig.bounds(TURNS);
    assert!(turns.height > 100.0 && turns.y + turns.height <= foot.y + 1.0);
}

#[test]
fn without_a_model_one_card_shows_the_way_to_it() {
    let mut rig = Rig::at_play();
    rig.answer(GOOSE);
    let foot = rig.bounds(FOOT);
    rig.app.play_states(Default::default(), Some(16_000));
    rig.show("play-nobody");
    assert_eq!(rig.bounds(FOOT), foot);
    let has = |rig: &Rig, text: &str| rig.texts().iter().any(|(own, _)| own.contains(text));
    assert!(has(&rig, "There is no model on this computer yet"));
    rig.say(HERS);
    assert_eq!(rig.turns().len(), 2);
    assert_eq!(rig.app.seat().story.draft.text(), HERS);
    let mut states = [State::Missing; Mind::ALL.len()];
    states[Mind::Nemo as usize] = State::Coming(41);
    rig.app.play_states(states, Some(16_000));
    assert!(has(&rig, "41 %"));
    assert_eq!(rig.bounds(FOOT), foot);
    rig.tell(own(Own::Minds));
    rig.show("play-minds");
}

#[test]
fn the_way_of_the_play_is_chosen_for_each_book() {
    let mut rig = Rig::at_play();
    rig.answer(GOOSE);
    rig.tell(own(Own::Turns(Degree::Low)));
    rig.tell(own(Own::Way));
    rig.show("play-way");
    rig.tell(Message::Escape);
    rig.say(HERS);
    let question = rig.until(Job::Tell);
    assert!(question.system.contains("one to three sentences"));
    rig.tell(own(Own::Mode(Mode::Alone)));
    assert!(!rig.app.is_play_open() && !rig.app.seat().is_busy());
    rig.show("play-alone");
    rig.tell(own(Own::Mode(Mode::Play)));
    assert!(rig.app.is_play_shown());
}

#[test]
fn how_often_new_people_come_is_chosen_for_each_book() {
    let mut rig = Rig::at_play();
    rig.answer(GOOSE);
    let foot = rig.bounds(FOOT);
    rig.tell(own(Own::Guests(Guests::Sometimes)));
    assert_eq!(rig.bounds(FOOT), foot);
    assert_eq!(rig.book().way.guests, Guests::Sometimes);
    rig.show("play-guests");
    rig.tell(own(Own::Way));
    rig.show("play-way-guests");
}

fn say(text: &str) {
    println!("{text}\n");
}

#[test]
#[ignore = "needs a model and the graphics card"]
fn a_real_scene_goes_well() {
    let lender = PathBuf::from(std::env::var("QUILL_LENDER").unwrap());
    let scene = std::fs::read_to_string(std::env::var("QUILL_SCENE").unwrap()).unwrap();
    let mind = std::env::var("QUILL_MIND").unwrap();
    let mind = Mind::ALL.into_iter().find(|own| own.entry().key == mind);
    let mut parts = scene.split("\n---\n").map(str::trim);
    let mut rig = Rig::new();
    rig.app.play_real(lender);
    rig.app.settings.mind = mind;
    assert_eq!(rig.app.partner.mind(&rig.app.settings), mind);
    rig.make("Scene");
    if std::env::var("QUILL_SCRIPT").is_ok() {
        rig.tell(own(Own::Script(true)));
    }
    for (place, line) in parts.next().unwrap().lines().enumerate() {
        let paste = Edit::Paste(Arc::new(line.into()));
        rig.tell(own(Own::Start(place, Action::Edit(paste))));
    }
    for part in parts {
        say(&format!("> {part}"));
        rig.draft(part);
        rig.tell(own(Own::Press));
        let (start, mut first) = (Instant::now(), None);
        let mut stands: Vec<(u128, String)> = Vec::new();
        while rig.app.seat().is_busy() {
            assert!(start.elapsed() < Duration::from_mins(3));
            std::thread::sleep(Duration::from_millis(20));
            while let Ok(message) = rig.news.try_recv() {
                rig.tell(message);
            }
            let stand = rig.app.seat().stand(Desk::Story).unwrap_or_default();
            if stands.last().is_none_or(|(_, known)| *known != stand) {
                stands.push((start.elapsed().as_millis(), stand));
            }
            if first.is_none() && !rig.app.seat().shown.is_empty() {
                first = Some(start.elapsed().as_millis());
            }
        }
        let turns = rig.turns();
        let (by, text) = turns.last().unwrap();
        let words = quill_book::words::count(text);
        say(&format!("[{by:?}, {words} words] {text}"));
        let all = start.elapsed().as_millis();
        let trouble = rig.app.seat().story.trouble.clone();
        say(&format!(
            "first {first:?} ms, all {all} ms, {stands:?} {trouble:?}"
        ));
    }
    let cast = &rig.book().stage.cast;
    cast.iter().for_each(|card| {
        let is_here = card.is_here;
        say(&format!(
            "{} ({:?}, here {is_here}): {} / {} / {}",
            card.name, card.owner, card.who, card.speech, card.wants
        ));
    });
    let place = rig.book().stage.place.clone();
    say(&place);
}

#[test]
fn what_short_medium_and_long_mean_is_set_by_the_writer() {
    let mut rig = Rig::at_play();
    rig.answer(GOOSE);
    rig.tell(own(Own::Way));
    rig.tell(own(Own::FirstWords));
    rig.tell(own(Own::Turns(Degree::High)));
    rig.show("play-lengths");
    let (before, texts) = (rig.frames(), rig.place_of("Adult stories"));
    let words = |turns, text: &str| own(Own::Words(turns, text.into()));
    rig.tell(words(Degree::High, "5"));
    rig.show("play-lengths-wrong");
    assert_eq!(rig.app.settings.answers, [30, 60, 140]);
    assert_eq!(
        (rig.frames(), rig.place_of("Adult stories")),
        (before, texts)
    );
    rig.tell(words(Degree::High, "5x00"));
    assert_eq!(rig.app.settings.answers, [30, 60, 500]);
    assert_eq!(rig.place_of("Adult stories"), texts);
    rig.show("play-lengths-own");
    rig.tell(Message::Close);
    rig.say("I sit down.");
    let question = rig.until(Job::Tell);
    assert!(question.words.contains("about 420 words in several"));
    assert!(question.system.contains("Write about 500 words"));
    rig.app.play_heard(question.number, Heard::End(RAIN.into()));
    assert_eq!(rig.turns().len(), 3);
    assert_eq!(rig.app.seat().shown_at(Desk::Story), RAIN);
    let next = rig.until(Job::Tell);
    assert_eq!(next.turns.last().unwrap().1, RAIN);
    rig.app
        .play_heard(next.number, Heard::Piece("Tobin gets up. ".into()));
    let shown = rig.app.seat().shown_at(Desk::Story).to_owned();
    assert_eq!(shown, format!("{RAIN}\n\nTobin gets up."));
    rig.show("play-lengths-goes-on");
    rig.tell(own(Own::Way));
    rig.tell(own(Own::FirstWords));
    assert_eq!(rig.app.settings.answers, [30, 60, 140]);
}

#[test]
fn a_hint_stays_away_while_its_list_is_open() {
    let mut rig = Rig::at_play();
    rig.answer(GOOSE);
    let foot = rig.bounds(FOOT);
    let at = Point::new(foot.x + 60.0, foot.y + 18.0);
    let redraw = || Event::Window(RedrawRequested(Instant::now()));
    let folder = tempfile::tempdir().unwrap();
    let is_same = |name: &str, shown: &mut Simulator<'_, Message>| {
        let picture = shown.snapshot(&rig.app.style.theme()).unwrap();
        picture.matches_hash(folder.path().join(name)).unwrap()
    };
    let wait = |shown: &mut Simulator<'_, Message>| {
        shown.simulate([redraw()]);
        std::thread::sleep(Duration::from_millis(520));
        shown.simulate([redraw()]);
    };
    let mut plain = rig.simulator();
    plain.point_at(at);
    assert!(is_same("closed", &mut plain));
    wait(&mut plain);
    assert!(!is_same("closed", &mut plain));
    let mut quick = rig.simulator();
    quick.point_at(at);
    quick.simulate(iced_test::simulator::click());
    assert!(is_same("open", &mut quick));
    assert!(!is_same("closed", &mut quick));
    wait(&mut quick);
    assert!(is_same("open", &mut quick));
    rig.pictured("play-list-open", quick);
    plain.simulate(iced_test::simulator::click());
    assert!(is_same("open", &mut plain));
}
