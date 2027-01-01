use crate::app::carry::{Goal, Thing, lift};
use crate::app::command::Command;
use crate::app::fields::{Chosen, Key};
use crate::app::popup::{Target, line_id};
use crate::app::project::{Project, Section};
use crate::app::{App, LIST, Line, Message};
use crate::kit::{
    Element, Look, SMALL, Style, Way, clipped, ended, ended_small, fade, grab, hinted, input,
    label, land, line, row_button, scroll, small, spot, symbol, symbol_button, text_button,
    wrapped,
};
use crate::look::shade;
use iced::widget::{Column, column, container, row, space, stack, tooltip};
use iced::{Center, Color, Fill, Right};
use quill_book::files::Peek;
use quill_book::words::short;
use quill_book::{Card, Note};

const MORE: f32 = 26.0;

pub fn row_height(style: Style) -> f32 {
    (style.size * 2.3).round()
}

pub fn words(count: usize) -> String {
    let name = if count == 1 { "word" } else { "words" };
    format!("{} {name}", number(count))
}

pub fn number(count: usize) -> String {
    let digits = count.to_string();
    let mut text = String::new();
    for (place, digit) in digits.chars().enumerate() {
        if place > 0 && (digits.len() - place).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

pub fn head<'a>(style: Style, title: &'a str, buttons: Vec<Element<'a>>) -> Element<'a> {
    let title = label(style, title).font(style.strong);
    row![title, space().width(Fill), row(buttons).spacing(2)]
        .align_y(Center)
        .height(40)
        .padding([0, 10])
        .into()
}

pub(crate) fn dots<'a>(target: Target, colour: Color, height: f32) -> Element<'a> {
    let dots = container(symbol("ellipsis", 16.0, colour))
        .center_x(MORE)
        .center_y(height);
    spot(dots, true, move |at| Message::Menu(target.clone(), at))
}

pub(crate) fn with_menu<'a>(
    style: Style,
    content: impl Into<Element<'a>>,
    target: Target,
    is_chosen: bool,
    height: f32,
) -> Element<'a> {
    let more: Element = if is_chosen {
        dots(target.clone(), style.selection_text, height)
    } else {
        space().width(MORE).into()
    };
    let more = container(more).align_x(Right).width(Fill).padding([1, 2]);
    let whole = stack![content.into(), more];
    spot(whole, false, move |at| Message::Menu(target.clone(), at))
}

pub fn face<'a>(style: Style, card: &Card, size: f32) -> Element<'a> {
    let colour = shade(card.shade, style.is_dark);
    let first: String = card.name.chars().next().into_iter().collect();
    let letter = label(style, first.to_uppercase())
        .size(size * 0.5)
        .color(style.background)
        .font(style.strong);
    container(letter)
        .center_x(size)
        .center_y(size)
        .style(move |_| container::Style {
            background: Some(colour.into()),
            border: iced::Border {
                radius: (size / 2.0).into(),
                ..iced::Border::default()
            },
            ..container::Style::default()
        })
        .into()
}

pub(crate) fn two_lines<'a>(
    style: Style,
    first: &str,
    second: &str,
    is_chosen: bool,
) -> Element<'a> {
    let colour = if is_chosen {
        style.selection_text
    } else {
        style.text
    };
    let second = if second.is_empty() {
        " ".into()
    } else {
        short(second, 90)
    };
    let first = ended(style, first, colour);
    let second = ended_small(style, &second, fade(colour, 0.65));
    clipped(column![first, second].spacing(1)).into()
}

impl App {
    pub(super) fn list<'a>(&'a self, project: &'a Project) -> Element<'a> {
        match project.section {
            Section::Chapters => self.chapters(project),
            Section::Pads => self.pads_list(project),
            Section::Idea => self.thoughts(project),
            Section::Characters => self.characters(project),
            Section::Books => self.books_list(),
            Section::Export => self.press_panel(project),
            section => self.notes(project, section),
        }
    }

    pub(super) fn target<'a>(
        &self,
        project: &Project,
        content: impl Into<Element<'a>>,
        way: Way,
        goal: Goal,
    ) -> Element<'a> {
        let room = self.room(project, &goal);
        land(self.style, content, way, room, move |side| {
            Message::Drop(goal.clone(), side)
        })
    }

    pub(super) fn handle<'a>(&self, thing: Thing, height: f32) -> Element<'a> {
        let sign = symbol("grip-vertical", 14.0, fade(self.style.muted, 0.6));
        let handle = container(sign).center_x(18).center_y(height);
        grab(handle, lift(thing))
    }

    fn switch<'a>(&'a self, project: &'a Project) -> Element<'a> {
        let style = self.style;
        let Some(board) = project.section.board() else {
            return space().into();
        };
        let button = |name: &'a str, is_on: bool, message: Message| {
            let look = if is_on { Look::Selected } else { Look::Flat };
            let name = label(style, name).width(Fill).align_x(Center);
            iced::widget::button(name)
                .padding([4, 6])
                .width(Fill)
                .on_press(message)
                .style(move |_, status| crate::kit::button_style(style, look, status))
        };
        row![
            button("Text", !project.has_board, Message::Board(false)),
            button(board.name(), project.has_board, Message::Board(true)),
        ]
        .spacing(4)
        .padding([0, 8])
        .into()
    }

    pub(crate) fn filter<'a>(&'a self, project: &'a Project) -> Element<'a> {
        let field = input(
            self.style,
            line_id(Line::Filter),
            "Show only \u{2026}",
            &project.filter,
            |text| Message::Type(Line::Filter, text),
        );
        container(field.padding([4, 8])).padding([0, 8]).into()
    }

    fn head_button<'a>(&self, name: &str, hint: &'a str, command: Command) -> Element<'a> {
        symbol_button(self.style, name, hint, false, Some(Message::Do(command)))
    }

    fn chapters<'a>(&'a self, project: &'a Project) -> Element<'a> {
        let style = self.style;
        let here = project.chapter_here();
        let height = row_height(style);
        let numbers = project.book.numbers();
        let rows = project.book.chapters.iter().zip(numbers);
        let rows = rows.map(|(chapter, count)| {
            let is_here = Some(chapter.id) == here;
            let colour = match (is_here, chapter.is_out) {
                (true, _) => style.selection_text,
                (false, true) => fade(style.text, 0.5),
                (false, false) => style.text,
            };
            let count = count.map(|count| count.to_string()).unwrap_or_default();
            let words = number(project.words_in(chapter.id));
            let faint = |text: String, amount: f32| {
                label(style, text)
                    .size(style.size * SMALL)
                    .color(fade(colour, amount))
            };
            let title = ended(style, &project.book.heading(chapter.id), colour);
            let content = row![
                container(faint(count, 0.7)).width(26).align_x(Right),
                title,
                faint(words, 0.6),
                space().width(MORE - 6.0),
            ]
            .spacing(8)
            .align_y(Center)
            .height(Fill);
            let go = Message::Do(Command::GoToChapter(chapter.id));
            let button = row_button(style, content, is_here, go)
                .padding([0, 6])
                .height(height);
            let target = Target::Chapter(chapter.id);
            let row = with_menu(style, button, target, is_here, height - 2.0);
            let row = grab(row, lift(Thing::Chapter(chapter.id)));
            self.target(project, row, Way::Down, Goal::Chapter(chapter.id))
        });
        let list = scroll(style, column(rows).padding([0, 6]))
            .id(LIST)
            .on_scroll(|seen| Message::ListAt(seen.absolute_offset().y, seen.bounds().height))
            .height(Fill);
        let split = "Split the chapter at the cursor";
        let new = "New chapter at the end (Ctrl+Shift+N)";
        let buttons = vec![
            self.head_button("split", split, Command::SplitChapter),
            self.head_button("plus", new, Command::NewChapter),
        ];
        column![
            head(style, "Chapters", buttons),
            self.switch(project),
            space().height(8),
            list
        ]
        .into()
    }

    fn characters<'a>(&'a self, project: &'a Project) -> Element<'a> {
        let style = self.style;
        let all = &project.book.stage.cast;
        let is_wanted = |card: &&Card| project.is_wanted(&[&card.name, &card.who]);
        let mut cards: Vec<&Card> = all.iter().filter(is_wanted).collect();
        cards.sort_by_key(|card| card.name.to_lowercase());
        let rows = cards.iter().map(|card| {
            let chosen = Chosen::Card(card.name.clone());
            let is_chosen = project.chosen == chosen;
            let names = two_lines(style, &card.name, &card.who, is_chosen);
            let content = row![face(style, card, 30.0), names]
                .spacing(10)
                .align_y(Center);
            let button = row_button(style, content, is_chosen, Message::Choose(chosen));
            let name = card.name.clone();
            let row = with_menu(style, button, Target::Card(name.clone()), is_chosen, 28.0);
            let row = grab(row, lift(Thing::Card(name.clone())));
            self.target(project, row, Way::Down, Goal::Card(name))
        });
        let rows: Vec<Element> = rows.collect();
        let empty = "Characters come here: names, looks, wishes, secrets, relations.";
        let list: Element = if all.is_empty() {
            container(wrapped(style, empty).color(style.muted))
                .padding([4, 14])
                .into()
        } else {
            Column::with_children(rows)
                .spacing(1)
                .padding([0, 6])
                .into()
        };
        let new = self.head_button("plus", "New character", Command::NewCard);
        column![
            head(style, "Characters", vec![self.lore_button(), new]),
            self.switch(project),
            space().height(6),
            self.filter(project),
            space().height(6),
            scroll(style, list).height(Fill)
        ]
        .into()
    }

    fn group_head<'a>(&self, title: &'a str, hint: &'a str, command: Command) -> Element<'a> {
        let style = self.style;
        let title = small(style, title).font(style.strong);
        let new = self.head_button("plus", hint, command);
        row![title, space().width(Fill), new]
            .align_y(Center)
            .padding([0, 8])
            .into()
    }

    fn notes<'a>(&'a self, project: &'a Project, section: Section) -> Element<'a> {
        let style = self.style;
        let mut parts = column![].padding([4, 6]);
        for kind in section.kinds() {
            let kind = *kind;
            let own = project.book.notes.iter();
            let own = own.filter(|note| note.kind == kind && note.over.is_none());
            let own = own.filter(|note| project.is_wanted(&[&note.name, &note.text]));
            let title = self.group_head(kind.name(), "New page", Command::NewNote(kind));
            let goal = Goal::Kind(kind, String::new());
            parts = parts.push(self.target(project, title, Way::Down, goal));
            for note in own {
                parts = parts.push(self.note_row(project, note));
            }
            parts = parts.push(space().height(10));
        }
        if section == Section::Notes {
            let hint = "Keep an idea (Ctrl+I)";
            parts = parts
                .push(self.group_head("Ideas", hint, Command::Think))
                .push(self.thought_rows(project));
        }
        let has_lore = matches!(section, Section::World | Section::Events | Section::Lines);
        let buttons = has_lore.then(|| self.lore_button());
        let mut top = column![head(style, section.name(), buttons.into_iter().collect())];
        if section.board().is_some() {
            top = top.push(self.switch(project)).push(space().height(6));
        }
        top.push(self.filter(project))
            .push(scroll(style, parts).height(Fill))
            .into()
    }

    fn note_row<'a>(&'a self, project: &'a Project, note: &'a Note) -> Element<'a> {
        let style = self.style;
        let chosen = Chosen::Note(note.id);
        let is_chosen = project.chosen == chosen;
        let (first, second) = match (note.name.as_str(), note.text.as_str()) {
            ("", "") => ("Without a name".into(), ""),
            ("", text) => (short(text, 60), ""),
            (name, text) => (name.to_owned(), text),
        };
        let content = two_lines(style, &first, second, is_chosen);
        let button = row_button(style, content, is_chosen, Message::Choose(chosen));
        let row = with_menu(style, button, Target::Note(note.id), is_chosen, 28.0);
        let row = grab(row, lift(Thing::Note(note.id)));
        self.target(project, row, Way::Down, Goal::Note(note.id))
    }

    fn thought_rows<'a>(&'a self, project: &'a Project) -> Element<'a> {
        let style = self.style;
        let rows = project.book.thoughts.iter().map(|thought| {
            let field = self.line_field(project, Key::Thought(thought.id), "");
            let more = dots(Target::Thought(thought.id), style.muted, 28.0);
            let handle = self.handle(Thing::Thought(thought.id), 28.0);
            row![handle, field, more].align_y(Center).into()
        });
        column(rows).spacing(2).padding([0, 2]).into()
    }

    fn thoughts<'a>(&'a self, project: &'a Project) -> Element<'a> {
        let style = self.style;
        let new = self.head_button("plus", "Keep an idea (Ctrl+I)", Command::Think);
        let hint = "Loose ideas, one line each. They can be dragged to a point of the storyline. \
                    The button beside an idea makes a point, a character or a page of it.";
        let hint = wrapped(style, hint)
            .color(style.muted)
            .size(style.size * SMALL);
        let rows = scroll(style, self.thought_rows(project)).height(Fill);
        column![
            head(style, "Ideas", vec![self.lore_button(), new]),
            container(hint).padding([0, 14]),
            space().height(8),
            rows
        ]
        .into()
    }

    fn book_row<'a>(&'a self, book: &'a Peek) -> Element<'a> {
        let style = self.style;
        let own = self.project.as_ref().map(|project| &project.folder);
        let is_open = own == Some(&book.folder);
        let colour = if is_open {
            style.selection_text
        } else {
            style.text
        };
        let faint = |text: String| {
            label(style, text)
                .size(style.size * SMALL)
                .color(fade(colour, 0.65))
        };
        let first = row![
            ended(style, &book.title, colour),
            faint(crate::shelf::when(book.changed, self.now, self.offset)),
            space().width(MORE - 8.0),
        ]
        .spacing(8)
        .align_y(Center);
        let last = if book.last.is_empty() {
            words(book.words)
        } else {
            short(&book.last, 120)
        };
        let last = ended_small(style, &last, fade(colour, 0.65));
        let content = column![first, last].spacing(2);
        let open = Message::Do(Command::Open(book.folder.clone()));
        let button = row_button(style, content, is_open, open);
        let target = Target::Book(book.folder.clone(), book.is_archived);
        let more = container(dots(target.clone(), colour, 28.0))
            .align_x(Right)
            .width(Fill)
            .padding([1, 2]);
        spot(stack![button, more], false, move |at| {
            Message::Menu(target.clone(), at)
        })
    }

    pub(super) fn book_rows(&self) -> Element<'_> {
        let style = self.style;
        let of = |is_archived: bool| {
            let books = self.shelf.books.iter();
            books.filter(move |book| book.is_archived == is_archived)
        };
        let mut rows = column(of(false).map(|book| self.book_row(book))).spacing(1);
        if of(true).next().is_some() {
            let title = container(small(style, "Archive")).padding([8, 8]);
            rows = rows
                .push(title)
                .extend(of(true).map(|book| self.book_row(book)));
        }
        rows.padding([0, 6]).into()
    }

    fn books_list(&self) -> Element<'_> {
        let style = self.style;
        let open = "Open a book from another folder";
        let buttons = vec![
            self.head_button("folder-open", open, Command::OpenOther),
            self.head_button("file-plus", "New book from a lore text", Command::LoreBook),
            self.head_button("plus", "New book (Ctrl+N)", Command::NewBook),
        ];
        let old = Some(Message::Do(Command::Versions));
        let old = text_button(style, "Earlier versions of this book", Look::Flat, old).width(Fill);
        let hint = "One version of every day is kept, and one before each larger deletion";
        column![
            head(style, "Books", buttons),
            scroll(style, self.book_rows()).height(Fill),
            line(style),
            container(hinted(style, old, hint, tooltip::Position::Top)).padding(6),
        ]
        .into()
    }
}

#[cfg(test)]
mod tests {
    use super::{number, words};

    #[test]
    fn numbers_are_grouped() {
        let all = [0, 12, 999, 1000, 102_345, 1_234_567].map(number);
        assert_eq!(all, ["0", "12", "999", "1,000", "102,345", "1,234,567"]);
        assert_eq!(
            [0, 1, 2000].map(words),
            ["0 words", "1 word", "2,000 words"]
        );
    }
}
