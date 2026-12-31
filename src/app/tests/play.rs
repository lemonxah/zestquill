use super::*;
use crate::play::Message as Own;
use iced::widget::text_editor::{Action, Edit};
use quill_book::{By, Owner};
use quill_local::{Mind, News as Heard};
use quill_mate::{Job, Question};
use serde_json::json;
use std::sync::Arc;

const GOOSE: &str = "Mara does not look up. The knife goes through the bread as if there were \
nobody at the door. \u{201c}The soup is hot,\u{201d} she says. \u{201c}That is all it is.\u{201d}";
const RAIN: &str = "She puts a bucket under the hole in the roof and listens to it for a while. \
\u{201c}It drinks more than the guests do.\u{201d}";
const FIRST: &str = "The door is heavier than it looks. I push it with my shoulder and stand in \
the light with the rain still running out of my sleeves. \u{201c}Is there *anything* warm \
left?\u{201d}";

fn own(message: Own) -> Message {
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
        Job::Plan => json!({"open": "Why is she here?", "event": "The lamp swings."}).to_string(),
        _ => "{}".into(),
    }
}

impl Rig {
    fn draft(&mut self, text: &str) {
        let paste = Edit::Paste(Arc::new(text.into()));
        self.tell(own(Own::Draft(Action::SelectAll)));
        self.tell(own(Own::Draft(Action::Edit(paste))));
    }

    fn say(&mut self, text: &str) {
        self.draft(text);
        self.tell(own(Own::Enter));
    }

    fn until(&mut self, job: Job) -> Question {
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

    fn answer(&mut self, text: &str) {
        let question = self.until(Job::Tell);
        let end = Heard::End(text.into());
        self.app.play_heard(question.number, end);
        while let Some(question) = self.app.play_asked() {
            let answer = usual(&question, "");
            self.app.play_heard(question.number, Heard::End(answer));
        }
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

    fn at_play() -> Self {
        let mut rig = Self::new();
        rig.app.play_on_paper();
        rig.make("The Post Comes on Thursdays");
        rig.fill_start();
        rig.draft(FIRST);
        rig.tell(own(Own::Press));
        rig
    }

    fn turns(&self) -> Vec<(By, String)> {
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
    rig.make("Scene");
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
            let stand = rig.app.seat().stand().unwrap_or_default();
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
        let trouble = rig.app.seat().trouble.clone();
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
