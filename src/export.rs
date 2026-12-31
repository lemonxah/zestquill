mod pages;
mod panel;
mod worker;

use crate::app::files::Ask;
use crate::app::project::{Project, Section};
use crate::app::{self, App};
use iced::advanced::image::Handle;
use iced::mouse::ScrollDelta;
use iced::{Size, Task, window};
use pages::Fit;
use quill_export::{Choice, Done, Kind, Pages, Work};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};
use worker::{News, Order};

const PAUSE: Duration = Duration::from_millis(600);
const WHEEL: f32 = 60.0;
const LONGEST: usize = 100;

#[derive(Clone, Debug)]
pub enum Message {
    Choice(Box<Choice>),
    From(Option<u32>),
    Until(Option<u32>),
    Wide(String),
    High(String),
    Language(String),
    Room(Size),
    Scale(f32),
    Turn(bool),
    Page(usize),
    Wheel(ScrollDelta),
    News(News),
    Ask,
    Stop,
    Ended(Result<Done, String>),
    AskCover,
    DropCover,
}

#[derive(Clone, Debug, Default)]
pub enum Shown {
    #[default]
    Nothing,
    Pages(Arc<Pages>),
    Text(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Told {
    pub text: String,
    pub is_bad: bool,
}

struct Picture {
    number: u64,
    size: (u32, u32),
    handle: Handle,
}

pub struct Press {
    painter: Sender<Order>,
    is_awake: bool,
    from: Option<u32>,
    until: Option<u32>,
    wide: String,
    high: String,
    number: u64,
    seen: u64,
    stale: Option<(u64, Instant)>,
    lay: Option<Work>,
    shown: Shown,
    shown_number: u64,
    fault: Option<String>,
    page: usize,
    room: Size,
    scale: f32,
    wheel: f32,
    pictures: HashMap<usize, Picture>,
    run: Option<Work>,
    told: Option<Told>,
    folder: Option<PathBuf>,
}

impl Drop for Press {
    fn drop(&mut self) {
        for work in [&self.lay, &self.run].into_iter().flatten() {
            work.stop();
        }
    }
}

fn plain_number(size: f32) -> String {
    let text = format!("{size:.3}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

pub fn inches(text: &str) -> Option<f32> {
    let text = text.trim().to_lowercase().replace(',', ".");
    let units = [("mm", 25.4), ("cm", 2.54), ("in", 1.0), ("\"", 1.0)];
    let own = units
        .iter()
        .find_map(|(unit, by)| text.strip_suffix(unit).map(|number| (number.trim(), *by)));
    let (number, by) = own.unwrap_or((&text, 1.0));
    let size: f32 = number.parse().ok()?;
    (size.is_finite() && size > 0.0).then_some(size / by)
}

pub fn file_name(title: &str, ending: &str) -> String {
    let is_kept = |letter: &char| !letter.is_control() && !"/\\:*?\"<>|".contains(*letter);
    let name: String = title.chars().filter(is_kept).take(LONGEST).collect();
    let name = name.trim().trim_start_matches('.');
    let name = if name.is_empty() { "Book" } else { name };
    format!("{name}.{ending}")
}

impl Press {
    fn new(choice: &Choice, tell: impl Fn(News) + Send + 'static) -> Self {
        Self {
            painter: worker::painter(tell),
            is_awake: false,
            from: None,
            until: None,
            wide: plain_number(choice.wide),
            high: plain_number(choice.high),
            number: 0,
            seen: 0,
            stale: None,
            lay: None,
            shown: Shown::Nothing,
            shown_number: 0,
            fault: None,
            page: 0,
            room: Size::ZERO,
            scale: 1.0,
            wheel: 0.0,
            pictures: HashMap::new(),
            run: None,
            told: None,
            folder: None,
        }
    }

    pub fn is_busy(&self) -> bool {
        self.lay.is_some() || self.run.is_some()
    }

    fn show(&mut self, shown: Shown) {
        let old = std::mem::replace(&mut self.shown, shown);
        if let Shown::Pages(pages) = old {
            let _ = self.painter.send(Order::Forget(pages));
        }
    }

    fn rest(&mut self) {
        if let Some(lay) = self.lay.take() {
            lay.stop();
        }
        self.is_awake = false;
        self.number += 1;
        self.stale = None;
        self.pictures.clear();
        self.show(Shown::Nothing);
    }

    fn fit(&self, kind: Kind) -> Option<Fit> {
        let Shown::Pages(pages) = &self.shown else {
            return None;
        };
        let is_there = self.room.width > 0.0 && pages.count() > 0;
        let is_double = kind == Kind::Print;
        is_there.then(|| Fit::new((self.room, self.scale), pages.shape(), is_double))
    }

    fn draw(&mut self, kind: Kind) {
        let (Some(fit), Shown::Pages(pages)) = (self.fit(kind), &self.shown) else {
            return;
        };
        let count = pages.count();
        self.page = self.page.min(count - 1);
        let size = fit.pixels(self.scale);
        let mut places = fit.around(self.page, count);
        self.pictures.retain(|place, _| places.contains(place));
        let number = self.shown_number;
        places.retain(|place| {
            let own = self.pictures.get(place);
            own.is_none_or(|own| (own.number, own.size) != (number, size))
        });
        if !places.is_empty() {
            let pages = Arc::clone(pages);
            let _ = self.painter.send(Order::Draw {
                number,
                pages,
                places,
                size,
            });
        }
    }

    fn turn(&mut self, kind: Kind, is_back: bool) {
        let (Some(fit), Shown::Pages(pages)) = (self.fit(kind), &self.shown) else {
            return;
        };
        self.page = fit.beside(self.page, pages.count(), is_back);
        self.draw(kind);
    }

    fn news(&mut self, news: News, kind: Kind) {
        let is_mine = |number: u64| self.is_awake && number == self.number;
        match news {
            News::Pages(number, pages) if is_mine(number) => {
                (self.lay, self.fault, self.shown_number) = (None, None, number);
                self.show(Shown::Pages(pages));
                self.draw(kind);
            }
            News::Text(number, text) if is_mine(number) => {
                (self.lay, self.fault) = (None, None);
                self.pictures.clear();
                self.show(Shown::Text(text));
            }
            News::Failed(number, text) if is_mine(number) => {
                (self.lay, self.fault) = (None, Some(text));
            }
            News::Drawn(number, place, size, handle)
                if self.is_awake && number == self.shown_number =>
            {
                let own = Picture {
                    number,
                    size,
                    handle,
                };
                self.pictures.insert(place, own);
            }
            _ => {}
        }
    }
}

fn choice(project: &Project) -> Choice {
    Choice::read(&project.book.export)
}

impl App {
    pub fn is_press_open(&self) -> bool {
        let project = self.project.as_ref();
        project.is_some_and(|project| project.section == Section::Export)
    }

    fn telling(&self) -> impl Fn(Message) + Clone + Send + 'static {
        let (count, news) = (self.count, self.news.clone());
        move |message| {
            let _ = news.unbounded_send(app::Message::Export(count, message));
        }
    }

    pub fn wake_press(&mut self) {
        let Some(project) = &self.project else {
            return;
        };
        if self.press.is_none() {
            let tell = self.telling();
            let tell = move |news| tell(Message::News(news));
            self.press = Some(Press::new(&choice(project), tell));
        }
        self.lay();
    }

    fn lay(&mut self) {
        let tell = self.telling();
        let (Some(press), Some(project)) = (&mut self.press, &self.project) else {
            return;
        };
        if let Some(lay) = press.lay.take() {
            lay.stop();
        }
        press.number += 1;
        (press.seen, press.stale, press.is_awake) = (project.number(), None, true);
        press.told = None;
        let work = worker::lay(press.number, press.order(project), move |news| {
            tell(Message::News(news));
        });
        press.lay = Some(work);
    }

    pub fn has_press_ticks(&self) -> bool {
        let (Some(press), Some(project)) = (&self.press, &self.project) else {
            return false;
        };
        let is_open = self.is_press_open();
        press.is_busy() || press.is_awake != is_open || is_open && press.seen != project.number()
    }

    pub fn tick_press(&mut self, now: Instant) {
        let is_open = self.is_press_open();
        let (Some(press), Some(project)) = (&mut self.press, &self.project) else {
            return;
        };
        let number = project.number();
        match press.stale {
            _ if !is_open => {
                if press.is_awake {
                    press.rest();
                }
            }
            _ if press.is_awake && press.seen == number => {}
            Some((old, since)) if old == number => {
                if now.saturating_duration_since(since) >= PAUSE {
                    self.lay();
                }
            }
            _ => press.stale = Some((number, now)),
        }
    }

    fn choose_export(&mut self, change: impl FnOnce(&mut Choice)) {
        if let Some(project) = &mut self.project {
            let mut own = choice(project);
            let old = own.clone();
            change(&mut own);
            if own != old {
                project.change_things(|book| own.write(&mut book.export));
                self.lay();
            }
        }
    }

    pub fn export(&mut self, message: Message) -> Task<app::Message> {
        let Some(kind) = self.project.as_ref().map(|own| choice(own).format) else {
            return Task::none();
        };
        let Some(press) = &mut self.press else {
            return Task::none();
        };
        match message {
            Message::Choice(new) => self.choose_export(|choice| *choice = *new),
            Message::Wide(text) => {
                let size = inches(&text);
                press.wide = text;
                self.choose_export(|choice| choice.wide = size.unwrap_or(choice.wide));
            }
            Message::High(text) => {
                let size = inches(&text);
                press.high = text;
                self.choose_export(|choice| choice.high = size.unwrap_or(choice.high));
            }
            Message::Language(tag) => {
                if let Some(project) = &mut self.project {
                    project.change_things(|book| book.language = tag);
                }
                self.lay();
            }
            Message::From(from) => {
                press.from = from;
                if self.is_part_turned() {
                    self.set_until(None);
                }
                self.lay();
            }
            Message::Until(until) => self.set_until(until),
            Message::Room(room) => {
                press.room = room;
                press.draw(kind);
                let scale = window::latest().and_then(window::scale_factor);
                let count = self.count;
                return scale.map(move |scale| app::Message::Export(count, Message::Scale(scale)));
            }
            Message::Scale(scale) => {
                press.scale = scale.clamp(0.5, 4.0);
                press.draw(kind);
            }
            Message::Turn(is_back) => press.turn(kind, is_back),
            Message::Page(page) => {
                press.page = page;
                press.draw(kind);
            }
            Message::Wheel(delta) => press.wheel(delta, kind),
            Message::News(news) => press.news(news, kind),
            Message::Ask => return self.ask_export(),
            Message::Stop => {
                if let Some(run) = &press.run {
                    run.stop();
                }
            }
            Message::Ended(done) => self.exported(done),
            Message::AskCover => return self.ask_cover(),
            Message::DropCover => self.set_cover(String::new()),
        }
        Task::none()
    }

    fn is_part_turned(&self) -> bool {
        let (Some(press), Some(project)) = (&self.press, &self.project) else {
            return false;
        };
        let order = |id: Option<u32>| id.map(|id| project.book.order(id));
        let (from, until) = (order(press.from), order(press.until));
        from.zip(until).is_some_and(|(from, until)| until < from)
    }

    fn set_until(&mut self, until: Option<u32>) {
        if let Some(press) = &mut self.press {
            press.until = until;
        }
        if self.is_part_turned()
            && let Some(press) = &mut self.press
        {
            press.from = None;
        }
        self.lay();
    }

    fn ask_export(&mut self) -> Task<app::Message> {
        let Some(project) = &self.project else {
            return Task::none();
        };
        let ending = choice(project).wish().format.ending();
        let name = file_name(&project.book.title, ending);
        let known = &self.settings.exports;
        let own = project.folder.join("export");
        let start = if known.is_dir() { known.clone() } else { own };
        let start = if start.is_dir() {
            start
        } else {
            self.dirs.documents.clone()
        };
        app::files::pick(Ask::Export(name), start)
    }

    fn ask_cover(&self) -> Task<app::Message> {
        app::files::pick(Ask::Cover, self.dirs.documents.clone())
    }

    fn set_cover(&mut self, name: String) {
        if let Some(project) = &mut self.project {
            project.change_things(|book| book.matter.cover = name);
        }
        self.lay();
    }

    pub fn take_cover(&mut self, path: &Path) {
        let Some(project) = &self.project else {
            return;
        };
        let checked = quill_export::Cover::read(path).map_err(|fault| fault.to_string());
        let kept = checked.and_then(|_| {
            let kept = quill_book::files::keep_picture(&project.folder, path);
            kept.map_err(|trouble| trouble.to_string())
        });
        match kept {
            Ok(name) => self.set_cover(name),
            Err(text) => self.tell(text, None),
        }
    }

    pub fn start_export(&mut self, mut path: PathBuf) {
        let tell = self.telling();
        let (Some(press), Some(project)) = (&mut self.press, &self.project) else {
            return;
        };
        let bad = |text: String| Some(Told { text, is_bad: true });
        let (book, wish) = press.order(project);
        let ending = wish.format.ending();
        let has_ending = path
            .extension()
            .is_some_and(|own| own.eq_ignore_ascii_case(ending));
        if !has_ending {
            let mut name = path.file_name().unwrap_or_default().to_owned();
            name.push(format!(".{ending}"));
            path.set_file_name(&name);
            if path.exists() {
                let name = name.to_string_lossy();
                press.told = bad(format!(
                    "{name} exists already. Choose it in the dialog to write over it."
                ));
                return;
            }
        }
        let folder = path.parent().unwrap_or(&path).to_owned();
        self.settings.exports = if folder.starts_with(&project.folder) {
            PathBuf::new()
        } else {
            folder.clone()
        };
        (press.told, press.folder) = (None, Some(folder));
        let run = quill_export::start(book, wish, path, move |done| {
            tell(Message::Ended(done.map_err(|fault| fault.to_string())));
        });
        press.run = Some(run);
    }

    fn exported(&mut self, done: Result<Done, String>) {
        let is_open = self.is_press_open();
        let Some(press) = &mut self.press else {
            return;
        };
        press.run = None;
        let is_bad = done.is_err();
        let text = match done {
            Ok(done) => {
                let name = done.path.file_name().unwrap_or_default().to_string_lossy();
                let pages = done.pages.map(|count| format!(", {count} pages"));
                let notes = done.notes.iter().map(|note| format!("\n{note}"));
                let notes: String = notes.collect();
                format!("Written: {name}{}.{notes}", pages.unwrap_or_default())
            }
            Err(text) => text,
        };
        if !is_open {
            self.tell(text.clone(), None);
        }
        if let Some(press) = &mut self.press {
            press.told = Some(Told { text, is_bad });
        }
    }
}

impl Press {
    fn order(&self, project: &Project) -> (quill_export::Manuscript, quill_export::Wish) {
        let mut book = project.book.manuscript(Some(&project.folder));
        let place = |id: Option<u32>| {
            let id = id?;
            book.chapters.iter().position(|own| own.id == id)
        };
        let (from, until) = (place(self.from), place(self.until));
        if let Some(until) = until {
            book.chapters.truncate(until + 1);
        }
        if let Some(from) = from {
            book.chapters.drain(..from.min(book.chapters.len()));
        }
        (book, choice(project).wish())
    }

    fn wheel(&mut self, delta: ScrollDelta, kind: Kind) {
        let by = match delta {
            ScrollDelta::Lines { y, .. } => y * WHEEL,
            ScrollDelta::Pixels { y, .. } => y,
        };
        self.wheel += by;
        if self.wheel.abs() >= WHEEL {
            let is_back = self.wheel > 0.0;
            self.wheel = 0.0;
            self.turn(kind, is_back);
        }
    }
}
