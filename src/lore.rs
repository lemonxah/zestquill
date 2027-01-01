mod choose;
mod edit;
mod links;
mod marks;
mod page;
mod review;
mod run;
mod store;

use crate::app::command::Command;
use crate::app::popup::Popup;
use crate::app::{self, App};
use crate::play::Field;
use edit::Open;
use iced::widget::text_editor::Action;
use iced::{Task, widget};
use marks::Marks;
#[cfg(test)]
pub use marks::UNSORTED;
use quill_book::Entry;
use quill_mate::lore::{Choice, Lore, Pick, Slot, Sort, Source};
pub(crate) use run::FIRST;
use run::Pace;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use store::Store;

pub const PAGE: &str = "lore page";
pub const PASTE: &str = "lore text";
pub const ENTRIES: &str = "lore entries";
pub const FIELDS: &str = "lore fields";
pub const FOOT: &str = "lore foot";
const PASTED: &str = "Pasted text";
const PAUSE: Duration = Duration::from_millis(if cfg!(test) { 0 } else { 600 });

#[derive(Clone, Debug)]
pub enum Message {
    Show,
    Hide,
    Begin(bool),
    Pasted(Action),
    Files,
    Picked(Vec<PathBuf>),
    Got(u64, Vec<Result<Source, String>>),
    Drop(usize),
    Read(bool),
    Halt,
    GoOn,
    Away,
    Group(usize),
    Entry(u32),
    Spot(usize),
    Out(u32, bool),
    OutAll(bool),
    Sort(Sort),
    Join(u32),
    Name(String),
    Others(String),
    FieldOut(usize, bool),
    FieldSlot(usize, Slot),
    FieldText(usize, Action),
    FieldPick(usize, Pick),
    FieldChoice(usize, Choice),
    Put(Sort),
    PutTo(u32),
    Take,
    Place(Entry, usize),
}

#[derive(Default)]
pub struct Reader {
    pub is_open: bool,
    paste: Field,
    texts: Vec<(Source, usize)>,
    sum: Sum,
    trouble: Option<String>,
    lore: Option<Lore>,
    is_on: bool,
    is_taken: bool,
    doomed: Option<Instant>,
    asked: Option<u32>,
    last: u32,
    waits: Option<String>,
    busy: Option<Instant>,
    pace: Pace,
    group: usize,
    open: Open,
    marks: Marks,
    place: Option<(Entry, usize)>,
    changes: u64,
    store: Store,
}

#[derive(Clone, Copy, Default)]
struct Sum {
    texts: usize,
    words: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Choose,
    Read,
    Review,
}

impl Reader {
    pub fn of(folder: &Path) -> Self {
        let store = Store::at(folder);
        let kept = store.read();
        let (lore, is_taken) = kept.map_or((None, false), |(lore, own)| (Some(lore), own));
        let words = lore.as_ref().map_or(0, |lore| Lore::words(&lore.sources));
        Self {
            lore,
            sum: Sum {
                texts: usize::from(words > 0),
                words,
            },
            is_taken,
            store,
            ..Self::default()
        }
    }

    pub fn close(&mut self) {
        self.store.close(self.lore.as_ref(), self.is_taken);
    }

    #[cfg(test)]
    pub fn found(&self) -> &[quill_mate::lore::Found] {
        self.lore.as_ref().map_or(&[], Lore::found)
    }

    #[cfg(test)]
    pub fn texts_again(&self) -> String {
        let sources = self.sources().into_iter();
        sources.map(|own| own.text).collect()
    }

    #[cfg(test)]
    pub fn rested(&mut self) {
        self.busy = None;
    }

    #[cfg(test)]
    pub fn open_spots(&self) -> Vec<String> {
        let lore = self.lore.as_ref().unwrap();
        let spots = lore.unsorted(lore.found()).into_iter();
        let spoken = |spot| quill_mate::lore::spoken(spot, &lore.sources);
        spots.map(spoken).collect()
    }

    fn phase(&self) -> Phase {
        match &self.lore {
            None => Phase::Choose,
            Some(lore) if lore.is_done() => Phase::Review,
            Some(_) => Phase::Read,
        }
    }

    pub fn is_running(&self) -> bool {
        self.is_on && self.phase() == Phase::Read
    }

    pub fn is_waiting(&self) -> bool {
        self.is_running() || self.phase() == Phase::Review && !self.is_taken
    }

    fn sources(&self) -> Vec<Source> {
        let pasted = Source {
            name: PASTED.into(),
            text: self.paste.text(),
        };
        let texts = self.texts.iter().map(|(source, _)| source.clone());
        let all = texts.chain([pasted]);
        all.filter(|own| !own.text.trim().is_empty()).collect()
    }

    fn count(&mut self) {
        let pasted = quill_book::words::count(&self.paste.text());
        let texts = self.texts.len() + usize::from(pasted > 0);
        let words: usize = self.texts.iter().map(|(_, words)| words).sum();
        let words = words + pasted;
        self.sum = Sum { texts, words };
    }

    fn changed(&mut self) {
        self.changes += 1;
        self.store.touch();
    }

    fn edited(&mut self, id: Option<u32>) {
        self.marks.one = id;
        self.store.touch();
    }

    fn begin(&mut self, has_model: bool) {
        let sources = self.sources();
        if sources.is_empty() {
            return;
        }
        if Lore::is_too_long(&sources) {
            self.trouble = Some("This is too long for one go. Take fewer files.".into());
            return;
        }
        let lore = Lore::new(sources);
        let lore = if has_model {
            lore
        } else {
            lore.without_model()
        };
        (self.lore, self.is_on, self.is_taken) = (Some(lore), has_model, false);
        (self.trouble, self.pace) = (None, Pace::default());
        self.changed();
    }

    fn throw_away(&mut self) {
        let is_sure = self.doomed.is_some_and(|since| since.elapsed() >= PAUSE);
        if !is_sure && !self.is_taken {
            self.doomed = self.doomed.or(Some(Instant::now()));
            return;
        }
        self.store.remove();
        let lore = self.lore.take().filter(|_| !self.is_taken);
        let (pasted, texts): (Vec<_>, Vec<_>) = lore
            .map_or(Vec::new(), |lore| lore.sources)
            .into_iter()
            .partition(|own| own.name == PASTED);
        let pasted = pasted.first().map_or("", |own| own.text.as_str());
        let texts = texts.into_iter().map(|own| {
            let words = Lore::words(std::slice::from_ref(&own));
            (own, words)
        });
        *self = Self {
            paste: Field::new(pasted),
            texts: texts.collect(),
            is_open: self.is_open,
            last: self.last,
            busy: self.busy,
            changes: self.changes + 1,
            store: std::mem::take(&mut self.store),
            ..Self::default()
        };
        self.count();
    }
}

fn stays(command: &Command) -> bool {
    matches!(
        command,
        Command::Lore
            | Command::Save
            | Command::Quit
            | Command::Zoom(_)
            | Command::Settings
            | Command::About
            | Command::Seek
            | Command::SeekBy(_)
            | Command::Think
            | Command::KeepThought
            | Command::NewBook
            | Command::ChooseHome
    )
}

impl App {
    pub fn is_lore_open(&self) -> bool {
        self.reader.is_open && self.project.is_some()
    }

    pub(crate) fn holds_lore(&mut self, command: &Command) -> bool {
        if !self.is_lore_open() {
            return false;
        }
        match command {
            Command::Back => self.reader.back(),
            Command::Ahead
            | Command::Bold
            | Command::Italic
            | Command::Scene
            | Command::NewChapter => {}
            own => {
                self.reader.is_open = stays(own);
                return false;
            }
        }
        true
    }

    pub(crate) fn show_lore(&mut self) -> Task<app::Message> {
        if self.project.is_none() {
            return Task::none();
        }
        self.is_bare = false;
        (self.reader.is_open, self.reader.doomed) = (true, None);
        self.partner.look();
        match self.reader.phase() {
            Phase::Choose => crate::kit::focus(widget::Id::new(PASTE)),
            _ => Task::none(),
        }
    }

    pub fn lore(&mut self, message: Message) -> Task<app::Message> {
        let is_away = matches!(message, Message::Away);
        let number = self.count;
        let has_mind = self.partner.mind(&self.settings).is_some();
        let reader = &mut self.reader;
        reader.doomed = reader.doomed.filter(|_| is_away);
        match message {
            Message::Show => return self.show_lore(),
            Message::Hide => reader.is_open = false,
            Message::Begin(is_on) => {
                if let Some(Popup::New(new)) = &mut self.popup {
                    new.is_lore = is_on;
                }
            }
            Message::Pasted(action) => {
                if reader.paste.act(action) {
                    reader.trouble = None;
                    reader.count();
                }
            }
            Message::Files => return choose::pick(self.dirs.documents.clone()),
            Message::Picked(paths) => choose::read(paths, number, self.news.clone()),
            Message::Got(own, files) if own == number => reader.take_files(files),
            Message::Got(..) => {}
            Message::Drop(place) => {
                if place < reader.texts.len() {
                    reader.texts.remove(place);
                    reader.count();
                }
            }
            Message::Read(has_model) if has_mind || !has_model => reader.begin(has_model),
            Message::Read(_) => {}
            Message::Halt => {
                reader.is_on = false;
                if let Some(number) = reader.asked.take() {
                    self.partner.stop_aside(number);
                }
            }
            Message::GoOn => {
                (reader.is_on, reader.trouble) = (true, None);
                reader.pace.rest();
            }
            Message::Away => {
                if let Some(number) = reader.asked.take() {
                    self.partner.stop_aside(number);
                }
                reader.throw_away();
            }
            Message::Take => return self.take_lore(),
            Message::Place(entry, place) => {
                let place = Some((entry, place));
                reader.place = place.filter(|own| reader.place.as_ref() != Some(own));
            }
            message => reader.review(message),
        }
        Task::none()
    }

    fn take_lore(&mut self) -> Task<app::Message> {
        let (Some(lore), Some(project)) = (&self.reader.lore, &mut self.project) else {
            return Task::none();
        };
        let mut taken = None;
        project.change_all(|book| taken = Some(lore.take_over(book)));
        let taken = taken.unwrap_or_default();
        (self.reader.is_taken, self.reader.is_open) = (true, false);
        self.reader.changed();
        let many = |count: usize, one: &str, all: &str| match count {
            1 => format!("1 {one}"),
            _ => format!("{count} {all}"),
        };
        let mut text = vec![many(taken.new, "new entry", "new entries")];
        if taken.filled > 0 {
            text.push(many(
                taken.filled,
                "page was added to",
                "pages were added to",
            ));
        }
        if taken.open > 0 {
            text.push(many(taken.open, "open question", "open questions"));
        }
        let text = format!("Taken over: {}.", text.join(", "));
        self.tell(text, Some(Command::Undo));
        Task::none()
    }
}
