use super::play::own;
use super::*;
use crate::pads::Paper;
use crate::play::{DRAFT, FOOT, HEAD, Message as Own, TURNS, Tab};
use crate::settings::Split;
use quill_book::Mode;
use quill_mate::{Job, Question};

const LINES: &str = "The dog came up the cellar stairs one step at a time.\n\n\u{201c}Whose is \
that?\u{201d} asked Jem.";
const ANSWER: &str = "It does. Jem is wet and tired there, and the voice wants the door \
closed [1.1].\n\nThe dog barks only later, so the pad comes too early for it.";
const LATER: [&str; 3] = ["Nobody asked", "stepped aside", "scrubbing the same table"];

impl Rig {
    fn with_lines(&mut self) -> u32 {
        self.app.play_on_paper();
        let hits = self
            .project()
            .page
            .pages
            .find("She looked up", quill_book::find::How::default());
        self.project().page.go(hits[0].0);
        self.follow(Command::PadHere(false));
        self.write(LINES);
        self.book().pads.last().unwrap().id
    }

    fn with_window(&mut self) -> (u32, window::Id) {
        let pad = self.with_lines();
        self.tell(Message::Beside(What::Pad(pad), true));
        (pad, self.app.window_of(What::Pad(pad)).unwrap())
    }

    pub fn in_window(&mut self, window: window::Id, message: Message) {
        self.tell(Message::In(window, Box::new(message)));
    }

    pub fn press_in(&mut self, window: window::Id, text: &str) {
        let size = self.app.size_of(window);
        let mut shown = self.simulated(size, self.app.view_in(window));
        shown
            .click(text)
            .unwrap_or_else(|error| panic!("{text}: {error}"));
        let messages: Vec<Message> = shown.into_messages().collect();
        assert!(!messages.is_empty(), "nothing happens at {text}");
        messages.into_iter().for_each(|message| self.tell(message));
    }

    fn texts_in(&self, window: window::Id) -> Vec<(String, Rectangle)> {
        let size = self.app.size_of(window);
        let mut shown = self.simulated(size, self.app.view_in(window));
        let mut found = Vec::new();
        let all = |candidate: Candidate<'_>| -> Option<()> {
            if let Candidate::Text {
                content, bounds, ..
            } = candidate
            {
                found.push((content.to_owned(), bounds));
            }
            None
        };
        let _ = shown.find(all);
        found
    }

    pub fn says_in(&self, window: window::Id, text: &str) -> bool {
        let texts = self.texts_in(window);
        texts.iter().any(|(own, _)| own.contains(text))
    }

    pub fn picture_in(&self, window: window::Id, name: &str) {
        let size = self.app.size_of(window);
        self.pictured(name, self.simulated(size, self.app.view_in(window)));
    }

    fn here(&self) -> String {
        self.app.here_name(self.app.project.as_ref().unwrap())
    }

    fn asked(&mut self, words: &str) -> Question {
        self.app.play_on_paper();
        self.say(words);
        self.until(Job::Talk)
    }
}

fn all(question: &Question) -> String {
    format!("{question:?}")
}

#[test]
fn a_question_from_a_pad_is_about_its_place_and_its_text() {
    let mut rig = Rig::sample();
    let pad = rig.with_lines();
    rig.show("ask-pad");
    rig.click("Ask");
    assert_eq!(rig.app.tab_in(rig.app.home), Tab::Talk);
    assert!(rig.app.is_play_shown() && rig.app.seat().talk.draft.is_empty());
    rig.show("ask-docked");
    let place =
        "Pad 1, The Inn at the Ford, before: She looked up. The door was open a hand\u{2019}s";
    assert_eq!(rig.here(), format!("{place}\u{2026}"));
    rig.show("ask-docked");
    let question = rig.asked("Does this fit?");
    let told = all(&question);
    assert!(told.contains("The dog came up the cellar stairs one step"));
    assert!(told.contains("in the middle of chapter 1"), "{told}");
    assert!(told.contains("letting the cold in"));
    for later in LATER {
        assert!(!told.contains(later), "{later}");
    }
    rig.hear_all(&question, ANSWER);
    assert!(rig.tells("as of The Inn at the Ford, before: She"));
    rig.show("ask-docked-answer");
    rig.tell(Message::Shade(Shade::Light));
    rig.show("ask-docked-light");
    let asks: Vec<_> = rig.book().chats[0]
        .pieces
        .iter()
        .map(|own| rig.book().ask_of(own))
        .collect();
    assert_eq!((asks[0].pad, asks[1].pad), (Some(pad), Some(pad)));
    rig.settle();
    let folder = rig.project().folder.clone();
    let mut rig = rig.again();
    rig.app.play_on_paper();
    rig.follow(Command::Open(folder));
    rig.talk();
    let known: Vec<_> = rig.book().chats[0]
        .pieces
        .iter()
        .map(|own| rig.book().ask_of(own))
        .collect();
    assert_eq!(known, asks);
    assert!(rig.tells("as of The Inn at the Ford, before: She"));
    let answer = rig.book().chats[0].pieces[1].id;
    rig.tell(own(Own::Again(answer)));
    let again = rig.until(Job::Talk);
    assert_eq!(all(&again).replace(&again.number.to_string(), ""), {
        all(&question).replace(&question.number.to_string(), "")
    });
}

#[test]
fn what_is_selected_is_quoted_into_the_field() {
    let mut rig = Rig::sample();
    rig.with_lines();
    rig.act(Act::All);
    rig.click("Ask");
    let draft = |rig: &mut Rig| rig.app.seat().talk.draft.text();
    let quote = format!("\u{201c}{LINES}\u{201d}\n\n");
    assert_eq!(draft(&mut rig), quote);
    rig.show("ask-quote");
    rig.follow(Command::Ask);
    assert_eq!(draft(&mut rig), format!("{quote}\n\n{quote}"));
    rig.tell(own(Own::Back));
    assert_eq!(draft(&mut rig), quote);
    rig.tell(own(Own::Back));
    rig.act(Act::Paste("word ".repeat(500)));
    rig.act(Act::All);
    rig.follow(Command::Ask);
    let long = draft(&mut rig);
    assert!(long.ends_with("word \u{2026}\u{201d}\n\n"));
    assert_eq!(long.matches("word").count(), 400);
}

#[test]
fn the_text_of_an_answer_goes_onto_the_pad_when_the_question_came_from_there() {
    let mut rig = Rig::sample();
    let pad = rig.with_lines();
    let page = [rig.text(0), rig.text(1)];
    rig.follow(Command::Ask);
    let question = rig.asked("Another line?");
    rig.hear_all(&question, "The *lamp* went out.");
    let answer = rig.book().chats[0].pieces[1].id;
    rig.click("Put on the pad");
    let text = |rig: &Rig| rig.book().pad(pad).unwrap().text.clone();
    assert_eq!(text(&rig), format!("{LINES}\n\nThe *lamp* went out."));
    assert_eq!([rig.text(0), rig.text(1)], page);
    let undo = rig.app.told.as_ref().unwrap().way.clone().unwrap();
    rig.follow(undo);
    assert_eq!(text(&rig), LINES);
    rig.follow(Command::Pads);
    assert!(rig.tells("Put on the page"));
    rig.tell(own(Own::ToPage(answer)));
    assert_ne!([rig.text(0), rig.text(1)], page);
    assert_eq!(text(&rig), LINES);
}

#[test]
fn the_side_chat_stands_beside_a_pad_in_its_own_window() {
    let mut rig = Rig::sample();
    let (pad, window) = rig.with_window();
    let home = rig.app.home;
    rig.in_window(window, Message::Sized(window, Size::new(1100.0, 860.0)));
    rig.picture_in(window, "ask-own-closed");
    rig.press_in(window, "Ask");
    assert_eq!(rig.app.talk_pad(), Some(pad));
    assert_eq!(rig.app.tab_in(home), Tab::Story);
    assert!(rig.app.is_play_shown() && rig.says_in(window, "Side chat"));
    assert!(rig.here().starts_with("Pad 1, The Inn at the Ford"));
    let question = rig.asked("Does this fit?");
    assert!(all(&question).contains("The dog came up the cellar stairs"));
    rig.picture_in(window, "ask-own-waits");
    rig.show("ask-own-home");
    rig.hear_all(&question, ANSWER);
    rig.picture_in(window, "ask-own-answer");
    rig.tell(Message::Shade(Shade::Light));
    rig.picture_in(window, "ask-own-light");
    rig.tell(Message::Shade(Shade::Dark));
    rig.in_window(window, own(Own::Way));
    assert_eq!(rig.app.popup_at, window);
    rig.in_window(window, Message::Close);
    rig.in_window(home, own(Own::Tab(Tab::Talk)));
    assert_eq!(
        (rig.app.talk_pad(), rig.app.tab_in(home)),
        (None, Tab::Talk)
    );
    assert!(rig.app.is_play_shown() && !rig.says_in(window, "Side chat"));
    let key = |message: Own| Message::Heard(window, Box::new(own(message)));
    rig.tell(key(Own::Panel));
    assert_eq!(rig.app.talk_pad(), Some(pad));
    rig.tell(key(Own::Switch));
    assert_eq!(rig.app.talk_pad(), Some(pad));
    rig.tell(key(Own::Panel));
    assert_eq!(
        (rig.app.talk_pad(), rig.app.tab_in(home)),
        (None, Tab::Story)
    );
}

#[test]
fn the_side_chat_comes_back_with_the_window_of_its_pad() {
    let mut rig = Rig::sample();
    let (pad, window) = rig.with_window();
    rig.in_window(window, Message::Do(Command::Ask));
    rig.in_window(window, Message::Shut);
    assert_eq!((rig.app.panes.len(), rig.app.talk_pad()), (0, None));
    rig.follow(Command::OpenPad(pad));
    assert_eq!(rig.app.talk_pad(), Some(pad));
    let folder = rig.project().folder.clone();
    let mut rig = rig.again();
    rig.app.play_on_paper();
    rig.app.open(&folder).unwrap();
    rig.tell(Message::Nothing);
    assert_eq!((rig.app.panes.len(), rig.app.talk_pad()), (1, Some(pad)));
    let window = rig.app.window_of(What::Pad(pad)).unwrap();
    assert!(rig.says_in(window, "Side chat"));
    rig.tell(own(Own::Mode(Mode::Alone)));
    let home = rig.app.home;
    rig.in_window(home, own(Own::Panel));
    assert!(rig.app.is_play_shown() && rig.app.talk_pad().is_none());
    rig.in_window(window, own(Own::Panel));
    assert!(!rig.app.is_play_shown() && rig.app.talk_pad() == Some(pad));
    rig.in_window(home, own(Own::Panel));
    rig.in_window(home, Message::Beside(What::Play, true));
    let what: Vec<What> = rig.app.panes.iter().map(|pane| pane.what).collect();
    assert_eq!(what, [What::Pad(pad), What::Play]);
    assert_eq!(rig.app.talk_pad(), None);
    rig.in_window(window, own(Own::Panel));
    assert_eq!(rig.app.panes.len(), 1);
    rig.follow(Command::RemovePad(pad));
    let what: Vec<What> = rig.app.panes.iter().map(|pane| pane.what).collect();
    assert_eq!((what, rig.app.talk_pad()), (vec![What::Play], None));
}

#[test]
fn nothing_moves_in_the_window_of_a_pad_while_an_answer_comes() {
    let mut rig = Rig::sample();
    let (pad, window) = rig.with_window();
    for (name, wide) in [("wide", 1100.0), ("first", 800.0), ("least", 480.0)] {
        let size = Size::new(wide, 700.0);
        rig.in_window(window, Message::Sized(window, size));
        let page = |rig: &Rig| {
            let mut shown = rig.simulated(size, rig.app.view_in(window));
            shown
                .find(selector::id(Paper::Pad(pad).id()))
                .unwrap()
                .bounds()
        };
        rig.in_window(window, Message::Do(Command::Ask));
        let places = |rig: &Rig| {
            let mut shown = rig.simulated(size, rig.app.view_in(window));
            let ids = [HEAD, TURNS, DRAFT, FOOT].map(|id| Tab::Talk.id(id));
            let own = ids.map(|id| shown.find(selector::id(id)).unwrap().bounds());
            let names = ["Side chat", "Put into the book", "Show"];
            let texts = rig.texts_in(window);
            let texts = names.map(|name| texts.iter().find(|own| own.0 == name).unwrap().1);
            (own, page(rig), texts)
        };
        let first = places(&rig);
        assert!(first.1.width >= 300.0, "{name}: {:?}", first.1);
        let is_beside = first.1.x + first.1.width <= first.0[0].x;
        assert_eq!(is_beside, wide > 700.0);
        let question = rig.asked("Does this fit?");
        assert_eq!(places(&rig), first, "{name} asked");
        rig.picture_in(window, &format!("ask-{name}"));
        rig.hear_all(&question, ANSWER);
        assert_eq!(places(&rig), first, "{name} answered");
        rig.in_window(window, own(Own::Panel));
        assert_eq!(page(&rig).x, first.1.x);
    }
}

#[test]
fn a_passage_of_the_page_can_be_asked_about() {
    let mut rig = Rig::sample();
    rig.app.play_on_paper();
    rig.follow(Command::SplitPads(Split::Whole));
    let hits = rig.project().page.pages.find(
        "You are letting the cold in",
        quill_book::find::How::default(),
    );
    let (from, until) = hits[0];
    rig.project().page.select(from, until);
    rig.tell(Message::Menu(popup::Target::Text, Point::new(500.0, 300.0)));
    rig.show("ask-menu");
    rig.click("Ask about this");
    assert!(rig.app.popup.is_none() && rig.app.is_play_shown());
    let quote = "\u{201c}You are letting the cold in\u{201d}\n\n";
    assert_eq!(rig.app.seat().talk.draft.text(), quote);
    let ask = rig.asked("Who says this?");
    assert!(all(&ask).contains("Who says this?"));
    let piece = rig.book().chats[0].pieces[0].clone();
    assert_eq!(rig.book().ask_of(&piece).pad, None);
}
