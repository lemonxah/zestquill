use super::*;
use crate::pads::Paper;
use crate::settings::Split;
use iced::mouse::{self, Button};

const DRAFT: &str = "The dog came up the cellar stairs one step at a time, and nobody at the long \
table looked at it.\n\n\u{201c}Whose is that?\u{201d} asked Jem.\n\n\u{201c}The *house\u{2019}s*,\
\u{201d} said the woman.";

impl Rig {
    fn pad(&self) -> &quill_book::Pad {
        self.book().pads.last().unwrap()
    }

    pub fn pad_shown(&self) -> Option<u32> {
        self.app.project.as_ref().and_then(Project::pad_shown)
    }

    fn pinned(&mut self) -> String {
        let id = self.pad().id;
        self.project().pin_name(id)
    }

    fn page_text(&self) -> (String, String) {
        (self.text(0), self.text(1))
    }

    pub fn go_to(&mut self, words: &str) {
        let project = self.project();
        let hits = project
            .page
            .pages
            .find(words, quill_book::find::How::default());
        project.page.go(hits[0].0);
    }

    fn push(&mut self, button: Button, at: Point) {
        let mut shown = self.simulator();
        shown.point_at(at);
        shown.simulate([
            iced::Event::Mouse(mouse::Event::ButtonPressed(button)),
            iced::Event::Mouse(mouse::Event::ButtonReleased(button)),
        ]);
        let messages: Vec<Message> = shown.into_messages().collect();
        assert!(!messages.is_empty(), "nothing happens at {at:?}");
        messages.into_iter().for_each(|message| self.tell(message));
    }

    fn flag(&self) -> Rectangle {
        let bounds = self.frame_of(PAGE);
        let page = &self.app.project.as_ref().unwrap().page;
        let places = page.flag_places(bounds, self.app.style.paint().size);
        assert_eq!(places.len(), 1);
        places[0]
    }

    pub fn frame_of(&self, id: &str) -> Rectangle {
        let own = self.frames().into_iter().find(|own| own.0 == id);
        own.unwrap_or_else(|| panic!("{id} is not shown")).1
    }

    fn with_pad(&mut self, words: &str, is_after: bool) -> u32 {
        self.go_to(words);
        self.follow(Command::PadHere(is_after));
        self.write(DRAFT);
        self.pad().id
    }
}

#[test]
fn a_pad_is_made_with_one_press_and_is_no_part_of_the_book() {
    let mut rig = Rig::sample();
    let (texts, words) = (rig.page_text(), rig.project().words());
    rig.tell(Message::Section(Section::Pads));
    rig.show("pads-none");
    rig.click("New scratch pad");
    assert_eq!(rig.pad_shown(), Some(rig.pad().id));
    rig.write(DRAFT);
    rig.act(Act::Enter);
    rig.act(Act::Put("Nobody laughed.".into()));
    let text = format!("{DRAFT}\n\nNobody laughed.");
    assert_eq!(
        (rig.pad().text.as_str(), rig.pad().name.as_str()),
        (text.as_str(), "Pad 1")
    );
    assert_eq!((rig.page_text(), rig.project().words()), (texts, words));
    assert_eq!(rig.pinned(), "At the end of the book");
    rig.show("pads-whole");
    rig.settle();
    let folder = rig.project().folder.clone();
    let file = std::fs::read_to_string(folder.join("pads/pad-1.md")).unwrap();
    assert!(file.ends_with("\n\nNobody laughed.\n"), "{file}");
    rig.tell(Message::Do(Command::Pads));
    assert!(rig.pad_shown().is_none());
    rig.tell(Message::Do(Command::Pads));
    let mut rig = rig.again();
    rig.app.open(&folder).unwrap();
    rig.tell(Message::Nothing);
    assert_eq!(rig.pad().text, text);
    assert_eq!(rig.pad_shown(), Some(rig.pad().id));
    rig.act(Act::Put(" Again.".into()));
    assert!(rig.pad().text.ends_with("laughed. Again."));
}

#[test]
fn the_text_of_a_pad_goes_into_the_book_at_its_place_and_back_out() {
    let mut rig = Rig::sample();
    let texts = rig.page_text();
    let id = rig.with_pad("She looked up", false);
    assert_eq!(
        rig.pinned(),
        "Before \u{201c}She looked up. The door was\u{2026}\u{201d}, The Inn at the Ford"
    );
    rig.click("Put into the book");
    let new = texts
        .0
        .replace("She looked up", &format!("{DRAFT}\n\nShe looked up"));
    assert_eq!(rig.text(0), new);
    assert!(rig.pad().is_used && rig.pad().text == DRAFT);
    assert!(rig.pinned().starts_with("After \u{201c}The house"));
    rig.show("pads-put");
    rig.act(Act::Undo);
    assert_eq!(
        (rig.page_text(), rig.pad().text.as_str()),
        (texts.clone(), DRAFT)
    );
    assert!(!rig.pad().is_used);
    rig.act(Act::Redo);
    assert_eq!(rig.text(0), new);
    rig.act(Act::Undo);
    rig.act(Act::Undo);
    assert_eq!(rig.pad().text, "");
    rig.act(Act::Redo);
    assert_eq!((rig.pad().text.as_str(), rig.page_text()), (DRAFT, texts));
    rig.follow(Command::PutPad(id));
    rig.follow(Command::EmptyPad(id));
    assert_eq!((rig.pad().text.as_str(), rig.pad().is_used), ("", false));
    assert_eq!(
        rig.app.told.as_ref().unwrap().way,
        Some(Command::UndoPad(id))
    );
    rig.follow(Command::UndoPad(id));
    assert_eq!((rig.pad().text.as_str(), rig.text(0)), (DRAFT, new));
}

#[test]
fn a_right_click_on_a_paragraph_makes_a_pad_and_its_mark_opens_it() {
    let mut rig = Rig::sample();
    rig.follow(Command::GoToChapter(rig.book().chapters[0].id));
    let page = rig.frame_of(PAGE);
    let at = Point::new(page.center_x(), page.y + 330.0);
    rig.push(Button::Right, at);
    rig.show("pads-menu");
    rig.click("Scratch pad after this");
    rig.write(DRAFT);
    let pin = rig.pad().pin.clone().unwrap();
    assert!(pin.is_after && !pin.words.is_empty());
    rig.follow(Command::Pads);
    assert!(rig.pad_shown().is_none());
    rig.show("pads-mark");
    let flag = rig.flag();
    rig.push(Button::Left, flag.center());
    assert_eq!(rig.pad_shown(), Some(rig.pad().id));
    rig.app.size = Size::new(900.0, 600.0);
    rig.follow(Command::OpenPad(rig.pad().id));
    rig.show("pads-least");
    rig.follow(Command::Pads);
    rig.show("pads-mark-least");
    assert!(rig.flag().width >= 30.0);
}

#[test]
fn the_place_of_a_pad_is_moved_with_a_click_and_kept_when_the_text_changes() {
    let mut rig = Rig::sample();
    let id = rig.with_pad("Nobody asked", true);
    rig.click("Move");
    assert!(rig.pad_shown().is_none());
    rig.show("pads-move");
    rig.tell(Message::Escape);
    assert_eq!(rig.pad_shown(), Some(id));
    let old = rig.pinned();
    rig.click("Move");
    let page = rig.frame_of(PAGE);
    rig.push(Button::Left, Point::new(page.center_x(), page.y + 40.0));
    assert_eq!(rig.pad_shown(), Some(id));
    let new = rig.pinned();
    assert_ne!(new, old);
    rig.follow(Command::Undo);
    assert_eq!(rig.pinned(), old);
    rig.click("To the end of the book");
    assert_eq!(rig.pinned(), "At the end of the book");
    rig.follow(Command::Undo);
    rig.follow(Command::Pads);
    rig.go_to("Nobody asked");
    rig.act(Act::Press(Point::ORIGIN, 1, false));
    rig.act(Act::Paste("It is late.\n\n".into()));
    assert_eq!(rig.pinned(), old);
    let hits = rig
        .project()
        .page
        .pages
        .find("Nobody asked", quill_book::find::How::default());
    let place = hits[0].0;
    let (from, until) = rig.project().page.pages.paragraph(place);
    rig.project().page.select(from, until);
    rig.act(Act::Erase(Step::Left));
    assert!(rig.pad().is_moved && rig.pad().text == DRAFT);
    let told = "Its paragraph was removed. Now after \u{201c}Jem put the coins away";
    let now = rig.pinned();
    assert!(now.starts_with(told), "{now}");
    rig.follow(Command::OpenPad(id));
    rig.show("pads-lost");
    rig.follow(Command::RemovePad(id));
    assert!(rig.book().pads.is_empty() && rig.pad_shown().is_none());
    rig.follow(Command::Undo);
    assert_eq!(
        (rig.pad().text.as_str(), rig.pad_shown()),
        (DRAFT, Some(id))
    );
}

#[test]
fn the_page_and_the_pad_stand_beside_each_other_and_each_has_its_own_steps() {
    let mut rig = Rig::sample();
    let texts = rig.page_text();
    let id = rig.with_pad("She looked up", false);
    let paper = Paper::Pad(id);
    for (split, name) in [(Split::Below, "pads-below"), (Split::Beside, "pads-beside")] {
        rig.follow(Command::SplitPads(split));
        rig.show(name);
        rig.app.size = Size::new(900.0, 600.0);
        rig.follow(Command::OpenPad(id));
        rig.show(&format!("{name}-least"));
        rig.app.size = Size::new(1600.0, 900.0);
        rig.show(&format!("{name}-wide"));
        let page = rig.frame_of(PAGE);
        rig.push(Button::Left, Point::new(page.center_x(), page.y + 60.0));
        assert_eq!(rig.app.paper_in_use(), Paper::Page);
        rig.act(Act::Put("X".into()));
        assert_ne!(rig.page_text(), texts);
        rig.follow(Command::Back);
        assert_eq!(rig.page_text(), texts);
        let on_pad = |act: Act| Message::On(paper, Box::new(Message::Act(act)));
        rig.tell(on_pad(Act::Put("Y".into())));
        assert_eq!(rig.app.paper_in_use(), paper);
        assert_ne!(rig.pad().text, DRAFT);
        rig.follow(Command::Back);
        assert_eq!(
            (rig.pad().text.as_str(), rig.page_text()),
            (DRAFT, texts.clone())
        );
    }
    rig.tell(Message::PadPart(0.7));
    assert!((rig.app.settings.pads.beside - 0.7).abs() < 0.01);
    rig.follow(Command::GoToChapter(rig.book().chapters[1].id));
    assert_eq!(rig.pad_shown(), Some(id));
    rig.follow(Command::SplitPads(Split::Whole));
    rig.follow(Command::GoToChapter(rig.book().chapters[1].id));
    assert!(rig.pad_shown().is_none());
}

#[test]
fn pads_open_in_windows_of_their_own_and_all_write_the_same_book() {
    let mut rig = Rig::sample();
    let texts = rig.page_text();
    let one = rig.with_pad("She looked up", false);
    rig.tell(Message::Beside(What::Pad(one), true));
    assert_eq!((rig.app.panes.len(), rig.pad_shown()), (1, None));
    rig.go_to("Morning came");
    rig.follow(Command::PadHere(false));
    let two = rig.pad().id;
    assert_eq!(rig.app.panes.len(), 2);
    let window = |rig: &Rig, id: u32| rig.app.window_of(What::Pad(id)).unwrap();
    let (first, second) = (window(&rig, one), window(&rig, two));
    let told = |rig: &mut Rig, window: window::Id, message: Message| {
        rig.tell(Message::In(window, Box::new(message)));
    };
    told(&mut rig, second, Message::Act(Act::Put("Quiet.".into())));
    assert_eq!(
        (rig.pad().text.as_str(), rig.page_text()),
        ("Quiet.", texts.clone())
    );
    let title = "Pad 2 \u{2013} The Post Comes on Thursdays \u{2013} zestquill";
    assert_eq!(rig.app.title_in(second), title);
    for (name, size) in [
        ("pads-own", Size::new(800.0, 860.0)),
        ("pads-own-least", Size::new(480.0, 420.0)),
    ] {
        told(&mut rig, first, Message::Sized(first, size));
        rig.pictured(name, rig.simulated(size, rig.app.view_in(first)));
    }
    let home = rig.app.home;
    told(&mut rig, home, Message::Act(Act::Put("Z".into())));
    assert_ne!(rig.page_text(), texts);
    let key = |command: Command| Box::new(Message::Do(command));
    rig.tell(Message::Heard(second, key(Command::Back)));
    assert_eq!(rig.pad().text, "");
    rig.tell(Message::Heard(second, key(Command::Ahead)));
    rig.tell(Message::Heard(second, key(Command::ListPanel)));
    assert!(rig.app.settings.list.is_open);
    rig.tell(Message::Heard(home, key(Command::Back)));
    assert_eq!(rig.page_text(), texts);
    told(&mut rig, second, Message::Do(Command::PutPad(two)));
    assert!(rig.text(1).starts_with("Quiet.\n\nMorning came"));
    assert_eq!(rig.app.told.as_ref().unwrap().at, second);
    rig.tell(Message::Heard(second, key(Command::Back)));
    assert_eq!(
        (rig.page_text(), rig.pad().text.as_str()),
        (texts, "Quiet.")
    );
    told(&mut rig, first, Message::Do(Command::MovePin(one)));
    assert_eq!(rig.app.project.as_ref().unwrap().moving, Some(one));
    rig.tell(Message::Heard(home, Box::new(Message::Escape)));
    told(
        &mut rig,
        first,
        Message::Kept(first, Size::new(900.0, 1000.0), false),
    );
    told(&mut rig, second, Message::Shut);
    assert_eq!((rig.app.panes.len(), rig.app.here), (1, home));
    assert_eq!(rig.pad().text, "Quiet.");
    let folder = rig.project().folder.clone();
    let mut rig = rig.again();
    rig.app.open(&folder).unwrap();
    rig.tell(Message::Nothing);
    let own: Vec<_> = rig
        .app
        .panes
        .iter()
        .map(|pane| (pane.what, pane.size))
        .collect();
    assert_eq!(own, [(What::Pad(one), Size::new(900.0, 1000.0))]);
    rig.follow(Command::OpenPad(two));
    assert_eq!(rig.app.panes.len(), 2);
    let first = window(&rig, one);
    told(&mut rig, first, Message::Beside(What::Pad(one), false));
    assert_eq!((rig.app.panes.len(), rig.pad_shown()), (1, Some(one)));
    rig.follow(Command::NewPad);
    assert_eq!(
        (rig.app.panes.len(), rig.pad_shown()),
        (1, Some(rig.pad().id))
    );
}

#[test]
fn finding_italics_and_copying_work_on_a_pad() {
    let mut rig = Rig::sample();
    rig.with_pad("She looked up", false);
    rig.follow(Command::Find);
    rig.tell(Message::Type(Line::Find, "the".into()));
    rig.show("pads-find");
    rig.tell(Message::Type(Line::New, "a".into()));
    rig.follow(Command::Replace(true));
    assert!(rig.pad().text.starts_with("a dog came up a cellar stairs"));
    assert!(rig.text(0).contains("behind the woman"));
    rig.follow(Command::Back);
    assert_eq!(rig.pad().text, DRAFT);
    rig.tell(Message::Escape);
    rig.act(Act::All);
    rig.follow(Command::Bold);
    assert!(rig.pad().text.starts_with("**The dog"));
    rig.follow(Command::Back);
    let id = rig.pad().id;
    let copied = rig.project().copy_pad(id);
    assert!(copied.starts_with("The dog") && !copied.contains('*'));
    rig.follow(Command::Pads);
    rig.project().go_to_end();
    rig.act(Act::Enter);
    rig.act(Act::Paste(copied));
    assert!(rig.text(1).ends_with(DRAFT));
}

#[test]
fn nothing_moves_on_a_pad_when_values_change() {
    let mut rig = Rig::sample();
    let id = rig.with_pad("She looked up", false);
    rig.tell(Message::Section(Section::Pads));
    rig.settle();
    let shown = |rig: &Rig| {
        let ids = [
            Paper::Pad(id).id(),
            BAR.into(),
            LIST_PANEL.into(),
            TOOLS.into(),
        ];
        let mut own = rig.simulator();
        let frames = ids.map(|id| own.find(selector::id(id)).unwrap().bounds());
        let names = [
            "Copy",
            "Show",
            "Move",
            "To the end of the book",
            "Saved",
            "Chapters",
        ];
        let texts = rig.texts();
        let places = names.map(|name| {
            let own = texts.iter().filter(|own| own.0 == name);
            own.map(|own| own.1.position()).collect::<Vec<_>>()
        });
        (frames, places)
    };
    let first = shown(&rig);
    let same = |rig: &Rig, what: &str| {
        let now = shown(rig);
        assert_eq!(now.0, first.0, "{what}");
        for (now, first) in now
            .1
            .iter()
            .zip(&first.1)
            .filter(|(now, _)| !now.is_empty())
        {
            assert_eq!(now, first, "{what}");
        }
    };
    rig.act(Act::Paste("More words. ".repeat(300)));
    same(&rig, "typing");
    rig.act(Act::All);
    same(&rig, "selected");
    rig.follow(Command::PutPad(id));
    same(&rig, "used");
    rig.app.told = None;
    rig.follow(Command::PinToEnd(id));
    same(&rig, "another place");
}
