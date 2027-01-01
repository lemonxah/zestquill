use super::command::Command;
use super::project::Project;
use super::windows::What;
use super::{App, FOUND, Line, Message, focus};
use crate::pads::{Both, Paper, Take};
use crate::proof::{self, Act};
use crate::spelling::{self, Asked, Word};
use iced::widget::{Id, operation};
use iced::{Task, window};
use quill_book::find::Found;
use quill_book::{Kind, Shift, Stand};
use std::path::PathBuf;

pub const NO_GENRE: &str = "none";
pub const SHOWN: usize = 8;
const MOST_FOUND: usize = 200;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    Chapter(u32),
    Card(String),
    Note(u32),
    Point(u32),
    Thought(u32),
    Pad(u32),
    Text,
    Word(Word),
    Field(Asked),
    Checks,
    Book(PathBuf, bool),
    Lanes(crate::lanes::menu::Aim),
    Add,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct New {
    pub title: String,
    pub author: String,
    pub genre: String,
    pub mode: quill_book::Mode,
    pub is_lore: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Seek {
    pub words: String,
    pub found: Vec<Found>,
    pub at: usize,
    pub top: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Named {
    Chapter(u32),
    Pad(u32),
    Book(PathBuf),
    Chat(u32),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Popup {
    Menu(Target, iced::Point),
    New(New),
    Seek(Seek),
    Thought(String),
    Name(Named, String),
    Settings(f32),
    About,
    Versions(Option<Vec<quill_book::files::Version>>),
    Trash(PathBuf, String),
    Unsaved(String),
    Way,
    Ages,
    Avoid,
    Minds,
    Agree(quill_local::Partner),
    Line(u32, String),
    Again(Vec<u32>, String),
    Entries,
    Both(Both),
    Facts,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub symbol: &'static str,
    pub name: String,
    pub message: Option<Message>,
    pub is_apart: bool,
}

impl PartialEq for Message {
    fn eq(&self, other: &Self) -> bool {
        format!("{self:?}") == format!("{other:?}")
    }
}

pub(crate) fn item(symbol: &'static str, name: &str, command: Command) -> Item {
    Item {
        symbol,
        name: name.into(),
        message: Some(Message::Do(command)),
        is_apart: false,
    }
}

impl Item {
    pub fn only_if(mut self, is_possible: bool) -> Self {
        if !is_possible {
            self.message = None;
        }
        self
    }

    pub fn apart(mut self) -> Self {
        self.is_apart = true;
        self
    }
}

fn of_chapter(project: &Project, id: u32) -> Vec<Item> {
    let place = project.book.order(id);
    let is_end = place + 1 >= project.book.chapters.len();
    let chapter = project.book.chapter(id);
    let (is_plain, is_out) = chapter.map_or((false, false), |own| (own.is_plain, own.is_out));
    let tick = |is_on: bool| if is_on { "check" } else { "" };
    vec![
        item("pencil", "Rename", Command::NameChapter(id)),
        item("plus", "New chapter after it", Command::NewAfter(id)),
        item(
            "circle-check",
            proof::BOOK,
            Command::Check(Act::Chapter(id)),
        ),
        item("arrow-up", "Move up", Command::MoveChapter(id, false)).only_if(place > 0),
        item("arrow-down", "Move down", Command::MoveChapter(id, true)).only_if(!is_end),
        item("join", "Join with the next one", Command::JoinChapter(id)).only_if(!is_end),
        item(
            tick(is_plain),
            "Without a number",
            Command::PlainChapter(id),
        ),
        item(
            tick(is_out),
            "Not part of the book",
            Command::OutChapter(id),
        ),
        item("trash-2", "Delete", Command::RemoveChapter(id)).apart(),
    ]
}

fn of_point(project: &Project, id: u32) -> Vec<Item> {
    let book = &project.book;
    let stand = book.point(id).map(|point| point.stand);
    let mut items = vec![
        item("plus", "New point below", Command::NewPoint(Some(id))),
        item(
            "corner-down-right",
            "New point inside",
            Command::PointUnder(id),
        ),
        item("arrow-up", "Move up", Command::ShiftPoint(id, Shift::Up)),
        item(
            "arrow-down",
            "Move down",
            Command::ShiftPoint(id, Shift::Down),
        ),
        item("indent", "Move in", Command::ShiftPoint(id, Shift::In)),
        item("outdent", "Move out", Command::ShiftPoint(id, Shift::Out)),
        item("join", "Join with the next one", Command::JoinPoint(id)),
    ];
    items.extend(Stand::ALL.map(|own| {
        let symbol = if Some(own) == stand { "check" } else { "" };
        item(
            symbol,
            &format!("It is {}", own.name()),
            Command::StandPoint(id, own),
        )
    }));
    let linked = book.point(id).and_then(|point| point.chapter);
    match linked.filter(|id| book.chapter(*id).is_some()) {
        Some(chapter) => {
            let name = format!("Go to \u{201c}{}\u{201d}", book.heading(chapter));
            items.push(item("book-open", &name, Command::GoToChapter(chapter)));
            items.push(item("x", "Not in a chapter", Command::LinkPoint(id, None)));
        }
        None => {
            let here = project.chapter_here();
            let name = here.map_or("Link with a chapter".into(), |here| {
                format!("Belongs to \u{201c}{}\u{201d}", book.heading(here))
            });
            let link = item("link", &name, Command::LinkPoint(id, here));
            items.push(link.only_if(here.is_some()));
            items.push(item(
                "file-plus",
                "Make a chapter of it",
                Command::ChapterOf(id),
            ));
        }
    }
    items.push(item("trash-2", "Delete", Command::RemovePoint(id)).apart());
    items
}

fn of_thought(id: u32) -> Vec<Item> {
    vec![
        item(
            "git-branch",
            "Into the storyline",
            Command::ThoughtToPoint(id),
        ),
        item("user", "Make a character of it", Command::ThoughtToCard(id)),
        item(
            "globe",
            "Into the world",
            Command::ThoughtToNote(id, Kind::World),
        ),
        item("trash-2", "Delete", Command::RemoveThought(id)).apart(),
    ]
}

fn of_pad(project: &Project, id: u32, can_send: bool) -> Vec<Item> {
    let has_text = project.book.pad(id).is_some_and(|pad| !pad.is_empty());
    let is_taken = project
        .book
        .pad(id)
        .is_some_and(|pad| pad.passage.is_some());
    let put = if is_taken {
        item(
            "book-down",
            "Back into the chapter",
            Command::Take(Take::Back(id)),
        )
    } else {
        item("book-down", "Put into the book", Command::PutPad(id))
    };
    let own = Item {
        symbol: "app-window",
        name: "Open in its own window".into(),
        message: Some(Message::Beside(What::Pad(id), true)),
        is_apart: false,
    };
    vec![
        item("square-pen", "Open", Command::OpenPad(id)),
        own,
        item("pencil", "Rename", Command::NamePad(id)),
        put.only_if(has_text),
        item("message", "Send to the role play", Command::SendPad(id)).only_if(can_send),
        item("copy", "Copy the text", Command::CopyPad(id)).only_if(has_text),
        item("eraser", "Empty", Command::EmptyPad(id)).only_if(has_text),
        item("trash-2", "Delete", Command::RemovePad(id)).apart(),
    ]
}

fn of_book(path: &std::path::Path, is_archived: bool, is_open: bool) -> Vec<Item> {
    let archive = if is_archived {
        "Back from the archive"
    } else {
        "Put into the archive"
    };
    let path = || path.to_owned();
    vec![
        item("folder-open", "Open", Command::Open(path())).only_if(!is_open),
        item("copy", "Open in a new window", Command::OpenBeside(path())).only_if(!is_open),
        item("pencil", "Rename", Command::NameBook(path())),
        item("file-archive", "Pack into one file", Command::Pack(path())),
        item("folder", "Show the folder", Command::ShowFolder(path())),
        item("library", archive, Command::Archive(path(), !is_archived)).only_if(!is_open),
        item("trash-2", "Move to the trash", Command::AskTrash(path()))
            .only_if(!is_open)
            .apart(),
    ]
}

impl App {
    fn of_text(&self, project: &Project) -> Vec<Item> {
        let paper = self.paper_in_use();
        let has_selection = project.page_of(paper).has_selection();
        let copy = item("copy", "Copy", Command::CopyText).only_if(has_selection);
        let ask = item(
            "message-circle-question-mark",
            "Ask about this",
            Command::Ask,
        );
        let ask = ask.only_if(has_selection);
        let avoid = item("eraser", "Avoid this phrase", Command::Avoid);
        let avoid = avoid.only_if(self.phrase_here().is_some());
        let check = item("circle-check", proof::BOOK, Command::Check(Act::Here));
        let has_part = project.part_here(paper).is_some();
        let check = check.only_if(has_part);
        let facts = proof::facts_entry().only_if(has_part);
        if paper != Paper::Page {
            return vec![ask, copy, avoid, check.apart(), facts];
        }
        let pad = |name: &str, is_after: bool| item("square-pen", name, Command::PadHere(is_after));
        let take = item("notebook-pen", "Take to a pad", Command::Take(Take::Text));
        vec![
            take.only_if(project.passage_here().is_some()),
            pad("Scratch pad before this", false),
            pad("Scratch pad after this", true),
            ask.apart(),
            copy,
            avoid,
            check.apart(),
            facts,
        ]
    }

    pub(crate) fn is_menu_in(&self, window: window::Id) -> bool {
        matches!(self.popup, Some(Popup::Menu(..))) && self.popup_at == window
    }

    pub(super) fn is_menu_open(&self) -> bool {
        self.is_menu_in(self.here)
    }

    fn menu_items(&self) -> Vec<Item> {
        match &self.popup {
            Some(Popup::Menu(target, _)) => self.items(target),
            _ => Vec::new(),
        }
    }

    pub(super) fn step_menu(&mut self, is_back: bool) {
        let items = self.menu_items();
        let possible = items
            .iter()
            .enumerate()
            .filter(|(_, item)| item.message.is_some());
        let mut rows = possible.map(|(row, _)| row);
        self.menu_row = match self.menu_row {
            Some(own) if is_back => rows.rfind(|row| *row < own).or(Some(own)),
            Some(own) => rows.find(|row| *row > own).or(Some(own)),
            None if is_back => rows.last(),
            None => rows.next(),
        };
    }

    pub(super) fn take_menu(&mut self) -> Task<Message> {
        let row = self.menu_row.filter(|_| self.is_menu_open());
        let item = row.and_then(|row| self.menu_items().into_iter().nth(row));
        match item.and_then(|item| item.message) {
            Some(message) => self.take(message),
            None => Task::none(),
        }
    }

    pub fn items(&self, target: &Target) -> Vec<Item> {
        if let Target::Book(path, is_archived) = target {
            let own = self.project.as_ref().map(|project| &project.folder);
            return of_book(path, *is_archived, own == Some(path));
        }
        let Some(project) = &self.project else {
            return Vec::new();
        };
        match target {
            Target::Chapter(id) => of_chapter(project, *id),
            Target::Point(id) => of_point(project, *id),
            Target::Thought(id) => of_thought(*id),
            Target::Pad(id) => of_pad(project, *id, self.can_send(*id)),
            Target::Text => {
                let mut items = self.known_items(project);
                let mut more = self.of_text(project);
                if !items.is_empty() {
                    more[0].is_apart = true;
                }
                items.extend(more);
                items
            }
            Target::Word(word) => {
                let mut items = spelling::items(word);
                let mut more = self.of_text(project);
                more[0].is_apart = true;
                items.extend(more);
                items
            }
            Target::Field(asked) => self.field_items(asked),
            Target::Checks => self.check_items(),
            Target::Card(name) => {
                vec![item("trash-2", "Delete", Command::RemoveCard(name.clone())).apart()]
            }
            Target::Note(id) => {
                vec![item("trash-2", "Delete", Command::RemoveNote(*id)).apart()]
            }
            Target::Lanes(aim) => crate::lanes::menu::items(project, *aim),
            Target::Add | Target::Book(..) => Vec::new(),
        }
    }

    pub fn open_popup(&mut self, popup: Popup) -> Task<Message> {
        let line = match &popup {
            Popup::New(_) => Some(Line::Title),
            Popup::Seek(_) => Some(Line::Seek),
            Popup::Thought(_) => Some(Line::Thought),
            Popup::Name(..) => Some(Line::Name),
            _ => None,
        };
        (self.popup, self.popup_at) = (Some(popup), self.here);
        self.menu_row = None;
        match line {
            Some(line) => Task::batch([focus(line_id(line)), operation::select_all(line_id(line))]),
            None => Task::none(),
        }
    }

    pub fn type_popup(&mut self, line: Line, text: String) -> Task<Message> {
        match (&mut self.popup, line) {
            (Some(Popup::New(new)), Line::Title) => new.title = text,
            (Some(Popup::New(new)), Line::Genre) => new.genre = text,
            (Some(Popup::Thought(own) | Popup::Name(_, own)), Line::Thought | Line::Name) => {
                *own = text;
            }
            (Some(Popup::Seek(seek)), Line::Seek) => {
                if let Some(project) = &self.project {
                    seek.found = project.book.find(&project.page.pages, &text);
                    seek.found.truncate(MOST_FOUND);
                }
                (seek.words, seek.at, seek.top) = (text, 0, 0);
                let start = operation::AbsoluteOffset { x: 0.0, y: 0.0 };
                return operation::scroll_to(FOUND, start);
            }
            _ => {}
        }
        Task::none()
    }
}

pub fn line_id(line: Line) -> Id {
    Id::from(format!("{line:?}"))
}
