use super::play::{GOOSE, HERS, RAIN, own};
use super::*;
use crate::play::hosted::Message as Own;
use crate::play::{FOOT, Message as Play, Tab};
use crate::proof::{Act as Check, Fact};
use quill_book::{By, Owner};
use quill_local::{Account, Mind, News as Heard, Partner, State, Who};
use quill_mate::{Job, Question};
use serde_json::json;
use std::process::Command as Process;

const CLOSE: &str = "They kiss on the bed. Mara shivers, and her fingers are warm.";
const LINE: &str = "They spend the night together.";
const LEAVES: &str = "Claude: the text leaves this computer";
const STATUS_WORDS: &str = r#"echo "$*" >> "$0.log"
echo '{"loggedIn":true,"email":"a@example.org"}'"#;
const GROK: &str = r#"echo "$*" >> "$0.log"
echo 'You are not authenticated.'"#;
const WRITER: &str = r#"case "$1" in
auth) echo '{"loggedIn":true,"email":"a@example.org"}'; exit;;
esac
read -r line
printf '%s\n' "$line" >> "$0.told"
say() { printf '{"type":"stream_event","event":{"delta":{"text":"%s"}}}\n' "$1"; }
say 'Mara puts a bucket '
say 'under the hole in the roof.'
echo '{"type":"result","is_error":false}'
exec sleep 60"#;

fn hosted(message: Own) -> Message {
    own(Play::Hosted(message))
}

fn add(folder: &Path, name: &str, script: &str) {
    let write = r#"printf '#!/bin/sh\n%s\n' "$2" > "$1" && chmod +x "$1""#;
    let mut shell = Process::new("/bin/sh");
    shell.args(["-c", write, "sh"]).arg(folder.join(name));
    assert!(shell.arg(script).status().unwrap().success());
}

fn whole(question: &Question) -> String {
    let turns = question.turns.iter().map(|(_, text)| text.as_str());
    let turns: Vec<&str> = turns.collect();
    format!(
        "{}\n{}\n{}",
        question.system,
        turns.join("\n"),
        question.words
    )
}

fn usual(question: &Question, text: &str) -> String {
    match question.job {
        Job::Tell | Job::Talk => text.to_owned(),
        Job::Read => json!({"happened": "Jem sat down.", "here": ["Jem", "Mara"]}).to_string(),
        Job::Judge => json!({"sexual": true, "young": false, "real": false}).to_string(),
        Job::Soften => json!({"line": LINE}).to_string(),
        _ => "{}".into(),
    }
}

impl Rig {
    fn hosted_by(program: Partner) -> Self {
        let mut rig = Self::at_play();
        rig.answer(GOOSE);
        rig.tell(hosted(Own::Agree(program)));
        rig.tell(Message::Escape);
        rig
    }

    fn finish(&mut self, text: &str) -> Vec<(Question, bool)> {
        let mut asked = Vec::new();
        while let Some(question) = self.app.play_asked() {
            let is_hosted = self.app.play_who().unwrap().is_hosted();
            assert_eq!(is_hosted, question.can_leave && self.is_hosted());
            let answer = Heard::End(usual(&question, text));
            self.app.play_heard(question.number, answer);
            self.app.seat().fresh = None;
            asked.push((question, is_hosted));
            assert!(asked.len() < 30);
        }
        asked
    }

    fn is_hosted(&self) -> bool {
        self.app.writers().program.is_some()
    }

    fn foot(&self) -> String {
        let marks = ["this computer", "is not sent", "Writes"];
        let texts = self.texts().into_iter().map(|own| own.0);
        let mut own = texts.filter(|text| marks.iter().any(|mark| text.contains(mark)));
        own.next_back().unwrap_or_default()
    }

    fn hear_until(&mut self, is_true: impl Fn(&Self) -> bool) {
        for _ in 0..100 {
            if is_true(self) {
                return;
            }
            self.hear();
        }
        panic!("it did not happen");
    }

    fn set_adult(&mut self) {
        self.project().set(|book| book.set_adult(true));
    }
}

fn is_same_place(before: &[(String, Rectangle)], now: &[(String, Rectangle)], what: &str) {
    let mut kept = 0;
    let is_alone = |text: &String| before.iter().filter(|own| own.0 == *text).count() == 1;
    let wide = before.iter().filter(|own| own.1.width > 0.0);
    for (text, bounds) in wide.filter(|own| is_alone(&own.0)) {
        let same = now.iter().filter(|own| own.0 == *text);
        let same: Vec<_> = same.map(|own| own.1.position()).collect();
        kept += usize::from(!same.is_empty());
        let is_there = same.is_empty() || same.contains(&bounds.position());
        assert!(is_there, "{what}: {text} {bounds:?} {same:?}");
    }
    assert!(kept > 5, "{what}: {kept}");
}

#[test]
fn a_program_is_chosen_after_a_sheet_that_says_what_is_sent() {
    let programs = tempfile::tempdir().unwrap();
    add(programs.path(), "claude", STATUS_WORDS);
    add(programs.path(), "grok", GROK);
    let mut rig = Rig::at_play();
    rig.answer(GOOSE);
    rig.app.play_accounts(programs.path().to_owned());
    rig.tell(own(Play::Minds));
    rig.hear();
    let log = programs.path().join("claude.log");
    assert!(!log.exists() && !programs.path().join("grok.log").exists());
    rig.show("host-minds-first");
    let before = rig.texts();
    assert!(rig.tells("Not asked yet") && rig.tells("Not installed"));
    rig.tell(hosted(Own::Check(Partner::Claude)));
    is_same_place(&before, &rig.texts(), "asked for the account");
    let is_in = |rig: &Rig, own| matches!(rig.app.play_ai(own).account, Account::In(_));
    rig.hear_until(|rig| {
        let ai = rig.app.play_ai(Partner::Claude);
        is_in(rig, Partner::Claude) && !ai.is_looking && !ai.models.is_empty()
    });
    assert_eq!(
        std::fs::read_to_string(&log).unwrap(),
        "auth status --json\n"
    );
    assert!(!programs.path().join("grok.log").exists());
    rig.tell(hosted(Own::Check(Partner::Grok)));
    rig.hear_until(|rig| rig.app.play_ai(Partner::Grok).account == Account::Out);
    rig.hear();
    rig.show("host-minds");
    is_same_place(&before, &rig.texts(), "signed in");
    assert!(rig.tells("Signed in as a@example.org") && rig.tells("not signed in"));
    rig.click("Choose");
    assert!(matches!(rig.app.popup, Some(Popup::Agree(Partner::Claude))));
    assert_eq!(rig.app.settings.program, None);
    rig.show("host-agree");
    for text in [
        "To Anthropic",
        "No key and no password",
        "prices of Anthropic",
    ] {
        assert!(rig.tells(text), "{text}");
    }
    rig.click("Cancel");
    assert!(matches!(rig.app.popup, Some(Popup::Minds)));
    assert!(rig.app.settings.program.is_none() && rig.app.settings.agreed.is_empty());
    rig.say(HERS);
    assert!(rig.finish(RAIN).iter().all(|(_, is_hosted)| !is_hosted));
    rig.tell(hosted(Own::Choose(Partner::Claude)));
    rig.click("Claude writes");
    assert_eq!(rig.app.settings.program, Some(Partner::Claude));
    rig.show("host-minds-used");
    let size = std::mem::replace(&mut rig.app.size, Size::new(900.0, 700.0));
    rig.show("host-minds-small");
    rig.tell(own(Play::Way));
    rig.tell(Message::Escape);
    rig.app.settings.agreed.clear();
    rig.tell(hosted(Own::Choose(Partner::Claude)));
    rig.show("host-agree-small");
    rig.click("Claude writes");
    rig.app.size = size;
    is_same_place(&before, &rig.texts(), "chosen");
    rig.tell(hosted(Own::Model(Partner::Claude, Some("opus".into()))));
    let who = rig.app.writers().program;
    let model = Some("opus".to_owned());
    let partner = Partner::Claude;
    assert_eq!(who, Some(Who::Hosted { partner, model }));
    rig.tell(own(Play::Mind(Mind::Rocinante)));
    assert_eq!(rig.app.settings.mind, Some(Mind::Rocinante));
    assert!(rig.is_hosted());
    rig.tell(hosted(Own::Leave));
    assert!(!rig.is_hosted());
    rig.tell(hosted(Own::Choose(Partner::Claude)));
    assert!(rig.is_hosted(), "the sheet comes only once");
}

#[test]
fn nothing_is_sent_by_a_choice_that_was_never_agreed_to() {
    let mut rig = Rig::at_play();
    rig.answer(GOOSE);
    rig.app.settings.program = Some(Partner::Grok);
    assert!(!rig.is_hosted());
    rig.say(HERS);
    let asked = rig.finish(RAIN);
    assert!(asked.len() > 1 && asked.iter().all(|(_, is_hosted)| !is_hosted));
}

#[test]
fn the_panel_says_who_writes_and_an_intimate_scene_stays_here() {
    let mut rig = Rig::at_play();
    rig.answer(GOOSE);
    rig.set_adult();
    let (foot, frames, before) = (rig.bounds(FOOT), rig.frames(), rig.texts());
    assert!(rig.foot().ends_with(", on this computer"), "{}", rig.foot());
    rig.tell(hosted(Own::Agree(Partner::Claude)));
    rig.tell(Message::Escape);
    let check = |rig: &Rig, text: &str| {
        assert_eq!(rig.foot(), text);
        assert_eq!((rig.bounds(FOOT), rig.frames()), (foot, frames.clone()));
    };
    check(&rig, LEAVES);
    is_same_place(&before, &rig.texts(), "a program writes");
    rig.show("host-panel");
    rig.draft(CLOSE);
    assert!(
        rig.foot()
            .ends_with("on this computer: this scene is not sent")
    );
    assert_eq!(rig.bounds(FOOT), foot);
    rig.show("host-panel-here");
    rig.draft(HERS);
    check(&rig, LEAVES);
    rig.tell(own(Play::Enter));
    let question = rig.until(Job::Tell);
    assert!(rig.app.play_who().unwrap().is_hosted() && question.can_leave);
    assert!(rig.tells("Writes: Claude"));
    assert_eq!(rig.bounds(FOOT), foot);
    let answer = Heard::End(RAIN.into());
    rig.app.play_heard(question.number, answer);
    rig.app.seat().fresh = None;
    rig.finish(RAIN);
    rig.say(CLOSE);
    let asked = rig.finish("Mara holds her hand until the lamp is out.");
    assert!(
        asked.iter().all(|(_, is_hosted)| !is_hosted),
        "{}",
        asked.len()
    );
    assert!(
        rig.foot().ends_with("this scene is not sent"),
        "{}",
        rig.foot()
    );
    rig.say("The next morning I go down to the river and wash the bowl.");
    let asked = rig.finish("The bridge is closed, and nobody says why.");
    let told = asked.iter().find(|(question, _)| question.job == Job::Tell);
    let (question, is_hosted) = told.unwrap();
    let text = whole(question);
    assert!(is_hosted & text.contains(LINE), "{text}");
    assert!(!text.contains("shivers") && !text.contains("until the lamp is out"));
    check(&rig, LEAVES);
}

#[test]
fn the_sentence_for_a_scene_is_shown_and_changed() {
    let mut rig = Rig::hosted_by(Partner::Gemini);
    rig.set_adult();
    rig.say(CLOSE);
    rig.finish("Mara holds her hand until the lamp is out.");
    rig.say("The next morning I go down to the river and wash the bowl.");
    rig.finish("The bridge is closed, and nobody says why.");
    let pieces = rig.book().pieces.iter();
    let own = pieces.filter(|own| !own.neutral.is_empty());
    let own: Vec<(u32, String)> = own.map(|own| (own.id, own.neutral.clone())).collect();
    let [(id, line)] = own.as_slice() else {
        panic!("{own:?}");
    };
    assert_eq!(line, LINE);
    let size = std::mem::replace(&mut rig.app.size, Size::new(1280.0, 1400.0));
    rig.show("host-lock");
    rig.app.size = size;
    rig.tell(hosted(Own::Line(*id)));
    rig.show("host-line");
    let before = rig.texts();
    rig.tell(hosted(Own::Type(CLOSE.into())));
    rig.show("host-line-unfit");
    is_same_place(&before, &rig.texts(), "a sentence that does not fit");
    rig.tell(hosted(Own::Type("They talk until the lamp is out.".into())));
    rig.tell(hosted(Own::KeepLine));
    assert!(rig.app.popup.is_none());
    rig.say("I ask for the key of the cellar.");
    let asked = rig.finish("\u{201c}Which one?\u{201d} says Mara.");
    let told = asked.iter().find(|(question, _)| question.job == Job::Tell);
    let text = whole(&told.unwrap().0);
    assert!(text.contains("They talk until the lamp is out."), "{text}");
    assert!(told.unwrap().1 && !text.contains(LINE));
    rig.settle();
    let rig = rig.again();
    assert_eq!(rig.app.settings.program, Some(Partner::Gemini));
}

#[test]
fn a_book_or_a_page_that_stays_here_is_never_sent() {
    let mut rig = Rig::hosted_by(Partner::Claude);
    rig.tell(own(Play::Way));
    rig.show("host-way");
    let before = rig.texts();
    rig.tell(hosted(Own::Keep(true)));
    rig.show("host-way-kept");
    is_same_place(&before, &rig.texts(), "kept here");
    rig.tell(Message::Escape);
    assert!(rig.book().is_private && !rig.is_hosted());
    assert!(rig.foot().ends_with(": this book stays here"));
    rig.show("host-panel-kept");
    rig.say(HERS);
    let asked = rig.finish(RAIN);
    assert!(asked.iter().all(|(_, is_hosted)| !is_hosted));
    rig.tell(own(Play::Minds));
    assert!(rig.tells("The open book stays on this computer"));
    rig.show("host-minds-kept");
    rig.tell(hosted(Own::Check(Partner::Claude)));
    assert!(rig.app.play_refused().is_some());
    rig.tell(Message::Escape);
    rig.tell(hosted(Own::Keep(false)));
    assert!(rig.is_hosted());
    rig.put_secret("Mara", "The ink is from a squid called Ottokar.");
    rig.say("I look at her hands.");
    let asked = rig.finish("She hides them under the cloth.");
    let sent = |asked: &[(Question, bool)]| {
        let own = asked.iter().filter(|(_, is_hosted)| *is_hosted);
        own.map(|(question, _)| whole(question)).collect::<String>()
    };
    assert!(sent(&asked).contains("Ottokar"), "{}", sent(&asked));
    rig.follow(Command::CardHere("Mara".into(), true));
    rig.follow(Command::Undo);
    assert!(!rig.book().stage.card("Mara").unwrap().is_local);
    rig.tell(Message::Choose(Chosen::Card("Mara".into())));
    rig.app.settings.side.is_open = true;
    rig.show("host-card");
    let before = rig.texts();
    rig.follow(Command::CardHere("Mara".into(), true));
    is_same_place(&before, &rig.texts(), "a card that stays here");
    rig.say("I ask her about the soup.");
    let asked = rig.finish("It is made of onions.");
    assert!(!sent(&asked).is_empty() && !sent(&asked).contains("Ottokar"));
}

#[test]
fn without_a_model_here_an_intimate_scene_is_not_written_at_all() {
    let mut rig = Rig::hosted_by(Partner::Claude);
    rig.app
        .play_states([State::Missing; Mind::ALL.len()], Some(16_000));
    rig.set_adult();
    assert_eq!(rig.foot(), LEAVES);
    rig.say(HERS);
    let asked = rig.finish(RAIN);
    assert!(asked.iter().all(|(question, _)| question.job == Job::Tell));
    rig.draft(CLOSE);
    assert_eq!(
        rig.foot(),
        "No model on this computer: this scene is not sent"
    );
    rig.tell(own(Play::Enter));
    assert!(rig.app.play_asked().is_none());
    let trouble = rig.app.seat().story.trouble.clone().unwrap();
    assert!(
        trouble.contains("A model on this computer is needed"),
        "{trouble}"
    );
    assert_eq!(rig.turns().last().unwrap(), &(By::Writer, CLOSE.to_owned()));
    rig.show("host-alone");
}

#[test]
fn who_writes_next_is_told_beside_a_trouble_too() {
    let mut rig = Rig::hosted_by(Partner::Claude);
    let (foot, frames) = (rig.bounds(FOOT), rig.frames());
    rig.say(HERS);
    let question = rig.until(Job::Tell);
    let failed = Heard::Failed("The program ended.".into());
    rig.app.play_heard(question.number, failed);
    assert!(rig.app.seat().story.trouble.is_some());
    assert!(rig.tells("Next: Claude, leaves this computer"));
    rig.show("host-trouble");
    assert_eq!((rig.bounds(FOOT), rig.frames()), (foot, frames));
    rig.tell(hosted(Own::Keep(true)));
    assert!(rig.tells("Next: on this computer"));
    assert_eq!(rig.bounds(FOOT), foot);
}

#[test]
fn the_side_chat_says_the_same() {
    let mut rig = Rig::hosted_by(Partner::Claude);
    rig.set_adult();
    rig.tell(own(Play::Tab(Tab::Talk)));
    assert!(rig.foot().ends_with(LEAVES), "{}", rig.foot());
    let foot = rig.bounds(Tab::Talk.id(FOOT));
    rig.show("host-talk");
    rig.draft("Should they make love in the next scene?");
    assert!(
        rig.foot().ends_with("this scene is not sent"),
        "{}",
        rig.foot()
    );
    assert_eq!(rig.bounds(Tab::Talk.id(FOOT)), foot);
    rig.draft("What does Mara know about the letter?");
    rig.tell(own(Play::Enter));
    let asked = rig.finish("She does not know it.");
    let told = asked.iter().find(|(question, _)| question.job == Job::Talk);
    assert!(told.unwrap().1);
}

#[test]
fn a_program_writes_the_answer_from_the_window_to_the_page() {
    let programs = tempfile::tempdir().unwrap();
    add(programs.path(), "claude", WRITER);
    let mut rig = Rig::hosted_by(Partner::Claude);
    rig.app.play_with(vec![programs.path().to_owned()]);
    rig.say(HERS);
    rig.hear_until(|rig| rig.turns().len() == 4);
    let turns = rig.turns();
    let text = "Mara puts a bucket under the hole in the roof.";
    assert_eq!(turns[3], (By::Mate, text.to_owned()));
    let told = std::fs::read_to_string(programs.path().join("claude.told")).unwrap();
    assert!(told.contains("where the fire can see me"), "{told}");
    rig.app.end();
}

impl Rig {
    fn put_secret(&mut self, name: &str, text: &str) {
        self.project().change_card(name, |card| {
            card.owner = Owner::Mate;
            card.who = text.to_owned();
        });
    }
}

#[test]
fn a_check_of_facts_stays_here() {
    let mut rig = Rig::hosted_by(Partner::Claude);
    rig.app.settings.is_looking_up = true;
    let here = Command::Check(Check::Facts(Fact::Here));
    rig.follow(here.clone());
    let question = rig.app.play_asked().unwrap();
    assert!(question.job == Job::Check && !question.can_leave);
    assert!(!rig.app.play_who().unwrap().is_hosted());
    rig.follow(Command::Check(Check::Close));
    rig.app
        .play_states([State::Missing; Mind::ALL.len()], Some(16_000));
    rig.follow(here);
    assert!(rig.app.play_asked().is_none() && rig.is_hosted());
    assert!(rig.app.check_of(crate::pads::Paper::Page).is_none());
}

#[test]
fn a_check_against_the_book_stays_here() {
    let mut rig = Rig::hosted_by(Partner::Claude);
    rig.put_secret("Mara", "She has never let a stranger in after dark.");
    let chapter = rig.book().chapters[0].id;
    rig.follow(Command::Check(Check::Chapter(chapter)));
    let question = rig.app.play_asked().unwrap();
    assert!(question.job == Job::Check && !question.can_leave);
    assert!(!rig.app.play_who().unwrap().is_hosted());
    rig.app
        .play_states([State::Missing; Mind::ALL.len()], Some(16_000));
    rig.follow(Command::Check(Check::Chapter(chapter)));
    assert!(rig.app.play_asked().is_none());
    let check = rig.app.check_of(crate::pads::Paper::Page).unwrap();
    assert!(!check.is_running());
}
