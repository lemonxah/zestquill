mod field;
mod line;
mod minds;
mod panel;
mod seat;
mod sheets;
#[cfg(test)]
mod tests;
mod turn;

use crate::app::command::Command;
use crate::app::popup::Popup;
use crate::app::project::Project;
use crate::app::{self, App, focus};
use crate::settings::{Dirs, Settings};
use iced::Task;
use iced::futures::channel::mpsc::UnboundedSender;
use iced::widget::operation;
use iced::widget::text_editor::Action;
use line::Line;
use quill_book::{Degree, Mode};
use quill_local::{Mind, News, Places, Shelf, States, has_ollama};
use seat::Seat;

pub const DRAFT: &str = "play draft";
pub const EDITED: &str = "play edited";
pub const TURNS: &str = "play turns";
pub const FOOT: &str = "play foot";
pub const LEAST: f32 = 300.0;
const NEAR: f32 = 24.0;

#[derive(Clone, Debug)]
pub enum Message {
    Ring,
    Card(Option<u32>),
    Panel,
    Side,
    Draft(Action),
    Back,
    Enter,
    Press,
    Start(usize, Action),
    Chapter(u32),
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
    Way,
    Mode(Mode),
    Script(bool),
    Turns(Degree),
    Adult(bool),
    Minds,
    Mind(Mind),
    Get(Mind),
    Halt,
    Doom(Mind),
    Remove(Mind),
}

pub struct Partner {
    pub seat: Option<Seat>,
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
        let seat = self.seat.as_mut();
        seat.is_some_and(|seat| seat.edited.take().is_some())
    }

    pub fn undone(&mut self, project: &mut Project) {
        if let Some(seat) = &mut self.seat {
            seat.undone(project);
            if !seat.is_busy() {
                seat.quit(&self.line);
            }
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
    pub fn is_play_shown(&self) -> bool {
        self.is_play_open() && (!self.is_card_open() || self.has_room_for_both())
    }

    pub fn is_play_open(&self) -> bool {
        let is_wanted = self.settings.is_play && !self.is_press_open();
        is_wanted && self.has_play() && !self.is_play_own()
    }

    pub(crate) fn has_play(&self) -> bool {
        let project = self.project.as_ref();
        project.is_some_and(|project| project.book.way.mode != Mode::Alone)
    }

    pub fn play(&mut self, message: Message) -> Task<app::Message> {
        match message {
            Message::Ring => return self.play_ring(),
            Message::Card(card) => self.partner.card = card,
            Message::Panel => return self.play_panel_on_off(),
            Message::Side => self.change_desk(|desk| desk.is_play_left = !desk.is_play_left),
            Message::Way => return self.open_popup(Popup::Way),
            Message::Minds => {
                self.partner.look();
                (self.partner.refused, self.partner.doomed) = (None, None);
                return self.open_popup(Popup::Minds);
            }
            Message::Mode(mode) => self.play_mode(mode),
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
        if seat.is_some_and(|seat| seat.is_at_end) {
            to_end()
        } else {
            Task::none()
        }
    }

    fn play_panel_on_off(&mut self) -> Task<app::Message> {
        if self.project.is_some() && !self.has_play() {
            return self.open_popup(Popup::Way);
        }
        if self.is_play_own() {
            return self.change_places();
        }
        if self.is_play_shown() {
            self.settings.is_play = false;
            self.is_bare = false;
            return focus(app::PAGE);
        }
        self.show_play()
    }

    pub(crate) fn show_play(&mut self) -> Task<app::Message> {
        (self.settings.is_play, self.is_bare) = (true, false);
        if !self.has_room_for_both() {
            self.settings.side.is_open = false;
        }
        self.partner.look();
        Task::batch([focus(DRAFT), to_end()])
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
                seat.stop(project);
                seat.quit(&self.partner.line);
            }
            project.set(|book| book.way.mode = mode);
        }
        self.settings.is_play |= mode != Mode::Alone;
    }

    fn play_seat(&mut self, message: Message) -> Task<app::Message> {
        let (Some(project), Some(seat)) = (&mut self.project, &mut self.partner.seat) else {
            return Task::none();
        };
        let has_mind = minds::ready(&self.partner.states, &self.settings).is_some();
        match message {
            Message::Draft(action) => {
                if seat.draft.act(action) {
                    seat.trouble = None;
                    let text = seat.draft.text();
                    project.set(|book| book.draft = text);
                }
                return Task::none();
            }
            Message::Back => {
                if !seat.draft.back() {
                    return Task::done(app::Message::Do(Command::Undo));
                }
                let text = seat.draft.text();
                project.set(|book| book.draft = text);
                return Task::none();
            }
            Message::Start(place, action) => {
                if let Some(field) = seat.start.get_mut(place) {
                    field.act(action);
                    seat.trouble = None;
                }
                return Task::none();
            }
            Message::Edited(action) => {
                if let Some((_, field)) = &mut seat.edited {
                    field.act(action);
                }
                return Task::none();
            }
            Message::At(offset, is_near) => {
                seat.scrolled(offset, is_near);
                return Task::none();
            }
            Message::Earlier => {
                seat.many += seat::TURNS;
                return Task::none();
            }
            Message::Edit(id) => {
                seat.edit(project, id);
                return focus(EDITED);
            }
            Message::Leave => {
                seat.edited = None;
                return focus(DRAFT);
            }
            Message::Script(is_script) => {
                project.set(|book| book.way.is_script = is_script);
                return Task::none();
            }
            Message::Turns(turns) => {
                project.set(|book| book.way.turns = turns);
                return Task::none();
            }
            Message::Adult(is_on) => {
                project.set(|book| book.set_adult(is_on));
                return Task::none();
            }
            Message::Several(id) => {
                let ids = seat.answers_from(project, id);
                return self.open_popup(Popup::Again(ids, String::new()));
            }
            Message::Copy(id) => {
                let text = project.book.place_of(id).map(|place| {
                    let text = &project.book.pieces[place].text;
                    if project.book.way.is_script {
                        text.clone()
                    } else {
                        quill_book::mark::unmarked(text)
                    }
                });
                self.tell("The turn was copied.", None);
                return iced::clipboard::write(text.unwrap_or_default());
            }
            _ => {}
        }
        let mut is_followed = false;
        match message {
            Message::Enter if seat.draft.is_empty() || !has_mind => {}
            Message::Enter => is_followed = seat.send(project),
            Message::Press if seat.is_busy() => {
                if !seat.is_double() {
                    seat.stop(project);
                }
            }
            Message::Press if has_mind => is_followed = seat.send(project),
            Message::Chapter(id) => {
                seat.go_to(project, id);
                is_followed = true;
            }
            Message::Keep if seat.keep_edit(project) => {
                self.app_told_out();
            }
            Message::TakeOut(id) => {
                if seat.take_out(project, id) {
                    self.app_told_out();
                }
            }
            Message::Again(id) if has_mind => seat.run_again(project, &[id], ""),
            Message::AskSeveral if has_mind => {
                if let Some(Popup::Again(ids, wish)) = self.popup.take() {
                    seat.run_again(project, &ids, &wish);
                }
            }
            Message::Choose(id, take) => seat.choose(project, id, take),
            _ => {}
        }
        if let Some(project) = &mut self.project {
            self.partner.next(project, &self.settings);
        }
        if is_followed {
            Task::batch([focus(DRAFT), to_end()])
        } else {
            Task::none()
        }
    }

    fn app_told_out(&mut self) {
        self.tell("The turn was taken out.", Some(Command::Undo));
    }
}
