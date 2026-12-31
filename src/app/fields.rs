use crate::spelling::new_text;
use iced::widget::Id;
use iced::widget::text_editor::{Action, Content, Cursor, Edit};
use quill_book::{Book, Card, Field, Note, Part};
use quill_export::Choice;
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    Name,
    Others,
    Card(Field),
    Relation(usize),
    Text,
    When,
    Extra(String),
    Page,
    Idea(Part),
    Point(u32),
    Thought(u32),
    Leaf(Leaf),
    Contact,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Leaf {
    Subtitle,
    Author,
    Series,
    Publisher,
    Year,
    Isbn,
    Copyright,
    Dedication,
    Epigraph,
    About,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Chosen {
    #[default]
    Nothing,
    Card(String),
    Note(u32),
    Point(u32),
}

struct Row {
    content: Content,
    known: String,
    number: u64,
}

#[derive(Default)]
pub struct Fields {
    rows: HashMap<Key, Row>,
}

impl Leaf {
    pub const ALL: [Self; 10] = [
        Self::Subtitle,
        Self::Author,
        Self::Series,
        Self::Publisher,
        Self::Year,
        Self::Isbn,
        Self::Copyright,
        Self::Dedication,
        Self::Epigraph,
        Self::About,
    ];

    fn is_line(self) -> bool {
        !matches!(
            self,
            Self::Copyright | Self::Dedication | Self::Epigraph | Self::About
        )
    }

    fn text(self, book: &mut Book) -> &mut String {
        match self {
            Self::Subtitle => &mut book.subtitle,
            Self::Author => &mut book.author,
            Self::Series => &mut book.matter.series,
            Self::Publisher => &mut book.matter.publisher,
            Self::Year => &mut book.matter.year,
            Self::Isbn => &mut book.matter.isbn,
            Self::Copyright => &mut book.matter.copyright,
            Self::Dedication => &mut book.matter.dedication,
            Self::Epigraph => &mut book.matter.epigraph,
            Self::About => &mut book.matter.about,
        }
    }

    fn known(self, book: &Book) -> &str {
        match self {
            Self::Subtitle => &book.subtitle,
            Self::Author => &book.author,
            Self::Series => &book.matter.series,
            Self::Publisher => &book.matter.publisher,
            Self::Year => &book.matter.year,
            Self::Isbn => &book.matter.isbn,
            Self::Copyright => &book.matter.copyright,
            Self::Dedication => &book.matter.dedication,
            Self::Epigraph => &book.matter.epigraph,
            Self::About => &book.matter.about,
        }
    }
}

impl Key {
    pub fn is_line(&self) -> bool {
        match self {
            Self::Name | Self::Others | Self::When | Self::Point(_) | Self::Thought(_) => true,
            Self::Card(field) => *field == Field::Age,
            Self::Leaf(leaf) => leaf.is_line(),
            _ => false,
        }
    }

    pub fn is_text(&self) -> bool {
        matches!(self, Self::Idea(_) | Self::Point(_) | Self::Thought(_))
    }

    pub fn id(&self) -> Id {
        Id::from(format!("{self:?}"))
    }
}

pub fn card_mut<'a>(book: &'a mut Book, name: &str) -> Option<&'a mut Card> {
    book.stage.cast.iter_mut().find(|card| card.name == name)
}

pub fn card<'a>(book: &'a Book, name: &str) -> Option<&'a Card> {
    book.stage.cast.iter().find(|card| card.name == name)
}

pub fn note(book: &Book, id: u32) -> Option<&Note> {
    book.notes.iter().find(|note| note.id == id)
}

pub fn note_mut(book: &mut Book, id: u32) -> Option<&mut Note> {
    book.notes.iter_mut().find(|note| note.id == id)
}

fn of_card(card: &Card, key: &Key) -> Option<String> {
    Some(match key {
        Key::Name => card.name.clone(),
        Key::Others => card.others.join(", "),
        Key::Card(field) => card.field(*field),
        Key::Relation(place) => card.relations.get(*place)?.text.clone(),
        Key::Page => card.page.clone(),
        _ => return None,
    })
}

fn of_note(note: &Note, key: &Key) -> Option<String> {
    Some(match key {
        Key::Name => note.name.clone(),
        Key::Text => note.text.clone(),
        Key::When => note.when.clone(),
        Key::Extra(name) => {
            let own = note.extra.iter().find(|(known, _)| known == name);
            own.map(|(_, text)| text.clone()).unwrap_or_default()
        }
        Key::Page => note.page.clone(),
        _ => return None,
    })
}

pub fn read(book: &Book, chosen: &Chosen, key: &Key) -> Option<String> {
    match key {
        Key::Idea(part) => Some(book.idea.part(*part).to_owned()),
        Key::Point(id) => book.point(*id).map(|point| point.text.clone()),
        Key::Thought(id) => {
            let thought = book.thoughts.iter().find(|thought| thought.id == *id);
            thought.map(|thought| thought.text.clone())
        }
        Key::Leaf(leaf) => Some(leaf.known(book).to_owned()),
        Key::Contact => Some(Choice::read(&book.export).contact),
        key => match chosen {
            Chosen::Nothing | Chosen::Point(_) => None,
            Chosen::Card(name) => of_card(card(book, name)?, key),
            Chosen::Note(id) => of_note(note(book, *id)?, key),
        },
    }
}

fn into_card(card: &mut Card, key: &Key, text: &str) {
    match key {
        Key::Others => {
            let names = text.split(',').map(str::trim);
            card.others = names
                .filter(|name| !name.is_empty())
                .map(str::to_owned)
                .collect();
        }
        Key::Card(field) => card.set(*field, text),
        Key::Relation(place) => {
            if let Some(relation) = card.relations.get_mut(*place) {
                text.clone_into(&mut relation.text);
                relation.is_found = false;
            }
        }
        Key::Page => text.trim_end().clone_into(&mut card.page),
        _ => {}
    }
    card.is_kept = true;
}

fn into_note(note: &mut Note, key: &Key, text: &str) {
    match key {
        Key::Name => text.trim().clone_into(&mut note.name),
        Key::Text => text.trim_end().clone_into(&mut note.text),
        Key::When => text.trim().clone_into(&mut note.when),
        Key::Extra(name) => {
            let text = text.trim_end();
            match note.extra.iter().position(|(known, _)| known == name) {
                Some(place) if text.is_empty() => drop(note.extra.remove(place)),
                Some(place) => text.clone_into(&mut note.extra[place].1),
                None if text.is_empty() => {}
                None => note.extra.push((name.clone(), text.to_owned())),
            }
        }
        Key::Page => text.trim_end().clone_into(&mut note.page),
        _ => {}
    }
    (note.is_own, note.is_new) = (true, false);
}

pub fn write(book: &mut Book, chosen: &Chosen, key: &Key, text: &str) {
    match key {
        Key::Idea(part) => book.idea.set(*part, text),
        Key::Point(id) => book.set_point(*id, text),
        Key::Thought(id) => book.change_thought(*id, text),
        Key::Leaf(leaf) => text.trim_end().clone_into(leaf.text(book)),
        Key::Contact => {
            let mut choice = Choice::read(&book.export);
            text.trim_end().clone_into(&mut choice.contact);
            choice.write(&mut book.export);
        }
        key => match chosen {
            Chosen::Nothing | Chosen::Point(_) => {}
            Chosen::Card(name) => {
                if let Some(card) = card_mut(book, name) {
                    into_card(card, key, text);
                }
            }
            Chosen::Note(id) => {
                if let Some(note) = note_mut(book, *id) {
                    into_note(note, key, text);
                }
            }
        },
    }
}

fn content_of(text: &str) -> Content {
    Content::with_text(text)
}

fn text_of(content: &Content) -> String {
    let text = content.text();
    text.strip_suffix('\n').map_or(text.clone(), str::to_owned)
}

impl Fields {
    pub fn fill(&mut self, keys: Vec<Key>, book: &Book, chosen: &Chosen) {
        let mut rows = HashMap::with_capacity(keys.len());
        for key in keys {
            let Some(text) = read(book, chosen, &key) else {
                continue;
            };
            let known = self.rows.remove(&key).filter(|row| row.known == text);
            let row = known.unwrap_or_else(|| Row {
                content: content_of(&text),
                known: text,
                number: new_text(),
            });
            rows.insert(key, row);
        }
        self.rows = rows;
    }

    pub fn drop_all(&mut self) {
        self.rows.clear();
    }

    pub fn content(&self, key: &Key) -> Option<&Content> {
        self.rows.get(key).map(|row| &row.content)
    }

    pub fn number(&self, key: &Key) -> u64 {
        self.rows.get(key).map_or(0, |row| row.number)
    }

    pub fn move_to(&mut self, key: &Key, cursor: Cursor) {
        if let Some(row) = self.rows.get_mut(key) {
            row.content.move_to(cursor);
        }
    }

    pub fn text(&self, key: &Key) -> String {
        self.content(key).map(text_of).unwrap_or_default()
    }

    pub fn act(&mut self, key: &Key, action: Action) -> Option<String> {
        let row = self.rows.get_mut(key)?;
        let is_line = key.is_line();
        let action = match action {
            Action::Scroll { .. } | Action::Edit(Edit::Enter) if is_line => return None,
            Action::Edit(Edit::Paste(text)) if is_line && text.contains(['\n', '\r']) => {
                let line: Vec<&str> = text.lines().map(str::trim).collect();
                Action::Edit(Edit::Paste(Arc::new(line.join(" "))))
            }
            action => action,
        };
        let is_edit = action.is_edit();
        row.content.perform(action);
        is_edit.then(|| text_of(&row.content))
    }

    pub fn wrote(&mut self, key: &Key, book: &Book, chosen: &Chosen) {
        if let Some(row) = self.rows.get_mut(key) {
            row.known = read(book, chosen, key).unwrap_or_default();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quill_book::Kind;

    fn typed(fields: &mut Fields, key: &Key, text: &str) -> Option<String> {
        let paste = Action::Edit(Edit::Paste(Arc::new(text.to_owned())));
        fields.act(key, paste)
    }

    #[test]
    fn a_field_keeps_its_cursor_until_the_book_says_something_else() {
        let mut book = quill_book::samples::book();
        let chosen = Chosen::Card("Mara".into());
        let key = Key::Card(Field::Look);
        let mut fields = Fields::default();
        fields.fill(vec![key.clone()], &book, &chosen);
        for part in ["tall ", "\n\n", "grey "] {
            let text = typed(&mut fields, &key, part).unwrap();
            write(&mut book, &chosen, &key, &text);
            fields.wrote(&key, &book, &chosen);
            fields.fill(vec![key.clone()], &book, &chosen);
        }
        let text = fields.text(&key);
        assert!(text.contains("tall \n\ngrey "), "{text:?}");
        card_mut(&mut book, "Mara").unwrap().look = "small".into();
        fields.fill(vec![key.clone()], &book, &chosen);
        assert_eq!(fields.text(&key), "small");
    }

    #[test]
    fn a_line_never_gets_a_second_line() {
        let mut book = quill_book::samples::book();
        let id = book.note(Note::new(Kind::Place, "", ""));
        let chosen = Chosen::Note(id);
        let mut fields = Fields::default();
        let keys = vec![Key::Name, Key::Text, Key::Extra("Who lives there".into())];
        fields.fill(keys.clone(), &book, &chosen);
        assert!(fields.act(&Key::Name, Action::Edit(Edit::Enter)).is_none());
        let text = typed(&mut fields, &Key::Name, "The\nold mill").unwrap();
        write(&mut book, &chosen, &Key::Name, &text);
        let text = typed(&mut fields, &Key::Text, "One.\n\nTwo.").unwrap();
        write(&mut book, &chosen, &Key::Text, &text);
        write(&mut book, &chosen, &keys[2], "Nobody");
        let own = note(&book, id).unwrap();
        assert_eq!(
            (own.name.as_str(), own.text.as_str()),
            ("The old mill", "One.\n\nTwo.")
        );
        assert_eq!(own.extra, [("Who lives there".into(), "Nobody".into())]);
        assert!(own.is_own);
        write(&mut book, &chosen, &keys[2], " ");
        assert!(note(&book, id).unwrap().extra.is_empty());
    }
}
