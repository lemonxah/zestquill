use super::fields::{Chosen, Key};
use super::popup::{Named, New, Popup, SHOWN, Seek, line_id};
use super::project::{Project, Section};
use super::{App, FOUND, Line, Message, PAGE, SIDE_POINT, focus};
use crate::page::Act;
use iced::Task;
use iced::widget::operation;
use quill_book::find::What;
use quill_book::pages::Pick;
use quill_book::{Card, Entry, Kind, Note, Owner, Shift, Stand};
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    Undo,
    Redo,
    Save,
    Quit,
    Italic,
    Bold,
    Scene,
    Zoom(i8),
    Dress,
    ListPanel,
    SidePanel,
    OnlyPage,
    Find,
    NextHit(bool),
    Replace(bool),
    Exact,
    Whole,
    Seek,
    SeekBy(bool),
    Pick(usize),
    Think,
    KeepThought,
    NewBook,
    MakeBook,
    Books,
    OpenOther,
    Open(PathBuf),
    OpenBeside(PathBuf),
    NameBook(PathBuf),
    TakeName,
    Archive(PathBuf, bool),
    Pack(PathBuf),
    Export,
    ShowFolder(PathBuf),
    AskTrash(PathBuf),
    Trash(PathBuf),
    ChooseHome,
    Settings,
    About,
    Versions,
    Restore(usize),
    Outside(bool),
    SeenDamages,
    NewChapter,
    NewAfter(u32),
    NameChapter(u32),
    GoToChapter(u32),
    GoTo(quill_book::pages::Place),
    MoveChapter(u32, bool),
    SplitChapter,
    JoinChapter(u32),
    PlainChapter(u32),
    OutChapter(u32),
    RemoveChapter(u32),
    NewCard,
    TakeCardName,
    RemoveCard(String),
    RemoveRelation(usize),
    NewNote(Kind),
    RemoveNote(u32),
    NewPoint(Option<u32>),
    PointUnder(u32),
    ShiftPoint(u32, Shift),
    StandPoint(u32, Stand),
    FoldPoint(u32),
    LinkPoint(u32, Option<u32>),
    ChapterOf(u32),
    JoinPoint(u32),
    RemovePoint(u32),
    PointCard(u32, String, bool),
    PointLine(u32, u32, bool),
    PlanChapters,
    FollowPlan,
    Knows(u32, String, bool),
    NoteChapter(u32, Option<u32>),
    GoToEntry(Entry),
    Beside(u32, bool),
    ThoughtToPoint(u32),
    ThoughtToCard(u32),
    ThoughtToNote(u32, Kind),
    RemoveThought(u32),
}

const STEP: f32 = 1.1;

fn free_name(project: &Project, first: &str) -> String {
    let is_taken = |name: &str| project.book.stage.cast.iter().any(|card| card.name == name);
    let mut name = first.to_owned();
    let mut count = 2;
    while is_taken(&name) {
        name = format!("{first} {count}");
        count += 1;
    }
    name
}

fn add_card(project: &mut Project, name: &str, who: &str) {
    let name = free_name(project, name);
    let mut card = Card::new(&name, Owner::Shared);
    (card.is_kept, card.is_here) = (true, false);
    card.shade = project.book.stage.free_shade();
    who.clone_into(&mut card.who);
    project.change_things(|book| book.stage.cast.push(card));
    project.show(Section::Characters);
    project.choose(Chosen::Card(name));
}

fn add_note(project: &mut Project, kind: Kind, text: &str) {
    let mut note = Note::new(kind, "", text);
    note.is_own = true;
    let mut id = 0;
    project.change_things(|book| id = book.note(note));
    project.show(Section::of(kind));
    project.choose(Chosen::Note(id));
}

impl App {
    fn zoom(&mut self, by: i8) {
        let size = self.settings.page_size;
        let size = match by {
            0 => 1.0,
            by if by > 0 => size * STEP,
            _ => size / STEP,
        };
        self.settings.page_size = size.clamp(0.6, 3.0);
        self.dress();
    }

    fn pick(&mut self, place: usize) -> Task<Message> {
        let Some(Popup::Seek(seek)) = &self.popup else {
            return Task::none();
        };
        let Some(found) = seek.found.get(place).cloned() else {
            return Task::none();
        };
        self.popup = None;
        self.go_to(found.what)
    }

    pub fn go_to(&mut self, what: What) -> Task<Message> {
        let Some(project) = &mut self.project else {
            return Task::none();
        };
        match what {
            What::Chapter(id) => {
                project.show_book();
                project.go_to_chapter(id);
            }
            What::Text(from, until) => {
                project.show_book();
                project.page.select(from, until);
            }
            What::Card(name) => {
                project.show(Section::Characters);
                self.choose(Chosen::Card(name));
            }
            What::Note(id) => {
                let kind = project.book.notes.iter().find(|note| note.id == id);
                let section = kind.map_or(Section::Notes, |note| Section::of(note.kind));
                project.show(section);
                self.choose(Chosen::Note(id));
            }
            What::Point(id) => {
                project.show(Section::Idea);
                return focus(Key::Point(id).id());
            }
            What::Thought(id) => {
                project.show(Section::Idea);
                return focus(Key::Thought(id).id());
            }
            What::Chat(..) => {}
        }
        focus(PAGE)
    }

    pub fn follow(&mut self, command: Command) -> Task<Message> {
        if !matches!(command, Command::SeekBy(_) | Command::Pick(_)) {
            let is_kept = matches!(
                command,
                Command::MakeBook
                    | Command::TakeName
                    | Command::KeepThought
                    | Command::ChooseHome
                    | Command::Restore(_)
                    | Command::Undo
                    | Command::Redo
                    | Command::Save
            );
            if !is_kept {
                self.popup = None;
            }
        }
        match command {
            Command::Quit => return Task::done(Message::Quit),
            Command::Zoom(by) => self.zoom(by),
            Command::Dress => {
                self.settings.is_manuscript = !self.settings.is_manuscript;
                self.dress();
            }
            Command::ListPanel => {
                self.settings.list.is_open = !self.settings.list.is_open;
                self.is_bare = false;
            }
            Command::SidePanel => {
                self.settings.side.is_open = !self.settings.side.is_open;
                self.is_bare = false;
            }
            Command::OnlyPage => self.is_bare = !self.is_bare && self.project.is_some(),
            Command::Settings => return self.open_popup(Popup::Settings(self.settings.text_size)),
            Command::About => return self.open_popup(Popup::About),
            Command::NewBook => {
                let new = New {
                    author: self.settings.author.clone(),
                    ..New::default()
                };
                return self.open_popup(Popup::New(new));
            }
            Command::Seek if self.project.is_some() => {
                return self.open_popup(Popup::Seek(Seek::default()));
            }
            Command::SeekBy(is_back) => {
                if let Some(Popup::Seek(seek)) = &mut self.popup {
                    let last = seek.found.len().saturating_sub(1);
                    seek.at = if is_back {
                        seek.at.saturating_sub(1)
                    } else {
                        (seek.at + 1).min(last)
                    };
                    seek.top = seek.top.clamp((seek.at + 1).saturating_sub(SHOWN), seek.at);
                    let y = seek.top as f32 * crate::view::found_row(self.style);
                    let to = operation::AbsoluteOffset { x: 0.0, y };
                    return operation::scroll_to(FOUND, to);
                }
            }
            Command::Pick(usize::MAX) => {
                let at = match &self.popup {
                    Some(Popup::Seek(seek)) => seek.at,
                    _ => 0,
                };
                return self.pick(at);
            }
            Command::Pick(place) => return self.pick(place),
            Command::Think if self.project.is_some() => {
                return self.open_popup(Popup::Thought(String::new()));
            }
            Command::Books => self.go_to_section(Section::Books),
            Command::Export => self.go_to_section(Section::Export),
            Command::MakeBook
            | Command::OpenOther
            | Command::Open(_)
            | Command::OpenBeside(_)
            | Command::NameBook(_)
            | Command::TakeName
            | Command::Archive(..)
            | Command::Pack(_)
            | Command::ShowFolder(_)
            | Command::AskTrash(_)
            | Command::Trash(_)
            | Command::ChooseHome => return self.follow_files(command),
            command => return self.follow_book(command),
        }
        Task::none()
    }

    fn follow_book(&mut self, command: Command) -> Task<Message> {
        let Some(project) = &mut self.project else {
            return Task::none();
        };
        match command {
            Command::Undo => {
                project.undo();
                self.partner.undone(project);
            }
            Command::Redo => {
                project.redo();
                self.partner.undone(project);
            }
            Command::Save => project.save(),
            Command::Italic => project.act(Act::Look(Pick::Italic)),
            Command::Bold => project.act(Act::Look(Pick::Bold)),
            Command::Scene => project.act(Act::Scene),
            Command::Find => {
                project.finding.is_open = true;
                let selected = project.page.selected();
                if !selected.is_empty() && !selected.contains('\n') {
                    project.finding.words = selected;
                }
                project.seek();
                let id = line_id(Line::Find);
                return Task::batch([focus(id.clone()), operation::select_all(id)]);
            }
            Command::NextHit(is_back) => {
                project.next_hit(is_back);
                return Task::none();
            }
            Command::Replace(is_all) => {
                project.replace(is_all);
                return Task::none();
            }
            Command::Exact => {
                project.finding.how.is_exact = !project.finding.how.is_exact;
                project.seek();
                return Task::none();
            }
            Command::Whole => {
                project.finding.how.is_whole = !project.finding.how.is_whole;
                project.seek();
                return Task::none();
            }
            Command::KeepThought => return self.keep_thought(),
            Command::Versions => {
                project.ask_versions();
                return self.open_popup(Popup::Versions(None));
            }
            Command::Restore(place) => {
                if let Some(Popup::Versions(Some(versions))) = &self.popup
                    && let Some(version) = versions.get(place)
                {
                    project.restore(version.clone());
                }
                self.popup = None;
            }
            Command::Outside(is_taken) => project.answer_outside(is_taken),
            Command::SeenDamages => project.damages.clear(),
            Command::GoTo(place) => {
                project.show_book();
                project.page.go(place);
            }
            command => return self.follow_things(command),
        }
        focus(PAGE)
    }

    fn keep_thought(&mut self) -> Task<Message> {
        let (Some(project), Some(Popup::Thought(text))) = (&mut self.project, &self.popup) else {
            return Task::none();
        };
        let text = text.trim().to_owned();
        self.popup = None;
        if !text.is_empty() {
            project.change(|book| {
                book.think(&text);
            });
            if project.section != Section::Idea {
                let text = "The idea is kept in the section \u{201c}Idea and storyline\u{201d}.";
                self.tell(text, None);
            }
        }
        focus(PAGE)
    }

    fn follow_things(&mut self, command: Command) -> Task<Message> {
        let Some(project) = &mut self.project else {
            return Task::none();
        };
        match command {
            Command::NewCard => {
                add_card(project, "New character", "");
                self.settings.side.is_open = true;
                let id = line_id(Line::Name);
                return Task::batch([focus(id.clone()), operation::select_all(id)]);
            }
            Command::TakeCardName => project.take_name(),
            Command::RemoveCard(name) => {
                project.remove_card(&name);
                self.tell(format!("{name} was deleted."), Some(Command::Undo));
            }
            Command::RemoveRelation(place) => {
                if let Chosen::Card(name) = project.chosen.clone() {
                    project.change_card(&name, |card| {
                        if place < card.relations.len() {
                            card.relations.remove(place);
                        }
                    });
                }
            }
            Command::NewNote(kind) => {
                add_note(project, kind, "");
                self.settings.side.is_open = true;
                return focus(Key::Name.id());
            }
            Command::RemoveNote(id) => {
                project.change_all(|book| book.drop_note(id));
                self.tell("The page was deleted.", Some(Command::Undo));
            }
            Command::Knows(id, name, is_in) => {
                project.change_note(id, |note| change_list(&mut note.knows, name, is_in));
            }
            Command::NoteChapter(id, chapter) => {
                project.change_note(id, |note| note.chapter = chapter);
            }
            Command::GoToEntry(entry) => {
                return self.go_to(match entry {
                    Entry::Card(name) => What::Card(name),
                    Entry::Note(id) => What::Note(id),
                    Entry::Point(id) => What::Point(id),
                });
            }
            Command::ThoughtToPoint(id) => {
                let mut new = None;
                project.change(|book| {
                    if let Some(thought) = book.drop_thought(id) {
                        new = book.add_point(None, &thought.text);
                    }
                });
                if let Some(new) = new {
                    return focus(Key::Point(new).id());
                }
            }
            Command::ThoughtToCard(id) => {
                if let Some(text) = taken_thought(project, id) {
                    add_card(project, "New character", &text);
                    self.settings.side.is_open = true;
                }
            }
            Command::ThoughtToNote(id, kind) => {
                if let Some(text) = taken_thought(project, id) {
                    add_note(project, kind, &text);
                    self.settings.side.is_open = true;
                    return focus(Key::Name.id());
                }
            }
            Command::RemoveThought(id) => {
                project.change(|book| {
                    book.drop_thought(id);
                });
                self.tell("The idea was deleted.", Some(Command::Undo));
            }
            command => return self.follow_chapters(command),
        }
        Task::none()
    }

    fn follow_chapters(&mut self, command: Command) -> Task<Message> {
        let Some(project) = &mut self.project else {
            return Task::none();
        };
        match command {
            Command::NewChapter => {
                let last = project.book.chapters.last().map(|chapter| chapter.id);
                return new_chapter(project, last);
            }
            Command::NewAfter(id) => return new_chapter(project, Some(id)),
            Command::NameChapter(id) => {
                let title = project.book.chapter(id).map(|own| own.title.clone());
                let title = title.unwrap_or_default();
                return self.open_popup(Popup::Name(Named::Chapter(id), title));
            }
            Command::GoToChapter(id) => {
                project.show_book();
                project.go_to_chapter(id);
            }
            Command::MoveChapter(id, is_down) => {
                project.change(|book| {
                    book.move_chapter(id, is_down);
                });
            }
            Command::SplitChapter => {
                if let Some((id, at)) = project.page.pages.body_at(project.page.at) {
                    let mut new = None;
                    project.change(|book| new = book.split_chapter(id, at));
                    if let Some(new) = new {
                        project.go_to_chapter(new);
                    }
                }
            }
            Command::JoinChapter(id) => {
                project.keep_version("before joining");
                project.change(|book| {
                    book.join_chapter(id);
                });
                self.tell("The chapters were joined.", Some(Command::Undo));
            }
            Command::PlainChapter(id) => project.change(|book| {
                if let Some(chapter) = book.chapter_mut(id) {
                    chapter.is_plain = !chapter.is_plain;
                }
            }),
            Command::OutChapter(id) => project.change(|book| {
                if let Some(chapter) = book.chapter_mut(id) {
                    chapter.is_out = !chapter.is_out;
                }
            }),
            Command::RemoveChapter(id) => {
                let name = project.book.heading(id);
                project.keep_version("before a deletion");
                project.change(|book| {
                    book.remove_chapter(id);
                });
                let text = format!("\u{201c}{name}\u{201d} was deleted.");
                self.tell(text, Some(Command::Undo));
            }
            command => return self.follow_points(command),
        }
        focus(PAGE)
    }

    fn follow_points(&mut self, command: Command) -> Task<Message> {
        let Some(project) = &mut self.project else {
            return Task::none();
        };
        if let Command::ChapterOf(id) = command {
            let new = chapter_of(project, id);
            project.show_book();
            project.go_to_chapter(new);
            return focus(PAGE);
        }
        let is_new = matches!(command, Command::NewPoint(_) | Command::PointUnder(_));
        let to = change_points(project, command);
        match to {
            Some(id) if project.section == Section::Idea => focus(Key::Point(id).id()),
            Some(id) if is_new => {
                self.choose(Chosen::Point(id));
                focus(SIDE_POINT)
            }
            _ => Task::none(),
        }
    }
}

fn chapter_of(project: &mut Project, id: u32) -> u32 {
    let mut new = 0;
    project.change(|book| {
        let title = book.point(id).map(|point| point.text.clone());
        let title = quill_book::words::short(&title.unwrap_or_default(), 60);
        if let Some(last) = book.chapters.last().map(|own| own.id) {
            book.go_to(last);
        }
        new = book.new_chapter(&title);
        if let Some(point) = book.point_mut(id) {
            point.chapter = Some(new);
        }
    });
    new
}

fn change_list<T: PartialEq>(all: &mut Vec<T>, own: T, is_in: bool) {
    all.retain(|known| *known != own);
    if is_in {
        all.push(own);
    }
}

fn taken_thought(project: &mut Project, id: u32) -> Option<String> {
    let mut text = None;
    project.change(|book| text = book.drop_thought(id).map(|thought| thought.text));
    text
}

fn new_chapter(project: &mut Project, after: Option<u32>) -> Task<Message> {
    let mut new = 0;
    project.change(|book| {
        if let Some(after) = after {
            book.go_to(after);
        }
        new = book.new_chapter("");
    });
    project.show_book();
    project.go_to_chapter(new);
    focus(PAGE)
}

fn change_points(project: &mut Project, command: Command) -> Option<u32> {
    let mut to = None;
    match command {
        Command::NewPoint(after) => project.change(|book| to = book.add_point(after, "")),
        Command::PointUnder(id) => project.change(|book| {
            to = book.add_under(id, "");
            if let Some(point) = book.point_mut(id) {
                point.is_folded = false;
            }
        }),
        Command::ShiftPoint(id, shift) => {
            to = Some(id);
            project.change(|book| {
                book.shift_point(id, shift);
            });
        }
        Command::StandPoint(id, stand) => project.change(|book| {
            if let Some(point) = book.point_mut(id) {
                point.stand = stand;
            }
        }),
        Command::FoldPoint(id) => project.set(|book| {
            if let Some(point) = book.point_mut(id) {
                point.is_folded = !point.is_folded;
            }
        }),
        Command::LinkPoint(id, chapter) => project.change(|book| {
            if let Some(point) = book.point_mut(id) {
                point.chapter = chapter;
            }
        }),
        Command::PointCard(id, name, is_in) => project.change(|book| {
            if let Some(point) = book.point_mut(id) {
                change_list(&mut point.cards, name, is_in);
            }
        }),
        Command::PointLine(id, line, is_in) => project.change(|book| {
            if let Some(point) = book.point_mut(id) {
                change_list(&mut point.lines, line, is_in);
            }
        }),
        Command::PlanChapters => project.change(quill_book::Book::plan_chapters),
        Command::FollowPlan => project.change(|book| {
            book.follow_plan();
        }),
        Command::JoinPoint(id) => {
            to = Some(id);
            project.change(|book| {
                book.join_point(id);
            });
        }
        Command::RemovePoint(id) => {
            to = beside(project, id, true);
            project.change(|book| {
                book.remove_point(id);
            });
        }
        Command::Beside(id, is_back) => to = beside(project, id, is_back).or(Some(id)),
        _ => {}
    }
    to
}

fn beside(project: &Project, id: u32, is_back: bool) -> Option<u32> {
    let shown = crate::view::idea::shown_points(&project.book.points);
    let place = shown.iter().position(|row| row.id == id)?;
    let next = if is_back {
        place.checked_sub(1)?
    } else {
        place + 1
    };
    shown.get(next).map(|row| row.id)
}
