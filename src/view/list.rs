use crate::app::command::Command;
use crate::app::fields::{Chosen, Key};
use crate::app::popup::Target;
use crate::app::project::{Project, Section};
use crate::app::{App, LIST, Message};
use crate::kit::{
    Element, Look, SMALL, Style, clipped, fade, hinted, label, line, row_button, scroll, small,
    spot, symbol, symbol_button, text_button, wrapped,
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

fn head<'a>(style: Style, title: &'a str, buttons: Vec<Element<'a>>) -> Element<'a> {
    let title = label(style, title).font(style.strong);
    row![title, space().width(Fill), row(buttons).spacing(2)]
        .align_y(Center)
        .height(40)
        .padding([0, 10])
        .into()
}

fn dots<'a>(target: Target, colour: Color, height: f32) -> Element<'a> {
    let dots = container(symbol("ellipsis", 16.0, colour))
        .center_x(MORE)
        .center_y(height);
    spot(dots, true, move |at| Message::Menu(target.clone(), at))
}

fn with_menu<'a>(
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

fn two_lines<'a>(style: Style, first: &str, second: &str, is_chosen: bool) -> Element<'a> {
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
    let first = label(style, first.to_owned()).color(colour);
    let second = label(style, second)
        .size(style.size * SMALL)
        .color(fade(colour, 0.65));
    clipped(column![first, second].spacing(1)).into()
}

impl App {
    pub(super) fn list<'a>(&'a self, project: &'a Project) -> Element<'a> {
        match project.section {
            Section::Chapters => self.chapters(project),
            Section::Idea => self.thoughts(project),
            Section::Characters => self.characters(project),
            Section::Books => self.books_list(),
            section => self.notes(project, section),
        }
    }

    fn head_button<'a>(&self, name: &str, hint: &'a str, command: Command) -> Element<'a> {
        symbol_button(self.style, name, hint, false, Some(Message::Do(command)))
    }

    fn chapters<'a>(&'a self, project: &'a Project) -> Element<'a> {
        let style = self.style;
        let here = project.chapter_here();
        let height = row_height(style);
        let rows = project.book.chapters.iter().map(|chapter| {
            let is_here = Some(chapter.id) == here;
            let colour = match (is_here, chapter.is_out) {
                (true, _) => style.selection_text,
                (false, true) => fade(style.text, 0.5),
                (false, false) => style.text,
            };
            let count = project.book.number(chapter.id);
            let count = count.map(|count| count.to_string()).unwrap_or_default();
            let words = number(project.words_in(chapter.id));
            let faint = |text: String, amount: f32| {
                label(style, text)
                    .size(style.size * SMALL)
                    .color(fade(colour, amount))
            };
            let title = label(style, project.book.heading(chapter.id)).color(colour);
            let content = row![
                container(faint(count, 0.7)).width(26).align_x(Right),
                clipped(title),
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
            with_menu(
                style,
                button,
                Target::Chapter(chapter.id),
                is_here,
                height - 2.0,
            )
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
        column![head(style, "Chapters", buttons), list].into()
    }

    fn characters<'a>(&'a self, project: &'a Project) -> Element<'a> {
        let style = self.style;
        let mut cards: Vec<&Card> = project.book.stage.cast.iter().collect();
        cards.sort_by_key(|card| card.name.to_lowercase());
        let rows = cards.iter().map(|card| {
            let chosen = Chosen::Card(card.name.clone());
            let is_chosen = project.chosen == chosen;
            let names = two_lines(style, &card.name, &card.who, is_chosen);
            let content = row![face(style, card, 30.0), names]
                .spacing(10)
                .align_y(Center);
            let button = row_button(style, content, is_chosen, Message::Choose(chosen));
            with_menu(
                style,
                button,
                Target::Card(card.name.clone()),
                is_chosen,
                28.0,
            )
        });
        let rows: Vec<Element> = rows.collect();
        let empty = "Characters come here: names, looks, wishes, secrets, relations.";
        let list: Element = if rows.is_empty() {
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
            head(style, "Characters", vec![new]),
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
            parts = parts.push(self.group_head(kind.name(), "New page", Command::NewNote(kind)));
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
        let title = head(style, section.name(), Vec::new());
        column![title, scroll(style, parts).height(Fill)].into()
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
        with_menu(style, button, Target::Note(note.id), is_chosen, 28.0)
    }

    fn thought_rows<'a>(&'a self, project: &'a Project) -> Element<'a> {
        let style = self.style;
        let rows = project.book.thoughts.iter().map(|thought| {
            let field = self.line_field(project, Key::Thought(thought.id), "");
            let more = dots(Target::Thought(thought.id), style.muted, 28.0);
            row![field, more].align_y(Center).into()
        });
        column(rows).spacing(2).padding([0, 6]).into()
    }

    fn thoughts<'a>(&'a self, project: &'a Project) -> Element<'a> {
        let style = self.style;
        let new = self.head_button("plus", "Keep an idea (Ctrl+I)", Command::Think);
        let hint = "Loose ideas, one line each. The button beside an idea puts it into the \
                    storyline, makes a character of it or a page of the world.";
        let hint = wrapped(style, hint)
            .color(style.muted)
            .size(style.size * SMALL);
        let rows = scroll(style, self.thought_rows(project)).height(Fill);
        column![
            head(style, "Ideas", vec![new]),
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
            clipped(label(style, book.title.as_str()).color(colour)),
            faint(crate::shelf::when(book.changed, self.now, self.offset)),
            space().width(MORE - 8.0),
        ]
        .spacing(8)
        .align_y(Center);
        let last = if book.last.is_empty() {
            format!("{} words", number(book.words))
        } else {
            short(&book.last, 120)
        };
        let content = column![first, clipped(faint(last))].spacing(2);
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
    use super::number;

    #[test]
    fn numbers_are_grouped() {
        let all = [0, 12, 999, 1000, 102_345, 1_234_567].map(number);
        assert_eq!(all, ["0", "12", "999", "1,000", "102,345", "1,234,567"]);
    }
}
