use super::head::Choice;
use super::turn::{LONG, end_of, prose};
use super::{HEAD_GAP, Message};
use crate::app::project::Project;
use crate::app::{self, App};
use crate::kit::{Element, ROW, SMALL, Style, check, choice, small, symbol_button};
use iced::Fill;
use iced::widget::{Column, column, container, row, space};
use quill_book::mark::unmarked;
use quill_book::words::short;
use quill_book::{Book, Pin};

const NEXT: usize = 240;
pub(super) const NAME: usize = 48;
const LEAD: &str = "Lead up to this";

pub(super) fn pin_name(book: &Book, pin: &Pin, letters: usize) -> String {
    let heading = book.heading(pin.chapter);
    let side = if pin.is_after { "after" } else { "before" };
    match short(&unmarked(&pin.words), letters) {
        words if words.is_empty() => heading,
        words => format!("{heading}, {side}: {words}"),
    }
}

fn place_name(book: &Book) -> String {
    let known = book.play.as_ref().filter(|_| book.is_inside());
    match known {
        Some(own) => pin_name(book, &own.pin, NAME),
        None => format!("{}, at the end", book.heading(book.now)),
    }
}

impl Project {
    pub fn play_here(&self) -> Option<Pin> {
        let at = self.page.at;
        let sheet = self.page.pages.sheets.get(at.sheet)?;
        let at = at.at.saturating_sub(sheet.body());
        let mut pin = self.book.pin(sheet.id, at, true)?;
        pin.is_after = pin.at != at || pin.words.is_empty();
        Some(pin)
    }
}

impl App {
    pub(super) fn place_line<'a>(&'a self, project: &'a Project, wide: f32) -> Element<'a> {
        let (style, book) = (self.style, &project.book);
        let chapters = book.chapters.iter();
        let chapters = chapters.map(|own| Choice(own.id, book.heading(own.id)));
        let chapters: Vec<Choice<u32>> = chapters.collect();
        let now = book.chapter(book.now).map(|own| own.id);
        let now = now.map(|id| Choice(id, place_name(book)));
        let now = now.map(|own| own.fit(style, wide - HEAD_GAP - 2.0 * ROW));
        let places = choice(style, chapters, now, |own| {
            app::Message::Play(Message::Chapter(own.0))
        });
        let is_end = !book.is_inside() && book.last_chapter() == Some(book.now);
        let tool = |symbol: &str, hint: &'static str, message: Option<Message>| {
            symbol_button(style, symbol, hint, false, message.map(app::Message::Play))
        };
        let here = "Go on at the cursor: behind its paragraph, or before it from the first letter";
        row![
            container(places).width(Fill),
            space().width(HEAD_GAP),
            tool("corner-down-right", here, Some(Message::Here)),
            tool(
                "arrow-down",
                "To the end of the book",
                (!is_end).then_some(Message::End)
            ),
        ]
        .align_y(iced::Center)
        .into()
    }

    pub(super) fn text_before<'a>(&self, part: &str) -> Element<'a> {
        let style = self.style;
        let name = small(style, "The text before").font(style.strong);
        container(column![name, prose(style, end_of(part, LONG).1, style.muted)].spacing(6))
            .padding([8, 10])
            .width(Fill)
            .into()
    }

    pub(super) fn what_follows<'a>(&self, next: &str) -> Element<'a> {
        let style = self.style;
        let name = small(style, "What follows").font(style.strong);
        let mut parts: Column<'a, app::Message> = column![name].spacing(6);
        if !next.is_empty() {
            let is_leading = self.settings.is_leading;
            let small_style = Style {
                size: style.size * SMALL,
                ..style
            };
            let lead = check(small_style, LEAD, is_leading, |is_on| {
                app::Message::Play(Message::Lead(is_on))
            });
            let next = short(&unmarked(next), NEXT);
            parts = parts.push(prose(style, &next, style.muted)).push(lead);
        } else {
            parts = parts.push(small(style, "A new scene"));
        }
        container(parts).padding([8, 10]).width(Fill).into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quill_book::By;

    #[test]
    fn a_place_is_named_by_its_chapter_and_the_start_of_a_paragraph() {
        let mut book = Book::default();
        book.new_chapter("");
        book.add(By::Writer, "The door is *open*.\n\n", Vec::new());
        book.add(By::Mate, "\"No,\" says Mara and closes it.", Vec::new());
        book.new_chapter("The ford");
        let chapter = book.chapters[0].id;
        assert!(place_name(&book).ends_with("The ford, at the end"));
        let door = book.pin(chapter, 3, true).unwrap();
        assert!(book.play_at(&door, None));
        assert_eq!(place_name(&book), "Chapter 1, after: The door is open.");
        let start = book.text(chapter).find("\"No").unwrap();
        let mara = book.pin(chapter, start, false).unwrap();
        assert!(book.play_at(&mara, None));
        let name = "Chapter 1, before: \"No,\" says Mara and closes it.";
        assert_eq!(place_name(&book), name);
    }
}
