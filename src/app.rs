pub mod around;
pub mod carry;
pub mod command;
pub mod fields;
pub mod files;
pub mod finding;
pub mod keys;
pub mod popup;
pub mod project;
#[cfg(test)]
mod tests;
pub mod windows;

use crate::export::{self, Press};
use crate::keeper::News;
pub use crate::kit::focus;
use crate::lanes;
use crate::look::{Shade, Style};
use crate::lore::{self, Reader};
use crate::pads::Paper;
use crate::page::Act;
use crate::play::{self, Partner};
use crate::proof;
use crate::settings::{Dirs, Settings};
use crate::shelf::Shelf;
use crate::spelling::{Where, Words};
use carry::{Goal, Thing};
use command::Command;
use fields::{Chosen, Key};
use finding::Hits;
use iced::futures::channel::mpsc::UnboundedSender;
use iced::theme::Mode;
use iced::widget::{operation, text_editor};
use iced::{Point, Size, Task, window};
use popup::Popup;
use project::{Project, Section};
use quill_book::{Audience, Degree, Shift, Side};
use quill_files::Wiki;
use std::cell::Cell;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use windows::{Pane, What};

pub const PAGE: &str = "page";
pub const LIST: &str = "list";
pub const FOUND: &str = "found";
pub const SIDE_POINT: &str = "side point";
const NOTE_TIME: Duration = Duration::from_secs(8);
const LARGE_TRIES: u8 = 5;
const LARGE_PAUSE: Duration = Duration::from_millis(300);
const LEAST_FOR_BOTH: f32 = 1060.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    Seek,
    Find,
    New,
    Title,
    Author,
    Thought,
    Name,
    Genre,
    Filter,
}

#[derive(Clone, Debug)]
pub enum Message {
    Nothing,
    In(window::Id, Box<Message>),
    Heard(window::Id, Box<Message>),
    On(Paper, Box<Message>),
    PadPart(f32),
    ChecksAt(f32),
    Looked(u64, String, Box<proof::Found>),
    Beside(What, bool),
    Shut,
    Do(Command),
    Act(Act),
    Field(Key, text_editor::Action),
    Word(Where, Point, Point),
    Hits(Hits),
    Type(Line, String),
    Section(Section),
    Choose(Chosen),
    Menu(popup::Target, Point),
    Close,
    Tick(Instant),
    Mode(Mode),
    Opened(window::Id, Size),
    Sized(window::Id, Size),
    Kept(window::Id, Size, bool),
    Scaled(window::Id, f32),
    Large(bool),
    Enlarge,
    Focus(bool),
    Escape,
    Arrow(bool),
    Enter,
    Next(bool),
    ListAt(f32, f32),
    Quit,
    Leave,
    News(u64, News),
    Picked(files::Ask, Option<PathBuf>),
    ListWidth(f32),
    SideWidth(f32),
    PlayWidth(f32),
    Shade(Shade),
    TextSize(f32),
    PageSize(f32),
    Light(Degree),
    Detail(Degree),
    Audience(Audience),
    Genre(usize, String),
    Relate(String),
    Kind(quill_book::Kind),
    State(quill_book::State),
    Shift(u32, Shift),
    PointAct(u32, text_editor::Action),
    Board(bool),
    AsTold(bool),
    Lanes(lanes::Act),
    Lift(Option<Thing>),
    Drop(Goal, Side),
    Play(play::Message),
    Lore(lore::Message),
    Export(u64, export::Message),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Told {
    pub text: String,
    pub way: Option<Command>,
    pub at: window::Id,
    since: Instant,
}

pub struct App {
    pub settings: Settings,
    pub dirs: Dirs,
    pub style: Style,
    pub shelf: Shelf,
    pub project: Option<Project>,
    pub popup: Option<Popup>,
    pub popup_at: window::Id,
    pub menu_row: Option<usize>,
    pub home: window::Id,
    pub panes: Vec<Pane>,
    pub here: window::Id,
    pub(crate) partner: Partner,
    pub(crate) reader: Reader,
    pub(crate) words: Words,
    pub(crate) typed: Option<Where>,
    pub(crate) aim: Cell<Option<Point>>,
    pub told: Option<Told>,
    pub lifted: Option<Thing>,
    pub size: Size,
    large_tries: u8,
    pub is_bare: bool,
    pub now: i64,
    pub offset: i64,
    list_at: (f32, f32),
    mode: Mode,
    written: Settings,
    pub(crate) press: Option<Press>,
    pub(crate) count: u64,
    pub(crate) news: UnboundedSender<Message>,
    pub(crate) wiki: Wiki,
    pub(crate) looks: u64,
}

impl App {
    pub fn new(dirs: Dirs, settings: Settings, news: UnboundedSender<Message>) -> Self {
        let home = settings.home(&dirs);
        let window = window::Id::unique();
        let mut app = Self {
            partner: Partner::new(&dirs, news.clone()),
            reader: Reader::default(),
            words: Words::read(&dirs),
            typed: None,
            aim: Cell::new(None),
            shelf: Shelf::read(&dirs, &home),
            style: Style::new(true, settings.text_size),
            size: Size::new(settings.width, settings.height),
            large_tries: if settings.is_large { LARGE_TRIES } else { 0 },
            written: settings.clone(),
            settings,
            dirs,
            project: None,
            popup: None,
            popup_at: window,
            menu_row: None,
            home: window,
            panes: Vec::new(),
            here: window,
            told: None,
            lifted: None,
            is_bare: false,
            now: crate::shelf::now() as i64,
            offset: crate::shelf::offset(),
            list_at: (0.0, 0.0),
            mode: Mode::None,
            press: None,
            count: 0,
            news,
            wiki: Wiki::default(),
            looks: 0,
        };
        app.dress();
        app
    }

    pub fn title(&self) -> String {
        match &self.project {
            Some(project) => format!("{} \u{2013} {}", project.book.title, crate::NAME),
            None => crate::NAME.into(),
        }
    }

    fn dress(&mut self) {
        let is_dark = match self.settings.shade {
            Shade::Desktop => self.mode != Mode::Light,
            Shade::Dark => true,
            Shade::Light => false,
        };
        self.style = Style::new(is_dark, self.settings.text_size);
        if let Some(project) = &mut self.project {
            project.dress(self.settings.is_manuscript, self.settings.page_size);
            project.quotes = self.settings.quotes;
        }
    }

    pub fn tell(&mut self, text: impl Into<String>, way: Option<Command>) {
        self.told = Some(Told {
            text: text.into(),
            way,
            at: self.here,
            since: Instant::now(),
        });
    }

    pub fn is_narrow(&self) -> bool {
        self.size.width < LEAST_FOR_BOTH * self.style.size / 14.0
    }

    pub fn is_side_open(&self) -> bool {
        self.is_card_open() || self.is_play_shown() && !self.desk().is_play_left
    }

    pub fn is_card_open(&self) -> bool {
        let project = self.project.as_ref();
        self.settings.side.is_open
            && !self.is_press_open()
            && !self.is_lore_open()
            && project.is_some_and(|project| project.chosen != Chosen::Nothing)
    }

    pub fn has_ticks(&self) -> bool {
        self.told.is_some()
            || self.settings != self.written
            || self.project.as_ref().is_some_and(Project::has_changes)
            || self.has_press_ticks()
            || self.reader.has_ticks()
    }

    fn tick(&mut self, now: Instant) {
        if self
            .told
            .as_ref()
            .is_some_and(|told| now - told.since > NOTE_TIME)
        {
            self.told = None;
        }
        if let Some(project) = &mut self.project
            && project.is_due(now)
        {
            project.save();
        }
        if let Some(project) = &mut self.project {
            self.partner.rest(project, &self.settings, now);
        }
        self.tick_press(now);
        self.reader.tick(now);
        self.keep_settings();
    }

    pub(crate) fn fetch_avoided(&mut self) {
        if self.settings.avoided == self.written.avoided {
            let now = Settings::read(&self.dirs).avoided;
            self.settings.avoided.clone_from(&now);
            self.written.avoided = now;
        }
    }

    fn keep_settings(&mut self) {
        if self.settings != self.written {
            let known = std::mem::replace(&mut self.written, self.settings.clone());
            if let Err(error) = self.settings.write(&self.dirs, &known) {
                self.tell(format!("The settings were not saved: {error}"), None);
            }
        }
    }

    pub fn end(&mut self) {
        self.press = None;
        self.partner.end();
        self.reader.close();
        if let Some(project) = &mut self.project {
            project.close();
        }
        self.keep_settings();
    }

    fn leave(&mut self) -> Task<Message> {
        self.end();
        iced::exit()
    }

    fn news(&mut self, news: News) -> Task<Message> {
        let Some(project) = &mut self.project else {
            return Task::none();
        };
        match news {
            News::Saved(number) => project.was_saved(number),
            News::Failed(error) => project.failed(error),
            News::Outside(mut outside) => project.outside.append(&mut outside),
            News::Taken(book) => {
                project.replace_book(*book);
                self.partner.undone(project, &self.settings);
            }
            News::Restored(book) => {
                project.replace_book(*book);
                self.partner.undone(project, &self.settings);
                let text = "The old version is back. The newer one was kept in the list.";
                self.tell(text, None);
            }
            News::Versions(versions) => {
                if let Some(Popup::Versions(shown)) = &mut self.popup {
                    *shown = Some(versions);
                }
            }
            News::Refused(error) => {
                project.is_waiting = false;
                self.tell(error, None);
            }
        }
        Task::none()
    }

    pub(crate) fn show_row(&mut self, paper: Paper) -> Task<Message> {
        let Some(project) = &mut self.project else {
            return Task::none();
        };
        let (finding, page) = project.sought(paper);
        let top = finding.row_in_sight(page);
        top.map_or_else(Task::none, |y| {
            let at = operation::AbsoluteOffset { x: 0.0, y };
            operation::scroll_to(paper.hits(), at)
        })
    }

    fn type_line(&mut self, line: Line, text: String) -> Task<Message> {
        match line {
            Line::Find => {
                let paper = self.paper_in_use();
                if let Some(project) = &mut self.project {
                    let (finding, page) = project.sought(paper);
                    finding.words = text;
                    finding.seek(page);
                }
                return self.show_row(paper);
            }
            Line::New => {
                let paper = self.paper_in_use();
                if let Some(project) = &mut self.project {
                    project.sought(paper).0.new = text;
                }
            }
            Line::Filter => {
                if let Some(project) = &mut self.project {
                    project.filter = text;
                }
            }
            Line::Author if self.popup.is_some() => {
                if let Some(Popup::New(new)) = &mut self.popup {
                    new.author.clone_from(&text);
                }
                self.settings.author = text;
            }
            Line::Name if self.popup.is_none() => {
                if let Some(project) = &mut self.project {
                    project.name = text;
                }
            }
            line => return self.type_popup(line, text),
        }
        Task::none()
    }

    fn number(&self) -> u64 {
        self.project.as_ref().map_or(0, Project::number)
    }

    fn drop_old_undo(&mut self, known: Option<Instant>, number: u64) {
        let is_changed = self.number() != number;
        self.told.take_if(|told| {
            let is_known = known == Some(told.since);
            let is_undo = told.way.as_ref().is_some_and(|way| *way != Command::Lore);
            is_changed && is_known && is_undo
        });
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        let known = self.told.as_ref().map(|told| told.since);
        let number = self.number();
        let task = self.take(message);
        let has_entries = self.popup == Some(Popup::Entries);
        let has_talk = self.has_talk();
        let project = self.project.as_mut();
        self.partner
            .settle(project, &self.settings, has_entries, has_talk);
        self.tend_lore();
        self.drop_old_undo(known, number);
        match self.arrange() {
            Some(windows) => Task::batch([task, windows]),
            None => task,
        }
    }

    pub(crate) fn take(&mut self, message: Message) -> Task<Message> {
        self.note_typing(&message);
        match message {
            Message::Nothing => {}
            Message::In(window, message) => return self.update_in(window, *message),
            Message::Heard(window, message) => return self.hear(window, *message),
            Message::On(paper, message) => {
                self.turn_to(paper);
                return self.take(*message);
            }
            Message::PadPart(part) => self.split_at(part),
            Message::ChecksAt(height) => self.checks_at(height),
            Message::Looked(number, topic, found) => self.looked(number, &topic, &found),
            Message::Shut => return self.shut(),
            Message::Beside(what, is_own) => return self.beside(what, is_own),
            Message::Do(command) => return self.follow(command),
            Message::Act(act) => return self.act(act),
            Message::Field(key, action) => {
                if let Some(project) = &mut self.project {
                    project.type_into(&key, action);
                }
            }
            Message::Hits(act) => {
                let is_scroll = matches!(act, Hits::Top(_));
                let paper = self.paper_in_use();
                if let Some(project) = &mut self.project {
                    let (finding, page) = project.sought(paper);
                    finding.follow(page, act);
                }
                if !is_scroll {
                    return self.show_row(paper);
                }
            }
            Message::Word(place, inside, at) => {
                let at = self.aim.take().unwrap_or(at);
                return self.ask_word(place, inside, at);
            }
            Message::PointAct(id, action) => {
                if let Some(project) = &mut self.project {
                    project.type_into(&Key::Point(id), action);
                }
            }
            Message::Type(line, text) => return self.type_line(line, text),
            Message::Section(section) => self.go_to_section(section),
            Message::Choose(chosen) => self.choose(chosen),
            Message::Board(has_board) => {
                if let Some(project) = &mut self.project {
                    project.has_board = has_board;
                }
            }
            Message::AsTold(is_as_told) => {
                if let Some(project) = &mut self.project {
                    project.show_as_told(is_as_told, self.style.size);
                }
            }
            Message::Lanes(act) => return self.lanes(act),
            Message::Lift(thing) => self.lifted = thing,
            Message::Drop(goal, side) => self.dropped(&goal, side),
            Message::Menu(popup::Target::Text, at) => return self.open_text_menu(at),
            Message::Menu(target, at) => {
                let at = self.aim.take().unwrap_or(at);
                return self.open_popup(Popup::Menu(target, at));
            }
            Message::Close => self.popup = None,
            Message::Escape => return self.escape(),
            Message::Arrow(is_back) if self.is_menu_open() => self.step_menu(is_back),
            Message::Arrow(is_back) => return self.follow(Command::SeekBy(is_back)),
            Message::Enter => return self.take_menu(),
            Message::Next(is_back) => return self.focus_next(is_back),
            Message::ListAt(from, height) => self.list_at = (from, height),
            Message::Tick(now) => self.tick(now),
            Message::Mode(mode) => {
                self.mode = mode;
                self.dress();
            }
            Message::Opened(window, size) => return self.opened(window, size),
            Message::Sized(window, size) => return self.sized(window, size),
            Message::Kept(window, size, false) => self.keep_size(window, size),
            Message::Kept(..) => {}
            Message::Scaled(window, scale) if window == self.home => {
                return self.export(export::Message::Scale(scale));
            }
            Message::Scaled(..) => {}
            Message::Large(is_large) => {
                if is_large {
                    self.large_tries = 0;
                }
                if self.large_tries == 0 {
                    self.settings.is_large = is_large;
                    if !is_large {
                        let size = self.size;
                        (self.settings.width, self.settings.height) = (size.width, size.height);
                    }
                }
            }
            Message::Enlarge => return self.enlarge(),
            Message::Focus(has_focus) => self.focused(has_focus),
            Message::Quit => {
                let saved = self.project.as_mut().map_or(Ok(()), Project::save_last);
                if let Err(error) = saved {
                    self.here = self.home;
                    let popup = self.open_popup(Popup::Unsaved(error));
                    return Task::batch([windows::raise(self.home), popup]);
                }
                return self.leave();
            }
            Message::Leave => return self.leave(),
            Message::News(number, news) if number == self.count => return self.news(news),
            Message::News(..) => {}
            Message::Picked(ask, path) => return self.picked(ask, path),
            Message::ListWidth(width) => {
                self.settings.list.width = width.clamp(200.0, 460.0);
            }
            Message::SideWidth(width) => {
                self.settings.side.width = width.clamp(260.0, 620.0);
            }
            Message::PlayWidth(width) => {
                self.settings.play_width = width.clamp(300.0, 760.0);
            }
            Message::Shade(shade) => {
                self.settings.shade = shade;
                self.dress();
            }
            Message::TextSize(size) => {
                self.settings.text_size = size.clamp(11.0, 24.0);
                self.dress();
            }
            Message::PageSize(size) => {
                self.settings.page_size = size;
                self.dress();
            }
            Message::Play(message) => return self.play(message),
            Message::Lore(message) => return self.lore(message),
            Message::Export(number, message) if number == self.count => {
                return self.export(message);
            }
            Message::Export(..) => {}
            message => self.change_book(message),
        }
        Task::none()
    }

    fn act(&mut self, act: Act) -> Task<Message> {
        let paper = self.paper_in_use();
        let Some(project) = &mut self.project else {
            return Task::none();
        };
        let (before, moving) = (project.chapter_here(), project.moving);
        project.act_on(paper, act);
        if let (Some(pad), None) = (moving, project.moving) {
            return focus(Paper::Pad(pad).id());
        }
        if project.chapter_here() == before {
            return Task::none();
        }
        self.follow_chapter()
    }

    fn change_book(&mut self, message: Message) {
        let Some(project) = &mut self.project else {
            return;
        };
        match message {
            Message::Light(degree) => project.set(|book| book.genre.light = degree),
            Message::Detail(degree) => project.set(|book| book.genre.detail = degree),
            Message::Audience(audience) => project.set(|book| book.set_audience(audience)),
            Message::Genre(place, name) => project.set(|book| {
                let genre = &mut book.genre;
                let name = if name == popup::NO_GENRE {
                    String::new()
                } else {
                    name
                };
                if place == 0 {
                    genre.main = name;
                } else {
                    genre.more.resize(2, String::new());
                    genre.more[place - 1] = name;
                }
            }),
            Message::Relate(name) => {
                if let Chosen::Card(own) = project.chosen.clone() {
                    project.change_card(&own, |card| {
                        card.relations.push(quill_book::Relation {
                            to: name,
                            ..quill_book::Relation::default()
                        });
                    });
                }
            }
            Message::Kind(kind) => {
                if let Chosen::Note(id) = project.chosen {
                    project.change_note(id, |note| note.kind = kind);
                    project.show(Section::of(kind));
                }
            }
            Message::State(state) => {
                if let Chosen::Note(id) = project.chosen {
                    project.change_note(id, |note| note.state = state);
                }
            }
            Message::Shift(id, shift) => project.change(|book| {
                book.shift_point(id, shift);
            }),
            _ => {}
        }
    }

    fn go_to_section(&mut self, section: Section) {
        self.is_bare = false;
        let was_lore = std::mem::take(&mut self.reader.is_open);
        if section == Section::Books {
            self.read_shelf();
        }
        let Some(project) = &mut self.project else {
            return;
        };
        let is_same = project.section == section;
        self.settings.list.is_open = !is_same || was_lore || !self.settings.list.is_open;
        project.show(section);
        if section == Section::Export && !is_same {
            self.wake_press();
        }
    }

    pub fn choose(&mut self, chosen: Chosen) {
        if let Some(project) = &mut self.project {
            self.settings.side.is_open = chosen != Chosen::Nothing;
            project.choose(chosen);
        }
    }

    pub fn enlarge(&mut self) -> Task<Message> {
        if self.large_tries == 0 {
            return Task::none();
        }
        self.large_tries -= 1;
        let large = window::maximize(self.home, true);
        let pause = async { tokio::time::sleep(LARGE_PAUSE).await };
        Task::batch([large, Task::perform(pause, |()| Message::Enlarge)])
    }

    fn focused(&mut self, has_focus: bool) {
        if !has_focus {
            if let Some(project) = &mut self.project
                && project.has_changes()
            {
                project.save();
            }
            return;
        }
        self.now = crate::shelf::now() as i64;
        self.offset = crate::shelf::offset();
        self.look_for_words();
        match &self.project {
            Some(project) => project.look_outside(),
            None => self.read_shelf(),
        }
    }

    fn escape(&mut self) -> Task<Message> {
        let first = match &self.popup {
            Some(Popup::Menu(popup::Target::Field(asked), _)) => focus(asked.place.id()),
            _ => focus(self.first_field(self.here)),
        };
        if self.popup_at == self.here && self.popup.take().is_some() {
            return first;
        }
        if std::mem::take(&mut self.reader.is_open) {
            return focus(self.first_field(self.here));
        }
        if self.partner.leave() {
            return self.to_draft();
        }
        let paper = self.paper_in_use();
        if let Some(project) = &mut self.project {
            if project.moving.take().is_some() {
                return first;
            }
            let (finding, page) = project.sought(paper);
            if finding.is_open {
                finding.close(page);
                return focus(paper.id());
            }
        }
        if self.here != self.home {
            return first;
        }
        self.is_bare = false;
        Task::none()
    }

    fn follow_chapter(&mut self) -> Task<Message> {
        let Some(project) = &self.project else {
            return Task::none();
        };
        let place = project.chapter_here().map(|id| project.book.order(id));
        let (Some(place), Section::Chapters) = (place, project.section) else {
            return Task::none();
        };
        let row = crate::view::list::row_height(self.style);
        let (top, (from, height)) = (place as f32 * row, self.list_at);
        if height <= 0.0 || top >= from && top + row <= from + height {
            return Task::none();
        }
        let y = if top < from { top } else { top + row - height };
        operation::scroll_to(LIST, operation::AbsoluteOffset { x: 0.0, y })
    }

    pub fn read_shelf(&mut self) {
        let home = self.settings.home(&self.dirs);
        self.shelf = Shelf::read(&self.dirs, &home);
    }
}
