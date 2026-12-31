use super::fields::{card_mut, note_mut};
use super::project::Project;
use super::{App, Message};
use crate::kit::Room;
use crate::view::times::is_event;
use quill_book::words::short;
use quill_book::{Book, Kind, Relation, Side};

const LABEL: usize = 36;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Thing {
    Chapter(u32),
    Point(u32),
    Thought(u32),
    Card(String),
    Note(u32),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Goal {
    Chapter(u32),
    Point(u32),
    Outline(u32),
    Card(String),
    Note(u32),
    Kind(Kind, String),
    Outside,
}

fn has_chapter(book: &Book, id: u32) -> bool {
    let mut notes = book.notes.iter();
    notes.any(|note| note.id == id && is_event(note))
}

fn is_line(book: &Book, id: u32) -> bool {
    let mut notes = book.notes.iter();
    notes.any(|note| note.id == id && Kind::LINES.contains(&note.kind))
}

pub fn room(book: &Book, thing: &Thing, goal: &Goal) -> Room {
    match (thing, goal) {
        (Thing::Chapter(one), Goal::Chapter(two)) if one != two => Room::Beside,
        (Thing::Point(one), Goal::Point(two) | Goal::Outline(two)) if one != two => Room::Any,
        (Thing::Point(_) | Thing::Thought(_), Goal::Chapter(_)) => Room::Inside,
        (Thing::Thought(_), Goal::Point(_) | Goal::Outline(_)) => Room::Any,
        (Thing::Chapter(_) | Thing::Card(_), Goal::Point(_) | Goal::Outline(_)) => Room::Inside,
        (Thing::Note(id), Goal::Point(_) | Goal::Outline(_)) if is_line(book, *id) => Room::Inside,
        (Thing::Thought(_), Goal::Card(_) | Goal::Note(_) | Goal::Kind(..)) => Room::Inside,
        (Thing::Card(one), Goal::Card(two)) if one != two => Room::Inside,
        (Thing::Note(id), Goal::Chapter(_) | Goal::Outside) if has_chapter(book, *id) => {
            Room::Inside
        }
        (Thing::Note(one), Goal::Note(two)) if one != two => Room::Beside,
        (Thing::Note(_), Goal::Kind(..)) => Room::Inside,
        _ => Room::Shut,
    }
}

fn add_line(text: &mut String, line: &str) {
    if !text.trim().is_empty() {
        text.push_str("\n\n");
    }
    text.push_str(line);
}

fn add_once<T: PartialEq>(all: &mut Vec<T>, new: T) {
    if !all.contains(&new) {
        all.push(new);
    }
}

fn put_thought(book: &mut Book, id: u32, goal: &Goal, side: Side) {
    let Some(thought) = book.drop_thought(id) else {
        return;
    };
    let text = thought.text;
    match goal {
        Goal::Point(other) | Goal::Outline(other) => {
            let new = if side == Side::Inside {
                book.add_under(*other, &text)
            } else {
                book.add_point(Some(*other), &text)
            };
            if let (Some(new), Side::Before) = (new, side) {
                book.place_point(new, *other, side);
            }
        }
        Goal::Chapter(chapter) => {
            let new = book.add_point(None, &text);
            if let Some(point) = new.and_then(|new| book.point_mut(new)) {
                point.chapter = Some(*chapter);
            }
        }
        Goal::Card(name) => {
            if let Some(card) = card_mut(book, name) {
                add_line(&mut card.page, &text);
                card.is_kept = true;
            }
        }
        Goal::Note(other) => {
            if let Some(note) = note_mut(book, *other) {
                add_line(&mut note.page, &text);
                note.is_own = true;
            }
        }
        Goal::Kind(kind, section) => {
            let mut note = quill_book::Note::new(*kind, "", &text);
            (note.is_own, note.section) = (true, section.clone());
            book.note(note);
        }
        Goal::Outside => {}
    }
}

fn put_in_point(book: &mut Book, thing: &Thing, id: u32) {
    let Some(point) = book.point_mut(id) else {
        return;
    };
    match thing {
        Thing::Chapter(chapter) => point.chapter = Some(*chapter),
        Thing::Card(name) => add_once(&mut point.cards, name.clone()),
        Thing::Note(line) => add_once(&mut point.lines, *line),
        _ => {}
    }
}

fn put(book: &mut Book, thing: &Thing, goal: &Goal, side: Side) {
    let is_after = side == Side::After;
    match (thing, goal) {
        (Thing::Thought(id), goal) => put_thought(book, *id, goal, side),
        (Thing::Chapter(id), Goal::Chapter(other)) => {
            book.place_chapter(*id, *other, is_after);
        }
        (Thing::Point(id), Goal::Point(other) | Goal::Outline(other)) => {
            book.place_point(*id, *other, side);
        }
        (Thing::Point(id), Goal::Chapter(chapter)) => {
            if let Some(point) = book.point_mut(*id) {
                point.chapter = Some(*chapter);
            }
        }
        (Thing::Note(id), Goal::Chapter(_) | Goal::Outside) => {
            if let Some(note) = note_mut(book, *id) {
                note.chapter = match goal {
                    Goal::Chapter(chapter) => Some(*chapter),
                    _ => None,
                };
            }
        }
        (thing, Goal::Point(id) | Goal::Outline(id)) => put_in_point(book, thing, *id),
        (Thing::Card(name), Goal::Card(other)) => {
            if let Some(card) = card_mut(book, other)
                && !card.relations.iter().any(|own| own.to == *name)
            {
                card.relations.push(Relation {
                    to: name.clone(),
                    ..Relation::default()
                });
                card.is_kept = true;
            }
        }
        (Thing::Note(id), Goal::Note(other)) => {
            book.place_note(*id, *other, is_after);
        }
        (Thing::Note(id), Goal::Kind(kind, section)) => {
            if let Some(note) = note_mut(book, *id) {
                (note.kind, note.section) = (*kind, section.clone());
            }
        }
        _ => {}
    }
}

impl Project {
    pub fn put(&mut self, thing: &Thing, goal: &Goal, side: Side) {
        if room(&self.book, thing, goal) == Room::Shut {
            return;
        }
        let is_both = matches!(thing, Thing::Thought(_))
            && matches!(goal, Goal::Card(_) | Goal::Note(_) | Goal::Kind(..));
        let is_thing = matches!(
            (thing, goal),
            (Thing::Card(_), Goal::Card(_))
                | (
                    Thing::Note(_),
                    Goal::Note(_) | Goal::Kind(..) | Goal::Chapter(_) | Goal::Outside
                )
        );
        if is_both {
            self.change_all(|book| put(book, thing, goal, side));
        } else if is_thing {
            self.change_things(|book| put(book, thing, goal, side));
        } else {
            self.change(|book| put(book, thing, goal, side));
        }
    }

    pub fn label(&self, thing: &Thing) -> String {
        let book = &self.book;
        let text = match thing {
            Thing::Chapter(id) => book.heading(*id),
            Thing::Point(id) => {
                let point = book.point(*id);
                point.map(|point| point.text.clone()).unwrap_or_default()
            }
            Thing::Thought(id) => {
                let thought = book.thoughts.iter().find(|own| own.id == *id);
                thought.map(|own| own.text.clone()).unwrap_or_default()
            }
            Thing::Card(name) => name.clone(),
            Thing::Note(id) => {
                let note = book.notes.iter().find(|note| note.id == *id);
                note.map(quill_book::Note::words).unwrap_or_default()
            }
        };
        if text.trim().is_empty() {
            "Without a name".into()
        } else {
            short(&text, LABEL)
        }
    }
}

impl App {
    pub fn room(&self, project: &Project, goal: &Goal) -> Room {
        let lifted = self.lifted.as_ref();
        lifted.map_or(Room::Shut, |thing| room(&project.book, thing, goal))
    }

    pub fn dropped(&mut self, goal: &Goal, side: Side) {
        let Some(thing) = self.lifted.take() else {
            return;
        };
        if let Some(project) = &mut self.project {
            project.put(&thing, goal, side);
        }
    }

    pub fn lifted_label(&self) -> Option<String> {
        let (thing, project) = (self.lifted.as_ref()?, self.project.as_ref()?);
        Some(project.label(thing))
    }
}

pub fn lift(thing: Thing) -> Message {
    Message::Lift(Some(thing))
}
