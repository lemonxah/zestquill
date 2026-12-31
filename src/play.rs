mod chats;
mod field;
mod flow;
mod follow;
mod foot;
mod head;
mod lengths;
mod line;
mod minds;
mod notes;
mod pace;
mod panel;
mod place;
mod seat;
mod sheets;
mod slate;
mod story;
mod talk;
#[cfg(test)]
mod tests;
mod turn;

use crate::app::command::Command;
use crate::app::popup::{Named, Popup};
use crate::app::project::Project;
use crate::app::{self, App, focus};
use crate::settings::{Dirs, Settings};
use iced::Task;
use iced::futures::channel::mpsc::UnboundedSender;
use iced::widget::operation;
use iced::widget::text_editor::Action;
use lengths::Typed;
use line::Line;
use quill_book::{Degree, Desk, Mode, Pin};
use quill_local::{Mind, News, Places, Shelf, States, has_ollama};
use quill_mate::{Lengths, Slot};
use seat::Seat;
pub use seat::{AsOf, Tab};

pub const DRAFT: &str = "play draft";
pub const EDITED: &str = "play edited";
pub const TURNS: &str = "play turns";
pub const FOOT: &str = "play foot";
pub const HEAD: &str = "play head";
const HEAD_GAP: f32 = 4.0;
const LEAST: f32 = 300.0;
const NEAR: f32 = 24.0;
const MEASURE: f32 = 50.0;

#[derive(Clone, Debug)]
pub enum Message {
    Ring,
    Card(Option<u32>),
    Panel,
    Side,
    Tab(Tab),
    Switch,
    Draft(Action),
    Back,
    Enter,
    Press,
    Start(usize, Action),
    Chapter(u32),
    Here,
    End,
    Lead(bool),
    Edit(u32),
    Edited(Action),
    Keep,
    Leave,
    Again(u32),
    Several(u32),
    Pick(u32, bool),
    Wish(String),
    AskSeveral,
    Choose(u32, usize),
    TakeOut(u32),
    Copy(u32),
    Earlier,
    At(f32, bool),
    Arrived,
    Chat(Option<u32>),
    NameChat,
    RemoveChat,
    AsOf(AsOf),
    Read(u32, Action),
    Source(u32, usize),
    ToPage(u32),
    ToNotes(u32),
    Entry(usize, bool),
    EntrySlot(usize, Slot),
    EntryName(usize, String),
    EntryText(usize, Action),
    Accept,
    Way,
    Mode(Mode),
    Script(bool),
    Turns(Degree),
    Words(Degree, String),
    FirstWords,
    Adult(bool),
    Stay(bool),
    Minds,
    Mind(Mind),
    Get(Mind),
    Halt,
    Doom(Mind),
    Remove(Mind),
}

pub struct Partner {
    pub seat: Option<Seat>,
    typed: Typed,
    states: States,
    card: Option<u32>,
    refused: Option<String>,
    doomed: Option<Mind>,
    has_program: bool,
    is_looked: bool,
    shelf: Shelf,
    line: Line,
    news: UnboundedSender<app::Message>,
}

impl Partner {
    pub fn new(dirs: &Dirs, news: UnboundedSender<app::Message>) -> Self {
        let places = Places::new(&dirs.data);
        let line = Line::new(places.clone(), news.clone());
        let shelf = Shelf::new(&places, line.ring());
        Self {
            seat: None,
            typed: Typed::of(Lengths::default()),
            states: shelf.states(),
            card: None,
            refused: None,
            doomed: None,
            has_program: has_ollama(),
            is_looked: false,
            shelf,
            line,
            news,
        }
    }

    pub fn sit(&mut self, project: &Project) {
        self.line.stop_all();
        self.seat = Some(Seat::new(&project.book));
    }

    pub fn end(&mut self) {
        self.shelf.stop();
        self.line.end();
    }

    pub fn leave(&mut self) -> bool {
        self.seat.as_mut().is_some_and(|seat| {
            let edited = [seat.story.edited.take(), seat.talk.edited.take()];
            edited.iter().any(Option::is_some)
        })
    }

    pub fn undone(&mut self, project: &mut Project, settings: &Settings) {
        if let Some(seat) = &mut self.seat {
            seat.undone(project);
        }
        self.next(project, settings);
    }

    pub fn settle(&mut self, project: Option<&mut Project>, settings: &Settings, is_kept: bool) {
        let (Some(project), Some(seat)) = (project, &mut self.seat) else {
            return;
        };
        if !is_kept && seat.drop_entries() {
            self.next(project, settings);
        }
        if let Some(seat) = &mut self.seat {
            seat.settle(&project.book);
        }
    }

    fn look(&mut self) {
        (self.states, self.has_program) = (self.shelf.states(), has_ollama());
        if !self.is_looked {
            self.is_looked = true;
            let news = self.news.clone();
            std::thread::spawn(move || {
                let card = Message::Card(quill_local::card());
                let _ = news.unbounded_send(app::Message::Play(card));
            });
        }
    }

    fn next(&mut self, project: &mut Project, settings: &Settings) {
        let mind = self.mind(settings);
        if let Some(seat) = &mut self.seat {
            seat.play.is_leading = settings.is_leading;
            seat.play.way.is_staying = settings.is_staying;
            seat.set_lengths(settings.lengths());
            seat.next(project, &mut self.line, mind);
        }
    }

    fn hear(&mut self, project: &mut Project, settings: &Settings, news: Vec<(u32, News)>) {
        for (number, news) in news {
            let seat = self.seat.as_mut();
            if seat.is_some_and(|seat| seat.hear(project, number, news)) {
                self.next(project, settings);
            }
        }
    }
}

fn to_end() -> Task<app::Message> {
    operation::snap_to_end(TURNS)
}

impl App {
    fn mode(&self) -> Option<Mode> {
        self.project.as_ref().map(|project| project.book.way.mode)
    }

    pub(crate) fn play_least(&self) -> f32 {
        LEAST * (self.style.size / 14.0).max(1.0)
    }

    pub fn is_play_shown(&self) -> bool {
        self.is_play_open() && (!self.is_card_open() || self.has_room_for_both())
    }

    pub fn is_play_open(&self) -> bool {
        let is_wanted = self.settings.is_play || self.mode() == Some(Mode::Alone);
        is_wanted && self.has_play() && !self.is_press_open() && !self.is_play_own()
    }

    pub(crate) fn has_play(&self) -> bool {
        let mode = self.mode();
        mode.is_some_and(|mode| mode != Mode::Alone || self.settings.is_talk)
    }

    fn open_play(&mut self, is_open: bool) {
        self.is_bare = false;
        if self.mode() == Some(Mode::Alone) {
            self.settings.is_talk = is_open;
        } else {
            self.settings.is_play = is_open;
        }
    }

    pub fn to_draft(&self) -> Task<app::Message> {
        focus(DRAFT)
    }

    fn to_turns(&self) -> Task<app::Message> {
        let (Some(project), Some(seat)) = (&self.project, &self.partner.seat) else {
            return Task::none();
        };
        match seat.slate(&project.book).offset() {
            Some(offset) => operation::scroll_to(TURNS, offset),
            None => to_end(),
        }
    }

    fn to_panel(&self) -> Task<app::Message> {
        Task::batch([self.to_draft(), self.to_turns()])
    }

    pub fn play(&mut self, message: Message) -> Task<app::Message> {
        match message {
            Message::Ring => return self.play_ring(),
            Message::Card(card) => self.partner.card = card,
            Message::Panel => return self.play_panel_on_off(),
            Message::Side => self.change_desk(|desk| desk.is_play_left = !desk.is_play_left),
            Message::Switch => return self.play_switch(),
            Message::Way => {
                self.partner.typed = Typed::of(self.settings.lengths());
                return self.open_popup(Popup::Way);
            }
            Message::Words(turns, text) => self.set_words(turns, &text),
            Message::FirstWords => self.reset_words(),
            Message::Stay(is_on) => self.settings.is_staying = is_on,
            Message::Minds => {
                self.partner.look();
                (self.partner.refused, self.partner.doomed) = (None, None);
                return self.open_popup(Popup::Minds);
            }
            Message::Mode(mode) => self.play_mode(mode),
            Message::Lead(is_on) => self.settings.is_leading = is_on,
            Message::Mind(mind) => self.settings.mind = Some(mind),
            Message::Get(mind) => {
                self.partner.refused = self.partner.shelf.get(mind).err();
                self.partner.look();
            }
            Message::Halt => {
                self.partner.shelf.stop();
                self.partner.look();
            }
            Message::Doom(mind) => self.partner.doomed = Some(mind),
            Message::Remove(mind) => {
                self.partner.doomed = None;
                self.partner.line.end();
                self.partner.refused = self.partner.shelf.remove(mind).err();
                self.partner.look();
            }
            Message::Pick(id, is_on) => {
                if let Some(Popup::Again(ids, _)) = &mut self.popup {
                    ids.retain(|own| *own != id);
                    ids.extend(is_on.then_some(id));
                }
            }
            Message::Wish(text) => {
                if let Some(Popup::Again(_, wish)) = &mut self.popup {
                    *wish = text;
                }
            }
            Message::Tab(_)
            | Message::Chat(_)
            | Message::NameChat
            | Message::RemoveChat
            | Message::AsOf(_)
            | Message::Read(..)
            | Message::Source(..)
            | Message::ToPage(_)
            | Message::ToNotes(_)
            | Message::Entry(..)
            | Message::EntrySlot(..)
            | Message::EntryName(..)
            | Message::EntryText(..)
            | Message::Accept => return self.play_talk(message),
            message => return self.play_seat(message),
        }
        Task::none()
    }

    fn play_ring(&mut self) -> Task<app::Message> {
        let news = self.partner.line.take();
        if self.partner.shelf.is_busy() {
            self.partner.refused = self.partner.shelf.follow().err();
            self.partner.look();
        }
        self.play_news(news)
    }

    fn play_news(&mut self, news: Vec<(u32, News)>) -> Task<app::Message> {
        let Some(project) = &mut self.project else {
            return Task::none();
        };
        self.partner.hear(project, &self.settings, news);
        let seat = self.partner.seat.as_ref();
        if seat.is_some_and(|seat| seat.slate(&project.book).is_at_end) {
            to_end()
        } else {
            Task::none()
        }
    }

    fn play_panel_on_off(&mut self) -> Task<app::Message> {
        if self.is_play_own() {
            return self.change_places();
        }
        if self.is_play_shown() {
            self.open_play(false);
            return focus(app::PAGE);
        }
        self.show_play()
    }

    pub(crate) fn show_play(&mut self) -> Task<app::Message> {
        self.open_play(true);
        if !self.has_room_for_both() && !self.desk().play.is_own {
            self.settings.side.is_open = false;
        }
        self.partner.look();
        self.to_panel()
    }

    fn play_switch(&mut self) -> Task<app::Message> {
        let is_shown = self.is_play_shown() || self.is_play_own();
        if let Some(seat) = &mut self.partner.seat {
            let is_story = is_shown && seat.tab == Tab::Talk;
            seat.tab = if is_story { Tab::Story } else { Tab::Talk };
        }
        if is_shown {
            self.to_panel()
        } else {
            self.show_play()
        }
    }

    fn play_mode(&mut self, mode: Mode) {
        if let Some(Popup::New(new)) = &mut self.popup {
            new.mode = mode;
            return;
        }
        let Some(project) = &mut self.project else {
            return;
        };
        if project.book.way.mode != mode {
            if let Some(seat) = &mut self.partner.seat {
                seat.stop_story(project);
            }
            project.set(|book| book.way.mode = mode);
            self.partner.next(project, &self.settings);
        }
        self.settings.is_play |= mode != Mode::Alone;
    }

    fn play_seat(&mut self, message: Message) -> Task<app::Message> {
        let (Some(project), Some(seat)) = (&mut self.project, &mut self.partner.seat) else {
            return Task::none();
        };
        let desk = seat.desk(&project.book);
        let slate = seat.slate_mut(&project.book);
        match message {
            Message::Draft(action) => {
                if slate.draft.act(action) {
                    slate.trouble = None;
                    seat.note_draft(project);
                }
            }
            Message::Back => {
                if slate.draft.back() {
                    seat.note_draft(project);
                } else if desk == Desk::Story || project.is_talk_last() {
                    return Task::done(app::Message::Do(Command::Undo));
                }
            }
            Message::Start(place, action) => {
                if let Some(field) = seat.start.get_mut(place) {
                    field.act(action);
                    seat.story.trouble = None;
                }
            }
            Message::Edited(action) => {
                if let Some((_, field)) = &mut slate.edited {
                    field.act(action);
                }
            }
            Message::At(offset, is_at_end) => {
                slate.scrolled(offset, is_at_end);
                if is_at_end && seat.is_flowing() {
                    return to_end();
                }
            }
            Message::Arrived => seat.arrived(),
            Message::Earlier => slate.many += slate::TURNS,
            Message::Edit(id) => {
                seat.edit(project, id);
                return focus(EDITED);
            }
            Message::Leave => {
                slate.edited = None;
                return self.to_draft();
            }
            Message::Script(is_script) => project.set(|book| book.way.is_script = is_script),
            Message::Turns(turns) => project.set(|book| book.way.turns = turns),
            Message::Adult(is_on) => project.set(|book| book.set_adult(is_on)),
            Message::Several(id) => {
                let ids = seat.answers_from(project, id);
                return self.open_popup(Popup::Again(ids, String::new()));
            }
            Message::Copy(id) => {
                let text = seat.copied(&project.book, id);
                self.tell("The text was copied.", None);
                return iced::clipboard::write(text);
            }
            message => return self.play_turn(message, desk),
        }
        Task::none()
    }

    fn play_turn(&mut self, message: Message, desk: Desk) -> Task<app::Message> {
        let (Some(project), Some(seat)) = (&mut self.project, &mut self.partner.seat) else {
            return Task::none();
        };
        let has_mind = minds::ready(&self.partner.states, &self.settings).is_some();
        let slate = seat.slate(&project.book);
        let (is_double, is_empty) = (slate.is_double(), slate.draft.is_empty());
        let is_busy = seat.is_busy_at(desk);
        let (mut is_followed, mut is_out) = (false, false);
        match message {
            Message::Enter if is_busy || is_empty => {}
            Message::Press if is_busy => {
                if !is_double {
                    match desk {
                        Desk::Story => seat.stop_story(project),
                        Desk::Chat(_) => seat.stop_talk(project),
                    }
                }
            }
            Message::Enter | Message::Press if has_mind => {
                is_followed = match desk {
                    Desk::Story => seat.send(project),
                    Desk::Chat(_) => seat.ask(project),
                };
            }
            Message::Chapter(id) => {
                seat.go_to(project, id);
                is_followed = true;
            }
            Message::Here => {
                if let Some(pin) = project.play_here() {
                    seat.play_at(project, &pin, None);
                    is_followed = true;
                }
            }
            Message::End => {
                if let Some(last) = project.book.last_chapter() {
                    seat.go_to(project, last);
                    is_followed = true;
                }
            }
            Message::Keep => is_out = seat.keep_edit(project),
            Message::TakeOut(id) => is_out = seat.take_out(project, id),
            Message::Again(id) if has_mind => seat.run_again(project, &[id], ""),
            Message::AskSeveral if has_mind => {
                if let Some(Popup::Again(ids, wish)) = self.popup.take() {
                    seat.run_again(project, &ids, &wish);
                }
            }
            Message::Choose(id, take) => seat.choose(project, id, take),
            _ => {}
        }
        self.partner.next(project, &self.settings);
        if is_out {
            let text = match desk {
                Desk::Story => "The turn was taken out.",
                Desk::Chat(_) => "It was taken out of the side chat.",
            };
            self.tell(text, Some(Command::Undo));
        }
        if is_followed {
            Task::batch([self.to_draft(), to_end()])
        } else {
            Task::none()
        }
    }

    pub fn play_from(
        &mut self,
        pin: Option<&Pin>,
        pad: Option<u32>,
        text: &str,
    ) -> Task<app::Message> {
        let (Some(project), Some(seat)) = (&mut self.project, &mut self.partner.seat) else {
            return Task::none();
        };
        if project.book.way.mode == Mode::Alone {
            return Task::none();
        }
        seat.tab = Tab::Story;
        seat.play_from(project, pin, pad, text);
        self.partner.next(project, &self.settings);
        Task::batch([self.show_play(), to_end()])
    }

    pub fn show_chat(&mut self, chat: u32, piece: u32) -> Task<app::Message> {
        let (Some(project), Some(seat)) = (&mut self.project, &mut self.partner.seat) else {
            return Task::none();
        };
        seat.tab = Tab::Talk;
        seat.open_chat(project, Some(chat));
        let pieces = project.book.leaf(Desk::Chat(chat));
        if let Some(place) = pieces.iter().position(|own| own.id == piece) {
            seat.talk.show_from(pieces.len() - place);
        }
        self.show_play()
    }

    fn play_talk(&mut self, message: Message) -> Task<app::Message> {
        let (Some(project), Some(seat)) = (&mut self.project, &mut self.partner.seat) else {
            return Task::none();
        };
        match message {
            Message::Tab(tab) => {
                seat.tab = tab;
                return self.to_panel();
            }
            Message::Chat(chat) => {
                seat.open_chat(project, chat);
                return self.to_panel();
            }
            Message::NameChat => {
                if let Some(chat) = seat.chat.and_then(|id| project.book.chat(id)) {
                    let popup = Popup::Name(Named::Chat(chat.id), chat.title.clone());
                    return self.open_popup(popup);
                }
            }
            Message::RemoveChat => {
                let is_told = seat.remove_chat(project);
                self.partner.next(project, &self.settings);
                if is_told {
                    self.tell("The side chat was deleted.", Some(Command::Undo));
                }
                return self.to_panel();
            }
            Message::AsOf(as_of) => {
                seat.as_of = as_of;
                return self.to_draft();
            }
            Message::Read(id, action) => seat.read(id, action),
            Message::Source(chapter, scene) => {
                project.show_book();
                project.go_to_scene(chapter, scene);
            }
            Message::ToPage(id) => {
                let text = seat.taken(&project.book, id);
                if !text.is_empty() {
                    project.show_book();
                    project.put_text(&text);
                    self.tell("It was put on the page.", Some(Command::Undo));
                    return focus(app::PAGE);
                }
            }
            Message::ToNotes(id) => {
                let has_mind = minds::ready(&self.partner.states, &self.settings).is_some();
                seat.keep_text(project, id, has_mind);
                self.partner.next(project, &self.settings);
                return self.open_popup(Popup::Entries);
            }
            Message::Accept => {
                self.popup = None;
                if let Some(text) = seat.accept(project) {
                    self.tell(text, Some(Command::Undo));
                }
            }
            message => seat.change_entry(message),
        }
        Task::none()
    }
}
