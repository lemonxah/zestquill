use super::*;
use quill_book::{Book, Note};

impl Rig {
    pub(super) fn with_tale(make: fn(&Book) -> Book) -> Self {
        let mut rig = Self::sample();
        rig.app.settings.is_play = false;
        rig.with_people();
        let book = make(rig.book());
        rig.project().replace_book(book);
        rig.tell(Message::Section(Section::Events));
        rig.app.settings.list.is_open = true;
        rig.tell(Message::Board(true));
        rig.tell(Message::Choose(Chosen::Nothing));
        rig.look();
        rig
    }

    pub(super) fn note_named(&self, name: &str) -> u32 {
        let mut notes = self.book().notes.iter();
        notes.find(|own| own.name == name).unwrap().id
    }

    pub(super) fn reopened(mut self) -> Self {
        self.settle();
        let folder = self.project().folder.clone();
        let mut rig = self.again();
        rig.follow(Command::Open(folder));
        rig
    }

    pub(super) fn events_at(&mut self, at: Option<Point>, events: Vec<Event>) {
        let mut shown = self.simulator();
        if let Some(at) = at {
            shown.point_at(at);
        }
        shown.simulate(events);
        let messages: Vec<Message> = shown.into_messages().collect();
        messages.into_iter().for_each(|message| self.tell(message));
    }

    pub(super) fn look(&mut self) {
        let redraw = Event::Window(RedrawRequested(Instant::now()));
        self.events_at(None, vec![redraw]);
    }

    pub(super) fn drawn(&self) -> Rectangle {
        let mut shown = self.simulator();
        shown.find(selector::id(DRAWN)).unwrap().bounds()
    }

    pub(super) fn at_mark(&self, name: &str) -> Point {
        let notes = self.book().notes.iter();
        let mut notes = notes.filter(|own| is_event(own) || own.kind.is_line());
        let own = notes.find(|own| own.name == name).unwrap();
        let hit = if is_event(own) {
            Hit::Mark(What::Event(own.id))
        } else {
            Hit::Line(own.id)
        };
        let project = self.app.project.as_ref().unwrap();
        let at = project.spot_of(hit, self.app.style.size).unwrap();
        let start = self.drawn().position();
        Point::new(start.x + at.x, start.y + at.y)
    }

    pub(super) fn move_to(&mut self, position: Point) {
        let moved = Event::Mouse(mouse::Event::CursorMoved { position });
        self.events_at(Some(position), vec![moved]);
    }

    pub(super) fn tap_twice(&mut self, at: Point) {
        let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
        let release = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
        let once = vec![press, release];
        self.events_at(Some(at), [once.clone(), once].concat());
    }

    pub(super) fn tap(&mut self, at: Point, button: mouse::Button) {
        let press = Event::Mouse(mouse::Event::ButtonPressed(button));
        let release = Event::Mouse(mouse::Event::ButtonReleased(button));
        self.events_at(Some(at), vec![press, release]);
    }

    pub(super) fn own(&self, name: &str) -> &Note {
        let mut notes = self.book().notes.iter();
        notes.find(|own| own.name == name).unwrap()
    }

    pub(super) fn menu_item(&mut self, name: &str) {
        let Some(Popup::Menu(target, _)) = self.app.popup.clone() else {
            panic!("no menu");
        };
        let items = self.app.items(&target);
        let names: Vec<_> = items.iter().map(|item| item.name.clone()).collect();
        let item = items.into_iter().find(|item| item.name == name);
        let item = item.unwrap_or_else(|| panic!("{name} is not in {names:?}"));
        self.tell(item.message.unwrap());
    }

    pub(super) fn is_possible(&self, name: &str) -> bool {
        let Some(Popup::Menu(target, _)) = &self.app.popup else {
            return false;
        };
        let items = self.app.items(target);
        items
            .iter()
            .any(|item| item.name == name && item.message.is_some())
    }

    pub(super) fn below(&self, name: &str, other: &str) -> Point {
        Point::new(self.at_mark(name).x, self.at_mark(other).y)
    }
}
