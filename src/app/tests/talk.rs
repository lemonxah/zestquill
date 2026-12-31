use super::play::{GOOSE, HERS, RAIN, own};
use super::*;
use crate::play::{AsOf, DRAFT, FOOT, HEAD, Message as Own, TURNS, Tab};
use iced::widget::text_editor::{Action, Edit};
use quill_book::samples::{LATER, long};
use quill_book::{By, Desk, Mode};
use quill_local::News as Heard;
use quill_mate::{Job, Question, Slot};
use serde_json::json;
use std::collections::BTreeMap;
use std::sync::Arc;

const KNOWS: &str = "She does not know it. Mara put it behind the clock without a word [1.1].\n\n\
Two ideas for later: Mara burns it, or Jem finds the ink on her hand.";
const ASKS: &str = "What does Mara know about the letter?";
const OTHER: &str = "Nothing in the book says so. The post comes on Thursdays [1.1].";

impl Rig {
    pub fn talk(&mut self) {
        self.tell(own(Own::Tab(Tab::Talk)));
    }

    fn story(&mut self) {
        self.tell(own(Own::Tab(Tab::Story)));
    }

    pub fn hear_all(&mut self, question: &Question, text: &str) {
        self.app
            .play_heard(question.number, Heard::End(text.into()));
        self.app.seat().fresh = None;
        self.tell(Message::Nothing);
    }

    fn talked(&mut self, asks: &str, answers: &str) -> Question {
        self.say(asks);
        let question = self.until(Job::Talk);
        self.hear_all(&question, answers);
        while let Some(question) = self.app.play_asked() {
            self.hear_all(&question, "{}");
        }
        question
    }

    fn chat(&mut self) -> Vec<(By, String)> {
        let desk = self.app.seat().talk_desk();
        let pieces = self.book().leaf(desk).iter();
        pieces.map(|own| (own.by, own.text.clone())).collect()
    }

    fn chat_id(&mut self, place: usize) -> u32 {
        let desk = self.app.seat().talk_desk();
        self.book().leaf(desk)[place].id
    }

    fn at_talk() -> Self {
        let mut rig = Self::at_play();
        rig.answer(GOOSE);
        rig.talk();
        rig
    }

    pub fn chapter_files(&mut self) -> BTreeMap<String, Vec<u8>> {
        self.settle();
        let folder = self.project().folder.join("chapters");
        let files = std::fs::read_dir(folder).unwrap().map(Result::unwrap);
        let own = files.map(|file| {
            let name = file.file_name().to_string_lossy().into_owned();
            (name, std::fs::read(file.path()).unwrap())
        });
        own.collect()
    }

    pub fn tells(&self, text: &str) -> bool {
        self.texts().iter().any(|(own, _)| own.contains(text))
    }
}

#[test]
fn ten_questions_leave_the_chapters_and_the_role_play_as_they_were() {
    let mut rig = Rig::at_talk();
    let (files, turns) = (rig.chapter_files(), rig.turns());
    assert!(!files.is_empty());
    rig.show("talk-empty");
    let title = rig.book().title.clone();
    for count in 0..10 {
        rig.talked(
            &format!("Question {count}: is the marmalade logical?"),
            OTHER,
        );
    }
    assert_eq!(rig.chat().len(), 20);
    assert_eq!((rig.chapter_files(), rig.turns()), (files, turns));
    assert_eq!(rig.book().chats.len(), 1);
    assert_eq!(rig.book().title, title);
    rig.story();
    rig.say(HERS);
    let question = rig.until(Job::Tell);
    let shown = format!("{question:?}");
    assert!(shown.contains("Soup, then"));
    assert!(!shown.contains("marmalade") && !shown.contains("Thursdays"));
}

#[test]
fn a_question_is_answered_with_the_place_and_every_version_stays() {
    let mut rig = Rig::at_talk();
    rig.say(ASKS);
    let question = rig.until(Job::Talk);
    let piece = "She does not know it. Mara put it ";
    rig.app
        .play_heard(question.number, Heard::Piece(piece.into()));
    rig.show("talk-comes");
    rig.hear_all(&question, KNOWS);
    while let Some(question) = rig.app.play_asked() {
        rig.hear_all(&question, "{}");
    }
    let (_, text) = rig.chat()[1].clone();
    assert!(text.contains("without a word [Chapter 1]."), "{text}");
    assert_eq!(rig.book().chats[0].title, ASKS);
    rig.show("talk-answer");
    rig.tell(Message::Shade(Shade::Light));
    rig.show("talk-light");
    rig.tell(Message::Shade(Shade::Dark));
    let id = rig.chat_id(1);
    rig.tell(own(Own::Again(id)));
    let question = rig.until(Job::Talk);
    rig.hear_all(&question, OTHER);
    let shown = rig.chat()[1].1.clone();
    let trouble = rig.app.seat().talk.trouble.clone();
    assert!(
        shown.starts_with("Nothing in the book"),
        "{shown} {trouble:?}"
    );
    rig.tell(own(Own::Choose(id, 0)));
    assert_eq!(rig.chat()[1].1, text);
    let first = rig.chat_id(0);
    rig.tell(own(Own::Edit(first)));
    rig.show("talk-correct");
    let paste = Edit::Paste(Arc::new("Does Mara know?".into()));
    rig.tell(own(Own::Edited(Action::SelectAll)));
    rig.tell(own(Own::Edited(Action::Edit(paste))));
    rig.tell(own(Own::Keep));
    assert_eq!(rig.chat()[0].1, "Does Mara know?");
    rig.tell(own(Own::TakeOut(id)));
    assert_eq!(rig.chat().len(), 1);
    rig.follow(Command::Undo);
    assert_eq!(rig.chat()[1].1, text);
    rig.follow(Command::Undo);
    assert_eq!(rig.chat()[0].1, ASKS);
}

#[test]
fn nothing_moves_when_the_side_is_changed_and_each_keeps_its_own() {
    let mut rig = Rig::at_talk();
    rig.talked(ASKS, KNOWS);
    rig.draft("And the ink?");
    rig.story();
    assert!(rig.app.seat().story.draft.is_empty());
    rig.draft("I look at the clock");
    let ids = [HEAD, TURNS, DRAFT, FOOT];
    let bounds = |rig: &Rig| {
        let tab = rig.app.tab_in(rig.app.home);
        ids.map(|id| rig.bounds(tab.id(id)))
    };
    let (frames, own_bounds) = (rig.frames(), bounds(&rig));
    let shown = ["Story", "Side chat"].map(|name| rig.place_of(name));
    rig.show("talk-story");
    rig.tell(own(Own::Switch));
    assert_eq!((rig.frames(), bounds(&rig)), (frames.clone(), own_bounds));
    assert_eq!(["Story", "Side chat"].map(|name| rig.place_of(name)), shown);
    assert_eq!(rig.app.seat().talk.draft.text(), "And the ink?");
    rig.show("talk-draft");
    rig.say("And the ink?");
    let question = rig.until(Job::Talk);
    assert_eq!(bounds(&rig), own_bounds);
    rig.story();
    assert_eq!(bounds(&rig), own_bounds);
    rig.tell(own(Own::Enter));
    assert_eq!(bounds(&rig), own_bounds);
    rig.show("talk-story-waits");
    rig.hear_all(&question, OTHER);
    assert_eq!(bounds(&rig), own_bounds);
    let folder = rig.project().folder.clone();
    rig.talk();
    rig.draft("Half a question");
    let mut rig = rig.again();
    rig.app.play_on_paper();
    rig.follow(Command::Open(folder));
    rig.talk();
    assert_eq!(rig.app.seat().talk.draft.text(), "Half a question");
    assert_eq!(rig.chat().len(), 4);
}

#[test]
fn a_question_waits_for_the_story_and_the_story_for_the_question() {
    let mut rig = Rig::at_talk();
    rig.story();
    rig.say(HERS);
    let turn = rig.until(Job::Tell);
    rig.talk();
    rig.say(ASKS);
    assert!(rig.app.play_asked().is_none());
    let stand = |rig: &mut Rig, desk: Desk| rig.app.seat().stand(desk).unwrap_or_default();
    let desk = rig.app.seat().talk_desk();
    assert!(stand(&mut rig, desk).contains("answer for the story"));
    assert_eq!(stand(&mut rig, Desk::Story), "Writes");
    rig.show("talk-waits");
    rig.hear_all(&turn, RAIN);
    let question = rig.app.play_asked().unwrap();
    assert_eq!(question.job, Job::Talk);
    rig.story();
    rig.tell(own(Own::Press));
    assert!(rig.app.play_asked().is_none());
    assert!(stand(&mut rig, Desk::Story).contains("side chat"));
    rig.app.seat().story.since = None;
    rig.tell(own(Own::Press));
    assert!(!rig.app.seat().is_busy_at(Desk::Story));
    assert!(rig.app.seat().is_busy_at(desk));
    rig.hear_all(&question, KNOWS);
    assert_eq!(rig.chat().len(), 2);
    assert_eq!(rig.turns().last().unwrap().1, RAIN);
}

#[test]
fn a_stopped_answer_keeps_its_whole_sentences_and_can_go_on() {
    let mut rig = Rig::at_talk();
    rig.say(ASKS);
    let question = rig.until(Job::Talk);
    rig.app.seat().talk.since = None;
    rig.tell(own(Own::Press));
    assert_eq!(rig.chat().len(), 1);
    rig.app
        .play_heard(question.number, Heard::End(KNOWS.into()));
    assert_eq!(rig.chat().len(), 1);
    assert!(rig.tells("Answer"));
    rig.tell(own(Own::Press));
    let question = rig.until(Job::Talk);
    let half = "She does not know it. Mara put";
    rig.app
        .play_heard(question.number, Heard::Piece(half.into()));
    rig.app.seat().talk.since = None;
    rig.tell(own(Own::Press));
    assert_eq!(rig.chat()[1].1, "She does not know it.");
}

#[test]
fn there_can_be_several_chats_and_a_deleted_one_comes_back() {
    let mut rig = Rig::at_talk();
    rig.talked(ASKS, KNOWS);
    let first = rig.app.seat().chat;
    rig.tell(own(Own::Chat(None)));
    assert!(rig.chat().is_empty() && rig.app.seat().chat.is_none());
    assert_eq!(rig.book().chats.len(), 1);
    rig.draft("Names");
    rig.draft("");
    assert_eq!(rig.book().chats.len(), 2);
    rig.tell(own(Own::Chat(first)));
    assert_eq!((rig.book().chats.len(), rig.chat().len()), (1, 2));
    rig.tell(own(Own::Chat(None)));
    rig.talked("Names for an inn?", "The Heron. The Second Step.");
    let second = rig.app.seat().chat;
    rig.tell(own(Own::NameChat));
    rig.show("talk-name");
    rig.tell(Message::Type(Line::Name, "Names".into()));
    rig.follow(Command::TakeName);
    assert_eq!(rig.book().chat(second.unwrap()).unwrap().title, "Names");
    rig.tell(own(Own::RemoveChat));
    assert_eq!((rig.app.seat().chat, rig.chat().len()), (first, 2));
    rig.follow(Command::Undo);
    assert_eq!(rig.book().chats.len(), 2);
    rig.tell(own(Own::Chat(second)));
    assert_eq!(rig.chat().len(), 2);
    let text = rig.text(0);
    rig.tell(own(Own::Back));
    assert_eq!(rig.text(0), text);
    rig.follow(Command::Seek);
    rig.tell(Message::Type(Line::Seek, "Second Step".into()));
    rig.tell(own(Own::Chat(first)));
    rig.story();
    rig.follow(Command::Pick(0));
    assert_eq!(rig.app.seat().chat, second);
    assert_eq!(rig.app.seat().tab, Tab::Talk);
}

#[test]
fn the_answers_know_nothing_that_comes_after_the_chosen_chapter() {
    let mut rig = Rig::at_talk();
    let mut book = long();
    book.key = rig.book().key.clone();
    rig.project().replace_book(book);
    rig.talk();
    let ids: Vec<u32> = rig.book().chapters.iter().map(|own| own.id).collect();
    let places = [
        (AsOf::Chapter(ids[0]), 1),
        (AsOf::Chapter(ids[9]), 10),
        (AsOf::Whole, 20),
    ];
    for (place, reached) in places {
        rig.tell(own(Own::AsOf(place)));
        rig.say("What has happened with Tobin and the bridge?");
        let question = rig.until(Job::Talk);
        let shown = format!("{} {}", question.system, question.words);
        for (chapter, later) in LATER {
            let is_told = shown.contains(later);
            assert!(
                is_told == (chapter <= reached) || !is_told,
                "{later} {reached}"
            );
            assert!(!is_told || chapter <= reached, "{later} at {reached}");
        }
        rig.hear_all(&question, "The bridge is there [1.1].");
        while let Some(question) = rig.app.play_asked() {
            rig.hear_all(&question, "{}");
        }
    }
    rig.show("talk-as-of");
    rig.project().go_to_chapter(ids[4]);
    rig.tell(own(Own::AsOf(AsOf::Here)));
    rig.say("And now?");
    let desk = rig.app.seat().talk_desk();
    let last = rig.book().leaf(desk).last().unwrap().chapter;
    assert_eq!(last, ids[4]);
}

#[test]
fn an_answer_goes_to_the_page_only_when_it_is_put_there() {
    let mut rig = Rig::at_talk();
    rig.talked(ASKS, KNOWS);
    let (text, id) = (rig.text(0), rig.chat_id(1));
    rig.project().go_to_end();
    rig.tell(own(Own::ToPage(id)));
    let whole = "She does not know it. Mara put it behind the clock without a word.\n\nTwo ideas \
                 for later: Mara burns it, or Jem finds the ink on her hand.";
    assert_eq!(rig.text(0), format!("{text}\n\n{whole}"));
    rig.follow(Command::Undo);
    assert_eq!(rig.text(0), text);
    rig.tell(own(Own::Read(id, Action::SelectWord)));
    rig.tell(own(Own::Read(id, Action::SelectLine)));
    assert!(rig.tells("Put selection"));
    rig.show("talk-selection");
    let first = rig.book().chapters[0].id;
    rig.project().go_to_chapter(first);
    rig.tell(own(Own::ToPage(id)));
    let line = "She does not know it. Mara put it behind the clock without a word.";
    assert_eq!(rig.text(0), format!("{line}\n\n{text}"));
    rig.follow(Command::Undo);
    assert_eq!(rig.text(0), text);
}

#[test]
fn what_is_kept_is_looked_through_first() {
    let mut rig = Rig::at_talk();
    rig.talked(ASKS, KNOWS);
    let (text, id) = (rig.text(0), rig.chat_id(1));
    let notes = rig.book().notes.len();
    rig.tell(own(Own::ToNotes(id)));
    rig.show("talk-keep-reads");
    let question = rig.until(Job::Keep);
    let entries = json!({"entries": [
        "thing: The letter = It lies behind the clock, and nobody has said so.",
        "character: Mara = She knows more than she says.",
        "event: Ink = Jem finds ink on Mara's hand."
    ]});
    rig.hear_all(&question, &entries.to_string());
    rig.show("talk-keep");
    assert_eq!(rig.book().notes.len(), notes);
    rig.tell(own(Own::Entry(2, false)));
    rig.tell(own(Own::EntryName(0, "The letter without a name".into())));
    rig.tell(own(Own::EntrySlot(0, Slot::Note(Kind::History))));
    rig.tell(own(Own::Accept));
    assert!(rig.app.popup.is_none());
    let note = rig.book().notes.last().unwrap().clone();
    assert_eq!(
        (note.kind, note.name.as_str()),
        (Kind::History, "The letter without a name")
    );
    assert!(note.is_own);
    let mara = |rig: &Rig| rig.book().stage.card("Mara").unwrap().clone();
    assert!(format!("{:?}", mara(&rig)).contains("knows more than she says"));
    assert_eq!((rig.book().notes.len(), rig.text(0)), (notes + 1, text));
    rig.follow(Command::Undo);
    assert_eq!(rig.book().notes.len(), notes);
    assert!(!format!("{:?}", mara(&rig)).contains("knows more"));
    rig.tell(own(Own::ToNotes(id)));
    rig.until(Job::Keep);
    rig.tell(Message::Escape);
    assert!(!rig.app.seat().is_busy());
}

#[test]
fn a_book_that_is_written_alone_has_the_side_chat_when_it_is_called() {
    let mut rig = Rig::sample();
    rig.app.play_on_paper();
    rig.tell(own(Own::Mode(Mode::Alone)));
    assert!(!rig.app.is_play_open());
    let text = [rig.text(0), rig.text(1)];
    rig.tell(own(Own::Panel));
    assert!(rig.app.is_play_shown());
    rig.app.play_on_paper();
    rig.talked("Who has a lamp?", "The woman at the door [1.1].");
    rig.show("talk-alone");
    rig.tell(own(Own::Tab(Tab::Story)));
    rig.tell(own(Own::Switch));
    assert!(rig.tells("as of"));
    assert_eq!([rig.text(0), rig.text(1)], text);
    rig.tell(own(Own::Panel));
    assert!(!rig.app.is_play_open());
    rig.tell(own(Own::Switch));
    assert!(rig.app.is_play_shown());
    rig.tell(own(Own::Way));
    rig.show("talk-alone-way");
}

#[test]
fn the_panel_fits_from_the_least_width_to_a_whole_screen() {
    for (name, size, text) in [
        ("least", Size::new(300.0, 700.0), 14.0),
        ("large-text", Size::new(515.0, 800.0), 24.0),
        ("wide", Size::new(1600.0, 900.0), 14.0),
    ] {
        let mut rig = Rig::at_talk();
        rig.talked(ASKS, KNOWS);
        rig.tell(Message::TextSize(text));
        for tab in [Tab::Story, Tab::Talk] {
            rig.tell(own(Own::Tab(tab)));
            let project = rig.app.project.as_ref().unwrap();
            let view = rig.app.play_panel(project, rig.app.home, size);
            let view = iced::widget::container(view).width(size.width);
            let shown = rig.simulated(size, view.into());
            rig.pictured(&format!("talk-{name}-{tab:?}").to_lowercase(), shown);
        }
    }
}

#[test]
fn the_switch_for_adult_stories_holds_for_the_next_answer() {
    let mut rig = Rig::at_play();
    rig.answer(GOOSE);
    rig.say(HERS);
    let before = rig.until(Job::Tell);
    rig.hear_all(&before, RAIN);
    rig.tell(own(Own::Adult(true)));
    rig.say("I wait.");
    let after = rig.until(Job::Tell);
    assert_ne!(before.system, after.system);
    rig.hear_all(&after, GOOSE);
    rig.talk();
    rig.say(ASKS);
    let open = rig.until(Job::Talk);
    rig.hear_all(&open, OTHER);
    rig.tell(own(Own::Adult(false)));
    rig.say(ASKS);
    let mild = rig.until(Job::Talk);
    assert_ne!(open.system, mild.system);
    rig.hear_all(&mild, OTHER);
    rig.story();
    rig.say("I wait.");
    let last = rig.until(Job::Tell);
    let rules = |question: &Question| question.system.lines().take(12).collect::<String>();
    assert_eq!(rules(&last), rules(&before));
}

#[test]
#[ignore = "needs a model and the graphics card"]
fn a_real_side_chat_knows_the_book_up_to_the_place() {
    let lender = std::path::PathBuf::from(std::env::var("QUILL_LENDER").unwrap());
    let mind = std::env::var("QUILL_MIND").unwrap();
    let mind = quill_local::Mind::ALL
        .into_iter()
        .find(|own| own.entry().key == mind);
    let mut rig = Rig::at_play();
    rig.answer(GOOSE);
    let mut book = long();
    book.key = rig.book().key.clone();
    rig.project().replace_book(book);
    rig.app.play_real(lender);
    rig.app.settings.mind = mind;
    rig.talk();
    for (chapter, asks) in [
        (Some(4), "How is Tobin doing?"),
        (Some(4), "Why does Tobin hide his hand?"),
        (Some(15), "How is Tobin doing?"),
        (Some(9), "How do people get across the river now?"),
        (None, "What do the numbers in the letter mean?"),
        (None, "Give me three ideas for the next chapter."),
        (None, "What is the name of Mara's sister?"),
        (None, "What colour is Jem's hair?"),
        (Some(15), "Is Tobin alive?"),
        (Some(15), "Where is Mara and how does she feel?"),
        (None, "Who is Tobin?"),
        (None, "Does the ending fit to what happened before?"),
    ] {
        let place = chapter.map_or(AsOf::Whole, |own: usize| {
            AsOf::Chapter(rig.book().chapters[own].id)
        });
        rig.tell(own(Own::AsOf(place)));
        rig.draft(asks);
        rig.tell(own(Own::Press));
        let (start, mut first) = (Instant::now(), None);
        while rig.app.seat().is_talking() {
            assert!(start.elapsed() < Duration::from_mins(2));
            std::thread::sleep(Duration::from_millis(20));
            while let Ok(message) = rig.news.try_recv() {
                rig.tell(message);
            }
            let desk = rig.app.seat().talk_desk();
            if first.is_none() && !rig.app.seat().shown_at(desk).is_empty() {
                first = Some(start.elapsed().as_millis());
            }
        }
        let place = chapter.map_or("whole".into(), |own| format!("chapter {}", own + 1));
        let answer = rig.chat().pop().unwrap().1;
        let all = start.elapsed().as_millis();
        println!("[{place}] {asks}\nfirst {first:?} ms, all {all} ms\n{answer}\n");
    }
}
