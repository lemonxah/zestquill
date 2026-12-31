use super::{Act, word_items};
use crate::app::command::Command;
use crate::app::fields::{Key, Leaf};
use crate::app::popup::{Item, Popup, Target};
use crate::app::{App, Message, focus};
use crate::kit::Element;
use crate::kit::wrap::{Care, Heard, Hearing, wrap};
use crate::play::{self, DRAFT, EDITED, Field, Tab, start_id};
use iced::advanced::mouse::{self, Button};
use iced::advanced::text::highlighter::{Format, Highlighter, PlainText};
use iced::widget::Id;
use iced::widget::text_editor::{Action, Content, Cursor, Edit, Position, TextEditor};
use iced::{Color, Event, Font, Point, Task, Theme, Vector};
use quill_book::Field as Part;
use quill_spell::{Speller, trace, word_at};
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::vec::IntoIter;

static LAST: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Where {
    Field(Key),
    Draft(Tab),
    Turn(Tab),
    Start(usize),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asked {
    pub place: Where,
    line: usize,
    range: Range<usize>,
    text: String,
    trace: String,
    likes: Vec<String>,
    is_known: bool,
}

#[derive(Clone)]
pub struct Marks {
    speller: Option<Rc<Speller>>,
    colour: Color,
    typed: Option<Position>,
    text: u64,
}

pub struct Marker {
    marks: Marks,
    line: usize,
}

struct Asks {
    place: Where,
    inset: Vector,
}

pub fn new_text() -> u64 {
    LAST.fetch_add(1, Ordering::Relaxed)
}

fn is_same(left: Option<&Rc<Speller>>, right: Option<&Rc<Speller>>) -> bool {
    match (left, right) {
        (Some(left), Some(right)) => Rc::ptr_eq(left, right),
        (None, None) => true,
        _ => false,
    }
}

impl Marks {
    fn differs_only_in_typing(&self, other: &Self) -> bool {
        is_same(self.speller.as_ref(), other.speller.as_ref())
            && self.colour == other.colour
            && self.text == other.text
    }
}

impl PartialEq for Marks {
    fn eq(&self, other: &Self) -> bool {
        self.typed == other.typed && self.differs_only_in_typing(other)
    }
}

impl Highlighter for Marker {
    type Settings = Marks;
    type Highlight = Color;
    type Iterator<'a> = IntoIter<(Range<usize>, Color)>;

    fn new(marks: &Marks) -> Self {
        Self {
            marks: marks.clone(),
            line: 0,
        }
    }

    fn update(&mut self, marks: &Marks) {
        let lines = [self.marks.typed, marks.typed].map(|typed| typed.map(|own| own.line));
        let first = lines.into_iter().flatten().min();
        let is_typing = self.marks.differs_only_in_typing(marks);
        self.change_line(first.filter(|_| is_typing).unwrap_or(0));
        self.marks = marks.clone();
    }

    fn change_line(&mut self, line: usize) {
        self.line = self.line.min(line.saturating_sub(1));
    }

    fn highlight_line(&mut self, text: &str) -> Self::Iterator<'_> {
        let typed = self.marks.typed.filter(|own| own.line == self.line);
        self.line += 1;
        let Some(speller) = &self.marks.speller else {
            return Vec::new().into_iter();
        };
        let is_typed = |range: &Range<usize>| {
            typed.is_some_and(|own| range.start <= own.column && own.column <= range.end)
        };
        let mut wrong = speller.wrong(text);
        wrong.retain(|range| !is_typed(range));
        let marked = wrong.into_iter().map(|range| (range, self.marks.colour));
        marked.collect::<Vec<_>>().into_iter()
    }

    fn current_line(&self) -> usize {
        self.line
    }
}

impl Care<Message> for Asks {
    type State = ();

    fn hear(&self, (): &mut (), heard: Heard<'_, '_, Message>) -> Hearing {
        let right = Event::Mouse(mouse::Event::ButtonPressed(Button::Right));
        let inside = heard.cursor.position_in(heard.bounds);
        let at = heard.cursor.position();
        let (Some(inside), Some(at), true) = (inside, at, *heard.event == right) else {
            return Hearing::Pass;
        };
        let message = Message::Word(self.place.clone(), inside - self.inset, at);
        heard.shell.publish(message);
        heard.shell.capture_event();
        Hearing::Keep
    }
}

pub fn asks<'a>(
    editor: impl Into<Element<'a>>,
    place: Where,
    [high, wide]: [u16; 2],
) -> Element<'a> {
    let inset = Vector::new(wide.into(), high.into());
    wrap(editor, Asks { place, inset })
}

fn is_typing(action: &Action) -> bool {
    match action {
        Action::Edit(Edit::Insert(letter)) => !letter.is_whitespace(),
        Action::Edit(edit) => matches!(edit, Edit::Backspace | Edit::Delete),
        _ => false,
    }
}

impl Where {
    pub fn id(&self) -> Id {
        match self {
            Self::Field(key) => key.id(),
            Self::Draft(tab) => tab.id(DRAFT),
            Self::Turn(tab) => tab.id(EDITED),
            Self::Start(number) => start_id(*number),
        }
    }

    fn is_checked(&self) -> bool {
        !matches!(
            self,
            Self::Field(
                Key::Name
                    | Key::Others
                    | Key::Contact
                    | Key::Card(Part::Age)
                    | Key::Leaf(Leaf::Author | Leaf::Publisher | Leaf::Year | Leaf::Isbn)
            )
        )
    }

    fn row(&self) -> Option<Target> {
        match self {
            Self::Field(Key::Point(id)) => Some(Target::Point(*id)),
            Self::Field(Key::Thought(id)) => Some(Target::Thought(*id)),
            _ => None,
        }
    }

    fn does(&self, action: Action) -> Message {
        match self {
            Self::Field(key) => Message::Field(key.clone(), action),
            Self::Draft(_) => Message::Play(play::Message::Draft(action)),
            Self::Turn(_) => Message::Play(play::Message::Edited(action)),
            Self::Start(number) => Message::Play(play::Message::Start(*number, action)),
        }
    }
}

impl App {
    fn field_of(&self, place: &Where) -> Option<&Field> {
        let seat = self.partner.seat.as_ref()?;
        match place {
            Where::Field(_) => None,
            Where::Draft(tab) => Some(&seat.slate(*tab).draft),
            Where::Turn(tab) => seat.slate(*tab).edited.as_ref().map(|own| &own.1),
            Where::Start(number) => seat.start.get(*number),
        }
    }

    fn content_in(&self, place: &Where) -> Option<&Content> {
        match place {
            Where::Field(key) => self.project.as_ref()?.fields.content(key),
            place => self.field_of(place).map(Field::content),
        }
    }

    fn move_in(&mut self, place: &Where, cursor: Cursor) {
        if let Where::Field(key) = place {
            if let Some(project) = &mut self.project {
                project.fields.move_to(key, cursor);
            }
            return;
        }
        let Some(seat) = &mut self.partner.seat else {
            return;
        };
        let field = match place {
            Where::Field(_) => None,
            Where::Draft(tab) => Some(&mut seat.slate_mut(*tab).draft),
            Where::Turn(tab) => seat.slate_mut(*tab).edited.as_mut().map(|own| &mut own.1),
            Where::Start(number) => seat.start.get_mut(*number),
        };
        if let Some(field) = field {
            field.move_to(cursor);
        }
    }

    pub(crate) fn note_typing(&mut self, message: &Message) {
        let tab = self.tab_in(self.here);
        let (place, action) = match message {
            Message::Field(key, action) => (Where::Field(key.clone()), action),
            Message::PointAct(id, action) => (Where::Field(Key::Point(*id)), action),
            Message::Play(play::Message::Draft(action)) => (Where::Draft(tab), action),
            Message::Play(play::Message::Edited(action)) => (Where::Turn(tab), action),
            Message::Play(play::Message::Start(number, action)) => (Where::Start(*number), action),
            Message::Nothing
            | Message::In(..)
            | Message::Heard(..)
            | Message::Tick(_)
            | Message::News(..)
            | Message::ListAt(..)
            | Message::Export(..)
            | Message::Play(play::Message::Ring | play::Message::At(..) | play::Message::Arrived) =>
            {
                return;
            }
            _ => {
                self.typed = None;
                return;
            }
        };
        self.typed = is_typing(action).then_some(place);
    }

    fn marks(&self, place: &Where, text: u64) -> Marks {
        let cursor = self.content_in(place).map(Content::cursor);
        let cursor = cursor.filter(|own| own.selection.is_none());
        let is_typed = self.typed.as_ref() == Some(place);
        let speller = self.words.speller.clone();
        Marks {
            speller: speller.filter(|_| place.is_checked()),
            colour: self.style.danger,
            typed: cursor.filter(|_| is_typed).map(|own| own.position),
            text,
        }
    }

    pub(crate) fn marked<'a>(
        &self,
        editor: TextEditor<'a, PlainText, Message>,
        place: &Where,
    ) -> TextEditor<'a, Marker, Message> {
        let text = match place {
            Where::Field(key) => self.project.as_ref().map(|own| own.fields.number(key)),
            place => self.field_of(place).map(Field::number),
        };
        let marks = self.marks(place, text.unwrap_or_default());
        editor.highlight_with::<Marker>(marks, |colour: &Color, _: &Theme| Format::<Font> {
            color: Some(*colour),
            font: None,
        })
    }

    fn wrong_in(&self, place: &Where) -> Option<Range<usize>> {
        let (line, column) = self.cursor_in(place)?;
        let wrong = self.words.speller.as_ref()?.wrong(&line);
        let is_here = |own: &Range<usize>| own.start <= column && column <= own.end;
        wrong.into_iter().find(is_here)
    }

    fn cursor_in(&self, place: &Where) -> Option<(String, usize)> {
        let content = self.content_in(place)?;
        let Position { line, column } = content.cursor().position;
        Some((content.line(line)?.text.into_owned(), column))
    }

    fn asked_in(&self, place: &Where) -> Option<Asked> {
        let (line, column) = self.cursor_in(place)?;
        let wrong = self.wrong_in(place);
        let is_known = wrong.is_none();
        let range = wrong.or_else(|| word_at(&line, column))?;
        let text = line.get(range.clone())?.to_owned();
        let speller = self.words.speller.as_ref().filter(|_| !is_known);
        let asked = Asked {
            likes: speller.map(|own| own.likes(&text)).unwrap_or_default(),
            trace: trace(&line, &range),
            line: self.content_in(place)?.cursor().position.line,
            place: place.clone(),
            is_known,
            range,
            text,
        };
        let has_items = !is_known || !self.asked_items(&asked).is_empty();
        has_items.then_some(asked)
    }

    fn asked_items(&self, asked: &Asked) -> Vec<Item> {
        let place = &asked.place;
        let does = |act| Command::Spell(Act::In(place.clone(), Box::new(act)));
        if asked.is_known {
            return self.own_items(&asked.text, &asked.trace, does);
        }
        let put = |like: &str| Act::Swap(asked.clone(), like.to_owned());
        word_items(&asked.text, &asked.trace, &asked.likes, put, does)
    }

    pub(crate) fn field_items(&self, asked: &Asked) -> Vec<Item> {
        let mut items = self.asked_items(asked);
        let row = asked.place.row().map(|target| self.items(&target));
        let mut row = row.unwrap_or_default();
        if let Some(first) = row.first_mut() {
            first.is_apart = true;
        }
        items.extend(row);
        items
    }

    pub(crate) fn ask_word(&mut self, place: Where, inside: Point, at: Point) -> Task<Message> {
        let mut asked = None;
        if place.is_checked() && self.has_spelling() {
            let old = self.content_in(&place).map(Content::cursor);
            let _ = self.take(place.does(Action::Click(inside)));
            asked = self.asked_in(&place);
            if let Some(old) = old.filter(|_| asked.is_none()) {
                self.move_in(&place, old);
            }
        }
        let target = asked.map(Target::Field).or_else(|| place.row());
        match target {
            Some(target) => self.open_popup(Popup::Menu(target, at)),
            None => Task::none(),
        }
    }

    fn swap(&mut self, asked: &Asked, text: &str) -> Task<Message> {
        let Asked { place, range, .. } = asked;
        let content = self.content_in(place);
        let now = content.and_then(|own| Some(own.line(asked.line)?.text.into_owned()));
        let is_there = now.is_some_and(|line| line.get(range.clone()) == Some(&asked.text));
        if !is_there {
            return Task::none();
        }
        if let Some(project) = &mut self.project {
            project.steps.rest();
        }
        let at = |column| Position {
            line: asked.line,
            column,
        };
        let word = Cursor {
            position: at(range.end),
            selection: Some(at(range.start)),
        };
        self.move_in(place, word);
        let paste = Edit::Paste(Arc::new(text.to_owned()));
        self.take(place.does(Action::Edit(paste)))
    }

    pub(super) fn spell_in(&mut self, place: &Where, act: Act) -> Task<Message> {
        let task = match act {
            Act::Swap(asked, text) => self.swap(&asked, &text),
            act => {
                self.spell(act);
                Task::none()
            }
        };
        Task::batch([task, focus(place.id())])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quill_spell::Kind;

    fn marks(typed: Option<(usize, usize)>) -> Marks {
        Marks {
            speller: Some(Rc::new(Speller::new(Kind::British))),
            colour: Color::BLACK,
            typed: typed.map(|(line, column)| Position { line, column }),
            text: 1,
        }
    }

    fn marked(marker: &mut Marker, lines: &[&str]) -> Vec<(usize, Range<usize>)> {
        let mut found = Vec::new();
        let first = marker.current_line();
        for (line, text) in lines.iter().enumerate().skip(first) {
            let own = marker.highlight_line(text);
            found.extend(own.map(|(range, _)| (line, range)));
        }
        found
    }

    #[test]
    fn every_line_is_marked_once_and_again_after_a_change() {
        let lines = ["teh rain", "it rains", "all dya"];
        let own = marks(None);
        let mut marker = Marker::new(&own);
        assert_eq!(marked(&mut marker, &lines), [(0, 0..3), (2, 4..7)]);
        assert!(marked(&mut marker, &lines).is_empty());
        marker.change_line(2);
        assert_eq!(marker.current_line(), 1);
        assert_eq!(marked(&mut marker, &lines), [(2, 4..7)]);
        let typed = Marks {
            typed: Some(Position { line: 2, column: 7 }),
            ..own.clone()
        };
        marker.update(&typed);
        assert_eq!(marker.current_line(), 1);
        assert!(marked(&mut marker, &lines).is_empty());
        marker.update(&own);
        assert_eq!(marked(&mut marker, &lines), [(2, 4..7)]);
        let other = Marks { text: 2, ..own };
        marker.update(&other);
        assert_eq!(marker.current_line(), 0);
        marker.update(&Marks {
            speller: None,
            ..other
        });
        assert!(marked(&mut marker, &lines).is_empty());
    }

    #[test]
    fn a_long_card_is_checked_quickly() {
        let line = "She wrote it herself, eleven years ago, and teh inn knows. ".repeat(20);
        let lines = vec![line.as_str(); 30];
        let mut marker = Marker::new(&marks(None));
        let start = std::time::Instant::now();
        assert_eq!(marked(&mut marker, &lines).len(), 600);
        let spent = start.elapsed();
        println!("6600 words: {spent:?}");
        assert!(spent.as_millis() < 60, "{spent:?}");
    }
}
