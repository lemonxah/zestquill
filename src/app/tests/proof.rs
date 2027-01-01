use super::play::own;
use super::*;
use crate::pads::Paper;
use crate::play::Message as Own;
use crate::proof::{Act as Check, BOOK};
use crate::settings::Split;
use quill_local::News as Heard;
use quill_mate::{Job, Question};
use serde_json::{Value, json};

const DRAFT: &str = "Mara, 47, pushed her black hair out of her face and filled the lamp. Jem had \
slept for an hour on the bench.\n\nIn the morning the guests carried Jem over the bridge below \
the inn. Marra counted the nine beds of the long room twice.\n\nThe post has two hundred riders \
now, she said.";

fn found(question: &Question, rows: &[(&str, &str, &str)]) -> Value {
    let line = |known: &str| {
        let own = question.words.lines().find(|own| own.contains(known));
        let own = own.unwrap_or_else(|| panic!("{known} is not in\n{}", question.words));
        own.trim_start_matches('[')
            .split(']')
            .next()
            .unwrap()
            .to_owned()
    };
    let rows = rows.iter().map(|(quote, known, why)| {
        json!({"quote": quote, "line": line(known), "says": known, "why": why, "sure": "certain"})
    });
    json!({ "found": rows.collect::<Vec<_>>() })
}

impl Rig {
    fn check_asked(&mut self) -> Question {
        let question = self.app.play_asked().expect("nothing is asked");
        assert_eq!(question.job, Job::Check);
        question
    }

    fn checked(&mut self, question: &Question, value: &Value) {
        let end = Heard::End(value.to_string());
        self.app.play_heard(question.number, end);
        self.tell(Message::Nothing);
    }

    fn quotes(&self, paper: Paper) -> Vec<String> {
        let check = self.app.check_of(paper).unwrap();
        let found = check.proof.found();
        let rows = check.rows.iter().map(|(place, _)| &found[*place]);
        rows.map(|own| own.quote.clone()).collect()
    }

    fn with_lore() -> Self {
        let mut rig = Self::sample();
        rig.with_people();
        rig.with_world();
        rig.tell(Message::Choose(Chosen::Nothing));
        rig.tell(Message::Section(Section::Chapters));
        rig.app.settings.list.is_open = true;
        rig
    }

    fn with_lore_pad() -> (Self, Paper) {
        let mut rig = Self::with_lore();
        rig.follow(Command::NewPad);
        rig.write(DRAFT);
        let pad = rig.book().pads[0].id;
        rig.settle();
        (rig, Paper::Pad(pad))
    }
}

const BRIDGE: (&str, &str, &str) = (
    "carried Jem over the bridge below the inn",
    "The only crossing for two days in each direction",
    "There is no bridge, the ford is the only crossing.",
);
const RIDERS: (&str, &str, &str) = (
    "The post has two hundred riders",
    "Forty riders, sworn to carry and not to read",
    "It is another number of riders.",
);

#[test]
fn a_pad_is_checked_against_the_book() {
    let (mut rig, paper) = Rig::with_lore_pad();
    let names = ["Put into the book", "Ask", "Check", "Show"];
    let places = |rig: &Rig| names.map(|name| rig.place_of(name));
    let first = places(&rig);
    rig.click("Check");
    assert_eq!(rig.menu(), ["Next word that is not known", BOOK]);
    rig.show("proof-menu");
    rig.app.play_on_paper();
    rig.click(BOOK);
    assert_eq!(rig.quotes(paper), ["Mara, 47", "her black hair", "Marra"]);
    assert!(rig.tells("Compares part 1 of 1"));
    rig.show("proof-runs");
    let stop = rig.place_of("3 found");
    let question = rig.check_asked();
    let wrong = ("Jem had slept", "freckled", "It is no contradiction.");
    let value = found(&question, &[BRIDGE, RIDERS, wrong]);
    rig.checked(&question, &value);
    let both = json!({"1": "only one can be true", "2": "only one can be true"});
    let question = rig.check_asked();
    rig.checked(&question, &both);
    assert!(rig.app.play_asked().is_none());
    assert_eq!(rig.quotes(paper)[3..], [BRIDGE.0, RIDERS.0]);
    assert!(rig.tells("Compared") && rig.tells("5 found"));
    assert_eq!(rig.place_of("5 found").y, stop.y);
    assert_eq!(places(&rig), first);
    rig.show("proof-done");
    rig.tell(Message::Shade(Shade::Light));
    rig.show("proof-light");
    let text = rig.book().pads[0].text.clone();
    assert_eq!(text, DRAFT);
}

#[test]
fn a_press_goes_to_the_words_or_to_the_page() {
    let (mut rig, paper) = Rig::with_lore_pad();
    rig.app.play_on_paper();
    rig.follow(Command::Check(Check::Here));
    rig.tell(Message::On(
        paper,
        Box::new(Message::Do(Command::Check(Check::Show(1)))),
    ));
    let page = rig.project().sought(paper).1;
    assert_eq!(page.selected(), "her black hair");
    rig.follow(Command::Check(Check::Page(1)));
    assert_eq!(rig.project().chosen, Chosen::Card("Mara".into()));
    rig.show("proof-page");
    rig.follow(Command::Check(Check::Change(1)));
    assert_eq!(rig.project().chosen, Chosen::Card("Mara".into()));
    let age = rig.app.check_of(paper).unwrap().proof.found()[0].clone();
    rig.follow(Command::Check(Check::Show(0)));
    rig.write("Mara, 51");
    let check = rig.app.check_of(paper).unwrap();
    assert!(check.place_of(0).is_none() && check.place_of(1).is_some());
    assert_eq!(check.proof.found()[0], age);
    rig.follow(Command::Check(Check::Show(0)));
    assert!(rig.tells("This text is not there any more."));
    rig.follow(Command::Check(Check::Again));
    assert_eq!(rig.quotes(paper), ["her black hair", "Marra"]);
    while rig.app.play_asked().is_some() {}
    rig.follow(Command::Check(Check::Close));
    assert!(rig.app.check_of(paper).is_none());
    assert!(rig.app.play_asked().is_none());
}

#[test]
fn what_is_no_mistake_does_not_come_back() {
    let (mut rig, paper) = Rig::with_lore_pad();
    rig.follow(Command::Check(Check::Here));
    assert!(rig.tells("Without a model"));
    rig.show("proof-bare");
    rig.follow(Command::Check(Check::Fine(1)));
    assert_eq!(rig.quotes(paper), ["Mara, 47", "Marra"]);
    rig.follow(Command::Check(Check::Again));
    assert_eq!(rig.quotes(paper), ["Mara, 47", "Marra"]);
    rig.settle();
    let folder = rig.project().folder.clone();
    assert!(folder.join("checked.json").is_file());
    let mut rig = rig.again();
    rig.follow(Command::Open(folder));
    rig.follow(Command::OpenPad(rig.book().pads[0].id));
    rig.follow(Command::Check(Check::Here));
    assert_eq!(rig.quotes(paper), ["Mara, 47", "Marra"]);
    rig.follow(Command::Check(Check::Fine(0)));
    rig.click("Undo");
    assert_eq!(rig.quotes(paper), ["Mara, 47", "Marra"]);
}

#[test]
fn a_passage_and_a_chapter_are_checked_as_of_their_place() {
    let mut rig = Rig::with_lore();
    rig.app.play_on_paper();
    let (first, last) = (rig.book().chapters[0].id, rig.book().chapters[1].id);
    let later = rig.book().pieces.last().unwrap().id;
    rig.project().change(|book| {
        book.grow(later, "Jem", "Jem drowned in the ford.");
    });
    rig.go_to("Jem put the coins away");
    let bounds = rig.bounds(PAGE);
    rig.show("proof-passage-before");
    rig.follow(Command::Check(Check::Here));
    let check = rig.app.check_of(Paper::Page).unwrap();
    assert_eq!(check.name, "The passage");
    assert!(check.rows.is_empty());
    let question = rig.check_asked();
    assert!(question.words.contains("Jem put the coins away"));
    assert!(!question.words.contains("drowned"));
    assert!(!question.words.contains("for the winter"));
    let now = rig.bounds(PAGE);
    assert_eq!(
        (now.x, now.y, now.width),
        (bounds.x, bounds.y, bounds.width)
    );
    rig.show("proof-passage");
    rig.checked(&question, &json!({"found": []}));
    assert!(rig.tells("none found"));
    rig.follow(Command::Check(Check::Chapter(first)));
    assert!(rig.app.check_of(Paper::Page).unwrap().rows.is_empty());
    rig.follow(Command::GoToChapter(last));
    rig.follow(Command::Check(Check::Chapter(last)));
    assert!(rig.quotes(Paper::Page).is_empty());
    rig.follow(Command::NewChapter);
    rig.write("Jem laughed and went to the door.");
    let new = rig.book().chapters[2].id;
    rig.follow(Command::Check(Check::Chapter(new)));
    assert_eq!(rig.quotes(Paper::Page), ["Jem laughed"]);
    rig.show("proof-chapter");
}

#[test]
fn the_questions_of_the_writer_come_first_and_a_check_can_be_stopped() {
    let mut rig = Rig::at_play();
    rig.answer(super::play::GOOSE);
    rig.follow(Command::NewPad);
    rig.write("Mara is 34 years old. Jem drinks.");
    let paper = Paper::Pad(rig.book().pads[0].id);
    rig.follow(Command::Check(Check::Here));
    assert_eq!(rig.app.play_asked().unwrap().job, Job::Check);
    rig.follow(Command::ClosePad(rig.book().pads[0].id));
    rig.say(super::play::HERS);
    rig.follow(Command::OpenPad(rig.book().pads[0].id));
    assert!(rig.tells("Waits for its turn"));
    let question = rig.until(Job::Tell);
    let end = Heard::End(super::play::RAIN.into());
    rig.app.play_heard(question.number, end);
    let question = rig.check_asked();
    rig.follow(Command::Check(Check::Stop));
    assert!(rig.tells("Stopped"));
    assert!(rig.app.play_asked().is_none_or(|own| own.job != Job::Check));
    rig.app
        .play_heard(question.number, Heard::End("{\"found\": []}".into()));
    assert!(rig.tells("Stopped"));
    rig.follow(Command::Check(Check::Again));
    let question = rig.check_asked();
    let why = "The model could not be started.";
    rig.app
        .play_heard(question.number, Heard::Failed(why.into()));
    assert!(rig.tells(why));
    assert!(rig.app.play_asked().is_none_or(|own| own.job != Job::Check));
    assert_eq!(rig.quotes(paper), ["Mara is 34 years old"]);
    rig.tell(own(Own::Noting(true)));
}

#[test]
fn the_list_has_room_at_every_size() {
    let (mut rig, paper) = Rig::with_lore_pad();
    rig.follow(Command::Check(Check::Here));
    rig.follow(Command::SplitPads(Split::Beside));
    rig.show("proof-beside");
    rig.follow(Command::SplitPads(Split::Below));
    rig.show("proof-below");
    rig.tell(Message::On(Paper::Page, Box::new(Message::Nothing)));
    rig.follow(Command::Check(Check::Here));
    rig.show("proof-both");
    let Paper::Pad(pad) = paper else { return };
    rig.tell(Message::Beside(What::Pad(pad), true));
    let window = rig.app.window_of(What::Pad(pad)).unwrap();
    for (wide, high) in [(420.0, 420.0), (900.0, 700.0)] {
        rig.in_window(window, Message::Sized(window, Size::new(wide, high)));
        rig.picture_in(window, &format!("proof-own-{wide}"));
        assert!(rig.says_in(window, "Not a mistake"));
    }
    rig.tell(Message::ChecksAt(4000.0));
    assert!(rig.app.settings.checks < 2000.0);
}
