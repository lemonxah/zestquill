use super::command::Command;
use super::{App, Message, PAGE};
use crate::kit::{Element, focus};
use crate::play::DRAFT;
use crate::settings::Desk;
use iced::advanced::widget::operate;
use iced::advanced::widget::operation::{focusable, scope};
use iced::widget::{Id, container, space};
use iced::window::settings::PlatformSpecific;
use iced::{Fill, Size, Task, window};

const FIRST_PLAY: Size = Size::new(560.0, 820.0);
const LEAST_PLAY: Size = Size::new(400.0, 480.0);
const LEAST_MIDDLE: f32 = 460.0;
const BAR_WIDTH: f32 = 48.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Play,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pane {
    pub id: window::Id,
    pub what: What,
    pub size: Size,
}

pub fn root(window: window::Id) -> Id {
    Id::from(format!("window {window}"))
}

pub fn shape(size: Size, least: Size) -> window::Settings {
    window::Settings {
        size,
        min_size: Some(least),
        exit_on_close_request: false,
        platform_specific: PlatformSpecific {
            application_id: crate::NAME.into(),
            ..PlatformSpecific::default()
        },
        ..window::Settings::default()
    }
}

fn raise(window: window::Id) -> Task<Message> {
    let kind = window::UserAttention::Informational;
    Task::batch([
        window::gain_focus(window),
        window::request_user_attention(window, Some(kind)),
    ])
}

impl App {
    fn pane(&self, window: window::Id) -> Option<&Pane> {
        self.panes.iter().find(|pane| pane.id == window)
    }

    fn what(&self, window: window::Id) -> Option<What> {
        self.pane(window).map(|pane| pane.what)
    }

    fn pane_of(&self, what: What) -> Option<&Pane> {
        self.panes.iter().find(|pane| pane.what == what)
    }

    pub fn view_in(&self, window: window::Id) -> Element<'_> {
        let content = match self.pane(window) {
            Some(pane) => self.pane_view(pane),
            None if window == self.home => self.view(),
            None => space().into(),
        };
        let content = container(content).width(Fill).height(Fill);
        let content = Element::from(content.id(root(window)));
        content.map(move |message| Message::In(window, Box::new(message)))
    }

    fn pane_view(&self, pane: &Pane) -> Element<'_> {
        let Some(project) = &self.project else {
            return space().into();
        };
        let content = match pane.what {
            What::Play => self.play_panel(project, pane.size, self.play_tools(true)),
        };
        self.framed(pane.id, content)
    }

    pub fn title_in(&self, window: window::Id) -> String {
        let title = self.title();
        let mode = self.project.as_ref().map(|own| own.book.way.mode.name());
        match (self.what(window), mode) {
            (Some(What::Play), Some(mode)) => format!("{mode} \u{2013} {title}"),
            _ => title,
        }
    }

    pub(crate) fn size_of(&self, window: window::Id) -> Size {
        self.pane(window).map_or(self.size, |pane| pane.size)
    }

    fn desk_key(&self) -> Option<String> {
        let project = self.project.as_ref()?;
        let key = &project.book.key;
        Some(if key.is_empty() {
            project.folder.to_string_lossy().into_owned()
        } else {
            key.clone()
        })
    }

    pub fn desk(&self) -> Desk {
        let key = self.desk_key();
        let desk = key.and_then(|key| self.settings.desks.get(&key));
        desk.cloned().unwrap_or_default()
    }

    pub(crate) fn change_desk(&mut self, change: impl FnOnce(&mut Desk)) {
        let Some(key) = self.desk_key() else {
            return;
        };
        let mut desk = self.desk();
        change(&mut desk);
        if desk == Desk::default() {
            self.settings.desks.remove(&key);
        } else {
            self.settings.desks.insert(key, desk);
        }
    }

    fn wanted(&self) -> Vec<What> {
        let has_play = self.has_play() && self.desk().play.is_own;
        has_play.then_some(What::Play).into_iter().collect()
    }

    pub(super) fn arrange(&mut self) -> Option<Task<Message>> {
        let wanted = self.wanted();
        let mut tasks = Vec::new();
        self.panes.retain(|pane| {
            let is_wanted = wanted.contains(&pane.what);
            if !is_wanted {
                tasks.push(window::close(pane.id));
            }
            is_wanted
        });
        for what in wanted {
            if self.pane_of(what).is_none() {
                tasks.push(self.open_pane(what));
            }
        }
        if tasks.is_empty() {
            return None;
        }
        let is_there = |window| window == self.home || self.pane(window).is_some();
        let (has_popup, is_here) = (is_there(self.popup_at), is_there(self.here));
        if !has_popup {
            self.popup = None;
        }
        if !is_here {
            self.here = self.home;
        }
        Some(Task::batch(tasks))
    }

    fn open_pane(&mut self, what: What) -> Task<Message> {
        let (size, least) = match what {
            What::Play => (self.desk().play.size(FIRST_PLAY, LEAST_PLAY), LEAST_PLAY),
        };
        let (id, opened) = window::open(shape(size, least));
        self.panes.push(Pane { id, what, size });
        opened.discard()
    }

    pub(super) fn update_in(&mut self, window: window::Id, message: Message) -> Task<Message> {
        self.here = window;
        self.take(message)
    }

    pub(super) fn hear(&mut self, window: window::Id, message: Message) -> Task<Message> {
        let is_known = match self.what(window) {
            None => true,
            Some(What::Play) => matches!(
                message,
                Message::Escape
                    | Message::Next(_)
                    | Message::Shut
                    | Message::Play(_)
                    | Message::Do(Command::Undo | Command::Redo | Command::Save | Command::Quit)
            ),
        };
        if is_known {
            self.update_in(window, message)
        } else {
            Task::none()
        }
    }

    pub(super) fn shut(&mut self) -> Task<Message> {
        match self.what(self.here) {
            Some(what) => self.beside(what, false),
            None => self.take(Message::Quit),
        }
    }

    pub(super) fn beside(&mut self, what: What, is_own: bool) -> Task<Message> {
        match what {
            What::Play => self.change_desk(|desk| desk.play.is_own = is_own),
        }
        if is_own {
            return Task::none();
        }
        self.here = self.home;
        match what {
            What::Play => self.show_play(),
        }
    }

    pub fn is_play_own(&self) -> bool {
        self.pane_of(What::Play).is_some()
    }

    pub(crate) fn has_room_for_both(&self) -> bool {
        let list = self.settings.list;
        let list = if list.is_open { list.width } else { 0.0 };
        let panels = list + self.settings.side.width + self.settings.play_width;
        let left = self.size.width - BAR_WIDTH - panels;
        self.desk().is_play_left && left >= LEAST_MIDDLE * self.style.size / 14.0
    }

    pub(crate) fn change_places(&mut self) -> Task<Message> {
        let (window, field) = match self.pane_of(What::Play) {
            Some(pane) if pane.id != self.here => (pane.id, DRAFT),
            _ => (self.home, PAGE),
        };
        Task::batch([raise(window), focus(field)])
    }

    pub(super) fn first_field(&self, window: window::Id) -> &'static str {
        match self.what(window) {
            Some(What::Play) => DRAFT,
            None => PAGE,
        }
    }

    pub(super) fn focus_next(&self, is_back: bool) -> Task<Message> {
        let root = root(self.here);
        if is_back {
            operate(scope(root, focusable::focus_previous::<()>())).discard()
        } else {
            operate(scope(root, focusable::focus_next::<()>())).discard()
        }
    }

    pub(super) fn opened(&mut self, window: window::Id, size: Size) -> Task<Message> {
        let first = focus(self.first_field(window));
        Task::batch([self.sized(window, size), first])
    }

    pub(super) fn sized(&mut self, window: window::Id, size: Size) -> Task<Message> {
        let is_large = window::is_maximized(window);
        if window == self.home {
            self.size = size;
            return is_large.map(Message::Large);
        }
        let Some(pane) = self.panes.iter_mut().find(|pane| pane.id == window) else {
            return Task::none();
        };
        pane.size = size;
        is_large.map(move |is_large| Message::Kept(window, size, is_large))
    }

    pub(super) fn keep_size(&mut self, window: window::Id, size: Size) {
        match self.what(window) {
            Some(What::Play) => self.change_desk(|desk| desk.play.set_size(size)),
            None => {}
        }
    }
}
