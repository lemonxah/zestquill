mod ages;
mod avoid;
mod beside;
mod chats;
mod check;
mod field;
mod flow;
mod follow;
mod foot;
mod head;
pub(crate) mod hosted;
mod lengths;
mod line;
mod minds;
mod notes;
mod pace;
mod panel;
mod place;
pub mod plan;
pub(crate) mod seat;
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
use crate::app::windows::What;
use crate::app::{self, App, focus};
use crate::lore::FIRST;
use crate::pads::Paper;
use crate::settings::{Dirs, Settings};
pub(crate) use field::Field;
use iced::Task;
use iced::futures::channel::mpsc::UnboundedSender;
use iced::widget::operation;
use iced::widget::text_editor::Action;
use lengths::Typed;
use line::Line;
pub(crate) use panel::start_id;
use quill_book::{Book, Degree, Desk, Guests, Mode, Pin};
use quill_local::{Accounts, Mind, News, Places, Shelf, States, Who, has_ollama};
use quill_mate::{Lengths, Question, Slot};
use seat::Seat;
pub use seat::{AsOf, Tab};
use std::time::{Duration, Instant};
pub(crate) use turn::prose;

#[cfg(test)]
pub use avoid::LIST as AVOIDED;
pub const DRAFT: &str = "play draft";
pub const EDITED: &str = "play edited";
pub const TURNS: &str = "play turns";
pub const FOOT: &str = "play foot";
pub const HEAD: &str = "play head";
const HEAD_GAP: f32 = 4.0;
const LEAST: f32 = 300.0;
const NEAR: f32 = 24.0;
const MEASURE: f32 = 50.0;
const CALM: Duration = Duration::from_secs(20);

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
    Guests(Guests),
    Words(Degree, String),
    FirstWords,
    Adult(bool),
    Stay(bool),
    Noting(bool),
    Open(Degree),
    Ages,
    Age(String, String),
    Avoid,
    Avoided(Action),
    FirstAvoided,
    Pace(Option<quill_book::Pace>),
    Plan(plan::Part, String),
    Minds,
    Mind(Mind),
    Get(Mind),
    Halt,
    Doom(Mind),
    Remove(Mind),
    Hosted(hosted::Message),
}

pub struct Partner {
    pub seat: Option<Seat>,
    calm: Calm,
    typed: Typed,
    avoided: Field,
    states: States,
    card: Option<u32>,
    refused: Option<String>,
    doomed: Option<Mind>,
    has_program: bool,
    is_looked: bool,
    shelf: Shelf,
    accounts: Accounts,
    line: Line,
    news: UnboundedSender<app::Message>,
}

#[derive(Default)]
struct Calm {
    number: u64,
    since: Option<Instant>,
}

impl Partner {
    pub fn rest(&mut self, project: &mut Project, settings: &Settings, now: Instant) {
        let number = project.number();
        let since = *self.calm.since.get_or_insert(now);
        if number != self.calm.number {
            self.calm = Calm {
                number,
                since: Some(now),
            };
            return;
        }
        if let Some(seat) = &mut self.seat {
            seat.play.way.is_silent = !settings.is_noting;
        }
        let has_work = settings.is_noting
            && now.saturating_duration_since(since) > CALM
            && self.writers(settings, &project.book).mind.is_some()
            && self
                .seat
                .as_ref()
                .is_some_and(|seat| seat.is_idle() && seat.play.has_records_to_make(&project.book));
        if let Some(seat) = self.seat.as_mut().filter(|_| has_work) {
            seat.wake();
            self.next(project, settings);
        }
    }

    pub fn new(dirs: &Dirs, news: UnboundedSender<app::Message>) -> Self {
        let places = places_of(dirs);
        let line = Line::new(places.clone(), news.clone());
        let shelf = Shelf::new(&places, line.ring());
        Self {
            seat: None,
            calm: Calm::default(),
            typed: Typed::of(Lengths::default()),
            avoided: Field::default(),
            states: shelf.states(),
            card: None,
            refused: None,
            doomed: None,
            has_program: has_ollama(),
            is_looked: false,
            shelf,
            accounts: Accounts::new(&places, line.ring()),
            line,
            news,
        }
    }

    pub fn sit(&mut self, project: &Project) {
        self.line.stop_all();
        self.seat = Some(Seat::new(&project.book));
    }

    pub fn stand_up(&mut self) {
        self.line.stop_all();
        self.seat = None;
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

    pub fn settle(
        &mut self,
        project: Option<&mut Project>,
        settings: &Settings,
        is_kept: bool,
        has_talk: bool,
    ) {
        let (Some(project), Some(seat)) = (project, &mut self.seat) else {
            return;
        };
        if !is_kept && seat.drop_entries() {
            self.next(project, settings);
        }
        if let Some(seat) = self.seat.as_mut().filter(|_| has_talk) {
            seat.settle(&project.book);
        }
    }

    pub(crate) fn is_free(&self) -> bool {
        self.seat.as_ref().is_none_or(Seat::is_idle)
    }

    pub(crate) fn ask_aside(
        &mut self,
        mind: Mind,
        question: &Question,
        book: &Book,
    ) -> Result<(), String> {
        self.line.ask(&Who::Own { mind }, question, book)
    }

    pub(crate) fn stop_aside(&self, number: u32) {
        self.line.stop(number);
    }

    pub(crate) fn look(&mut self) {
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
        let writers = self.writers(settings, &project.book);
        if let Some(seat) = &mut self.seat {
            seat.play.way.pen = writers.pen();
            seat.play.is_leading = settings.is_leading;
            seat.play.way.is_staying = settings.is_scene_kept;
            seat.play.way.openness = settings.openness;
            seat.play.stale = settings.stale();
            seat.play.way.is_silent = !settings.is_noting;
            seat.set_lengths(settings.lengths());
            seat.next(project, &mut self.line, &writers);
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

#[cfg(not(test))]
fn places_of(dirs: &Dirs) -> Places {
    Places::new(&dirs.data)
}

#[cfg(test)]
fn places_of(dirs: &Dirs) -> Places {
    Places {
        programs: Vec::new(),
        ..Places::new(&dirs.data)
    }
}

fn to_end(tab: Tab) -> Task<app::Message> {
    operation::snap_to_end(tab.id(TURNS))
}

impl App {
    pub(crate) fn ask_mate(&mut self) {
        if let Some(project) = &mut self.project {
            self.partner.next(project, &self.settings);
        }
    }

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
        let is_covered = self.is_press_open() || self.is_lore_open();
        is_wanted && self.has_play() && !is_covered && !self.is_play_own()
    }

    pub(crate) fn has_play(&self) -> bool {
        match self.mode() {
            None => false,
            Some(Mode::Alone) => self.settings.is_talk && self.talk_pad().is_none(),
            Some(_) => true,
        }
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
        focus(self.tab_in(self.here).id(DRAFT))
    }

    fn to_turns(&self, tab: Tab) -> Task<app::Message> {
        let seat = self.partner.seat.as_ref();
        match seat.and_then(|seat| seat.slate(tab).offset()) {
            Some(offset) => operation::scroll_to(tab.id(TURNS), offset),
            None => to_end(tab),
        }
    }

    fn to_panel(&self, tab: Tab) -> Task<app::Message> {
        Task::batch([focus(tab.id(DRAFT)), self.to_turns(tab)])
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
            Message::Stay(is_on) => self.settings.is_scene_kept = is_on,
            Message::Open(openness) => self.settings.openness = openness,
            Message::Ages => return self.open_popup(Popup::Ages),
            Message::Age(name, text) => self.set_age(&name, &text),
            Message::Avoid => return self.open_avoided(),
            Message::Avoided(action) => self.change_avoided(action),
            Message::FirstAvoided => self.reset_avoided(),
            Message::Noting(is_on) => self.settings.is_noting = is_on,
            Message::Pace(pace) => {
                if let Some(project) = &mut self.project {
                    project.set(|book| book.set_pace(pace));
                }
            }
            Message::Plan(part, text) => {
                if let Some(project) = &mut self.project {
                    project.set(|book| part.write(&mut book.way.plan, &text));
                }
            }
            Message::Hosted(message) => return self.play_hosted(message),
            Message::Minds => {
                self.partner.look();
                let book = self.project.as_ref().map(|project| &project.book);
                self.partner.find_programs(&self.settings, book);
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
                self.reader.lost();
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
        let (aside, news): (Vec<_>, Vec<_>) =
            news.into_iter().partition(|(number, _)| *number >= FIRST);
        for (number, news) in aside {
            self.hear_lore(number, news);
        }
        let Some(project) = &mut self.project else {
            return Task::none();
        };
        self.partner.hear(project, &self.settings, news);
        let Some(seat) = &self.partner.seat else {
            return Task::none();
        };
        let tabs = Tab::ALL.into_iter();
        Task::batch(tabs.filter(|tab| seat.slate(*tab).is_at_end).map(to_end))
    }

    fn play_panel_on_off(&mut self) -> Task<app::Message> {
        if let Some(What::Pad(pad)) = self.what(self.here) {
            let is_open = self.talk_pad() == Some(pad);
            return self.lay_talk((!is_open).then_some(pad));
        }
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
        self.reader.is_open = false;
        self.open_play(true);
        self.take_talk_home();
        if !self.has_room_for_both() && !self.desk().play.is_own {
            self.settings.side.is_open = false;
        }
        self.partner.look();
        self.to_panel(self.tab_in(self.home))
    }

    fn play_switch(&mut self) -> Task<app::Message> {
        if let Some(What::Pad(pad)) = self.what(self.here) {
            return self.lay_talk(Some(pad));
        }
        let is_shown = self.is_play_shown() || self.is_play_own();
        let is_talk = is_shown && self.tab_in(self.here) == Tab::Talk;
        let shown = self.turn_tab(if is_talk { Tab::Story } else { Tab::Talk });
        if is_shown { shown } else { self.show_play() }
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
        let tab = self.tab_in(self.here);
        let (Some(project), Some(seat)) = (&mut self.project, &mut self.partner.seat) else {
            return Task::none();
        };
        let slate = seat.slate_mut(tab);
        match message {
            Message::Draft(action) => {
                if slate.draft.act(action) {
                    slate.trouble = None;
                    self.partner.calm.since = None;
                    seat.note_draft(project, tab);
                }
            }
            Message::Back => {
                if slate.draft.back() {
                    seat.note_draft(project, tab);
                } else if tab == Tab::Story || project.is_talk_last() {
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
                    return to_end(tab);
                }
            }
            Message::Arrived => seat.arrived(),
            Message::Earlier => slate.many += slate::TURNS,
            Message::Edit(id) => {
                seat.edit(project, tab, id);
                return focus(tab.id(EDITED));
            }
            Message::Leave => {
                slate.edited = None;
                return self.to_draft();
            }
            Message::Script(is_script) => project.set(|book| book.way.is_script = is_script),
            Message::Turns(turns) => project.set(|book| book.way.turns = turns),
            Message::Guests(guests) => project.set(|book| book.way.guests = guests),
            Message::Adult(is_on) => project.set(|book| book.set_adult(is_on)),
            Message::Several(id) => {
                let ids = seat.answers_from(project, id);
                return self.open_popup(Popup::Again(ids, String::new()));
            }
            Message::Copy(id) => {
                let text = seat.copied(&project.book, tab, id);
                self.tell("The text was copied.", None);
                return iced::clipboard::write(text);
            }
            message => return self.play_turn(message, tab),
        }
        Task::none()
    }

    fn play_turn(&mut self, message: Message, tab: Tab) -> Task<app::Message> {
        let (pad, has_writer) = (self.pad_asked(), self.has_writer());
        let (Some(project), Some(seat)) = (&mut self.project, &mut self.partner.seat) else {
            return Task::none();
        };
        let (desk, slate) = (seat.desk(tab), seat.slate(tab));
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
            Message::Enter | Message::Press if has_writer => {
                is_followed = match desk {
                    Desk::Story => seat.send(project),
                    Desk::Chat(_) => seat.ask(project, pad),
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
            Message::Keep => is_out = seat.keep_edit(project, tab),
            Message::TakeOut(id) => is_out = seat.take_out(project, desk, id),
            Message::Again(id) if has_writer => seat.run_again(project, tab, &[id], ""),
            Message::AskSeveral if has_writer => {
                if let Some(Popup::Again(ids, wish)) = self.popup.take() {
                    seat.run_again(project, tab, &ids, &wish);
                }
            }
            Message::Choose(id, take) => seat.choose(project, desk, id, take),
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
            Task::batch([self.to_draft(), to_end(tab)])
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
        Task::batch([self.show_play(), to_end(Tab::Story)])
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
        let paper = self.pad_asked().map_or(Paper::Page, Paper::Pad);
        let has_mind = self.writers().mind.is_some();
        let (Some(project), Some(seat)) = (&mut self.project, &mut self.partner.seat) else {
            return Task::none();
        };
        match message {
            Message::Tab(tab) => return self.turn_tab(tab),
            Message::Chat(chat) => {
                seat.open_chat(project, chat);
                return self.to_panel(Tab::Talk);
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
                return self.to_panel(Tab::Talk);
            }
            Message::AsOf(as_of) => {
                seat.as_of = as_of;
                return self.to_draft();
            }
            Message::Read(id, action) => seat.read(id, action),
            Message::Source(chapter, scene) => {
                project.show_book();
                project.go_to_scene(chapter, scene);
                return self.raise_home();
            }
            Message::ToPage(id) => {
                let text = seat.taken(&project.book, id);
                if !text.is_empty() {
                    let (told, way) = match paper {
                        Paper::Page => ("It was put on the page.", Command::Undo),
                        Paper::Pad(id) => ("It was put on the pad.", Command::UndoPad(id)),
                    };
                    if paper == Paper::Page {
                        project.show_book();
                    }
                    project.put_text(paper, &text);
                    self.tell(told, Some(way));
                    return focus(paper.id());
                }
            }
            Message::ToNotes(id) => {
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
