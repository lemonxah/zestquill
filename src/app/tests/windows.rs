use super::play::{GOOSE, HERS, RAIN, own};
use super::*;
use crate::play::{DRAFT, Message as Own};
use iced::{Event, event};
use quill_book::Mode;
use quill_local::News as Heard;
use quill_mate::Job;

impl Rig {
    fn window(&self) -> window::Id {
        self.app.panes[0].id
    }

    fn beside(&self) -> Simulator<'_, Message> {
        let window = self.window();
        self.simulated(self.app.size_of(window), self.app.view_in(window))
    }

    fn shown(&self) -> Vec<String> {
        self.frames().into_iter().map(|(id, _)| id).collect()
    }

    fn title(&self) -> String {
        self.app.title_in(self.window())
    }
}

fn press(rig: &mut Rig, window: window::Id, message: Message) {
    rig.tell(Message::Heard(window, Box::new(message)));
}

fn told(rig: &mut Rig, window: window::Id, message: Message) {
    rig.tell(Message::In(window, Box::new(message)));
}

#[test]
fn a_window_names_itself_in_everything_that_it_tells() {
    let window = window::Id::unique();
    let heard = |event: window::Event| {
        let heard = keys::heard(Event::Window(event), event::Status::Ignored, window);
        format!("{:?}", heard.unwrap())
    };
    let own = |message: Message| format!("{:?}", Message::In(window, Box::new(message)));
    assert_eq!(heard(window::Event::CloseRequested), own(Message::Shut));
    assert_eq!(heard(window::Event::Focused), own(Message::Focus(true)));
    let size = Size::new(300.0, 200.0);
    let sized = own(Message::Sized(window, size));
    assert_eq!(heard(window::Event::Resized(size)), sized);
    let scaled = own(Message::Scaled(window, 1.5));
    assert_eq!(heard(window::Event::Rescaled(1.5)), scaled);
}

#[test]
fn a_note_and_a_popup_stay_in_the_window_where_they_came_up() {
    let mut rig = Rig::sample();
    let (home, other) = (rig.app.home, window::Id::unique());
    told(&mut rig, other, Message::Do(Command::About));
    assert!(rig.app.popup.is_some());
    assert!(rig.texts().iter().all(|(text, _)| text != "About"));
    told(&mut rig, home, Message::Do(Command::About));
    assert!(rig.texts().iter().any(|(text, _)| text == "About"));
    told(&mut rig, home, Message::Close);
    let first = rig.book().chapters[0].id;
    told(&mut rig, home, Message::Do(Command::RemoveChapter(first)));
    assert_eq!(rig.app.told.as_ref().unwrap().at, home);
    let size = rig.app.size;
    let small = Size::new(300.0, 200.0);
    told(&mut rig, other, Message::Sized(other, small));
    assert_eq!(rig.app.size, size);
    told(&mut rig, home, Message::Sized(home, small));
    assert_eq!(rig.app.size, small);
}

#[test]
fn the_role_play_goes_into_a_window_of_its_own_and_back() {
    let mut rig = Rig::at_play();
    rig.answer(GOOSE);
    rig.app.size = Size::new(1280.0, 800.0);
    rig.tell(Message::Beside(What::Play, true));
    assert_eq!(rig.app.panes.len(), 1);
    assert!(rig.app.is_play_own() && !rig.app.is_play_open());
    assert_eq!(
        rig.title(),
        "Role play \u{2013} The Post Comes on Thursdays \u{2013} zestquill"
    );
    rig.app.choose(Chosen::Card("Mara".into()));
    assert!(rig.app.is_card_open());
    rig.show("beside-book");
    rig.pictured("beside-play", rig.beside());
    let window = rig.window();
    rig.draft(HERS);
    told(&mut rig, window, own(Own::Enter));
    let question = rig.until(Job::Tell);
    rig.app
        .play_heard(question.number, Heard::Piece("She puts a bucket ".into()));
    told(&mut rig, window, Message::Shut);
    assert!(rig.app.panes.is_empty() && rig.app.is_play_shown());
    assert_eq!(rig.app.here, rig.app.home);
    rig.app.play_heard(question.number, Heard::End(RAIN.into()));
    assert_eq!(rig.turns().last().unwrap().1, RAIN);
}

#[test]
fn the_window_of_the_role_play_knows_only_its_own_keys() {
    let mut rig = Rig::at_play();
    rig.answer(GOOSE);
    rig.tell(Message::Beside(What::Play, true));
    let window = rig.window();
    press(&mut rig, window, Message::Do(Command::ListPanel));
    assert!(rig.app.settings.list.is_open);
    press(&mut rig, window, own(Own::Way));
    assert_eq!(rig.app.popup_at, window);
    rig.pictured("beside-popup", rig.beside());
    let home = rig.app.home;
    press(&mut rig, home, Message::Escape);
    assert!(rig.app.popup.is_some());
    press(&mut rig, window, Message::Escape);
    assert!(rig.app.popup.is_none());
    let text = rig.text(0);
    rig.write(" More.");
    assert_ne!(rig.text(0), text);
    press(&mut rig, window, Message::Do(Command::Undo));
    assert_eq!(rig.text(0), text);
    press(&mut rig, window, Message::Shut);
    assert!(rig.app.panes.is_empty() && rig.app.project.is_some());
}

#[test]
fn the_window_and_its_size_are_kept_for_each_book() {
    let mut rig = Rig::at_play();
    rig.tell(Message::Beside(What::Play, true));
    let window = rig.window();
    let size = Size::new(720.0, 1100.0);
    rig.tell(Message::Kept(window, size, false));
    rig.tell(Message::Kept(window, Size::new(2000.0, 1400.0), true));
    let folder = rig.project().folder.clone();
    rig.make("Another Book");
    assert!(rig.app.panes.is_empty());
    let mut rig = rig.again();
    rig.app.open(&folder).unwrap();
    rig.tell(Message::Nothing);
    assert_eq!((rig.app.panes.len(), rig.app.panes[0].size), (1, size));
    rig.tell(own(Own::Mode(Mode::Alone)));
    assert!(rig.app.panes.is_empty());
    rig.tell(own(Own::Mode(Mode::Play)));
    assert_eq!(rig.app.panes.len(), 1);
}

#[test]
fn a_wide_window_keeps_the_lines_short_and_the_field_grows_with_the_height() {
    let mut rig = Rig::at_play();
    rig.answer(GOOSE);
    rig.tell(Message::Beside(What::Play, true));
    let window = rig.window();
    let mut heights = Vec::new();
    for (name, size) in [
        ("beside-small", Size::new(400.0, 480.0)),
        ("beside-wide", Size::new(1400.0, 900.0)),
        ("beside-high", Size::new(700.0, 1400.0)),
    ] {
        told(&mut rig, window, Message::Sized(window, size));
        let mut shown = rig.beside();
        let field = shown.find(selector::id(DRAFT)).unwrap().bounds();
        assert!(field.width <= 700.0 && field.x >= 0.0);
        assert!(field.y + field.height <= size.height);
        heights.push(field.height);
        rig.pictured(name, rig.beside());
    }
    assert!(
        heights.is_sorted() && heights[2] > heights[0] * 2.0,
        "{heights:?}"
    );
}

#[test]
fn the_docked_role_play_changes_sides_and_leaves_the_card_its_place() {
    let mut rig = Rig::at_play();
    rig.answer(GOOSE);
    rig.app.size = Size::new(1600.0, 900.0);
    let place = |rig: &Rig, id: &str| {
        let frames = rig.frames();
        let own = frames.into_iter().find(|(own, _)| own == id);
        own.unwrap_or_else(|| panic!("{id} is not shown")).1
    };
    rig.tell(own(Own::Side));
    let (play, middle) = (place(&rig, PLAY), place(&rig, MIDDLE));
    assert!(play.x + play.width <= middle.x);
    rig.app.choose(Chosen::Card("Mara".into()));
    assert!(place(&rig, SIDE).x > place(&rig, MIDDLE).x);
    assert_eq!(place(&rig, PLAY), play);
    rig.show("left-and-card");
    rig.app.size = Size::new(1280.0, 800.0);
    assert!(rig.shown().contains(&SIDE.to_owned()));
    assert!(!rig.shown().contains(&PLAY.to_owned()));
    rig.tell(own(Own::Panel));
    assert!(rig.shown().contains(&PLAY.to_owned()));
    rig.show("left");
    rig.app.size = Size::new(900.0, 600.0);
    rig.show("left-least");
    rig.tell(own(Own::Side));
    assert!(rig.shown().contains(&SIDE.to_owned()));
}
