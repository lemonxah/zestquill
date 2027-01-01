use super::Message;
use crate::app::fields::Chosen;
use crate::app::project::Project;
use crate::app::{self, App};
use crate::kit::{
    Element, Look, SMALL, clipped, label, muted, row_button, small, text_button, wrapped,
};
use iced::widget::{column, container};
use quill_book::words::short;
use quill_book::{Book, Entry, Origin};

const MOST: usize = 8;
const LONG: usize = 400;

pub struct Around<'a> {
    pub before: &'a str,
    pub own: &'a str,
    pub after: &'a str,
}

pub fn around<'a>(book: &'a Book, origin: &Origin) -> Option<Around<'a>> {
    let at = book.origin_at(origin)?;
    let page = book.notes.iter().find(|note| note.id == origin.page)?;
    let text = page.page.as_str();
    let from = text[..at.start].rfind('\n').map_or(0, |own| own + 1);
    let rest = text[at.end..].find('\n');
    let until = rest.map_or(text.len(), |own| at.end + own);
    let is_told = |row: &&str| !row.trim().is_empty();
    Some(Around {
        before: text[..from].lines().rfind(is_told).unwrap_or_default(),
        own: text[from..until].trim(),
        after: text[until..].lines().find(is_told).unwrap_or_default(),
    })
}

fn places<'a>(book: &'a Book, entry: &Entry) -> Vec<&'a Origin> {
    let mut all: Vec<&Origin> = book.origins_of(entry).collect();
    all.sort_by_key(|own| (own.page, own.from));
    all.retain(|own| book.notes.iter().any(|note| note.id == own.page));
    all
}

impl App {
    pub(crate) fn lore_places<'a>(
        &self,
        project: &'a Project,
        entry: &Entry,
    ) -> Option<Element<'a>> {
        let style = self.style;
        let book = &project.book;
        let all = places(book, entry);
        if all.is_empty() {
            return None;
        }
        let mut parts = column![small(style, "From the lore text")].spacing(1);
        for (place, origin) in all.iter().enumerate().take(MOST) {
            let is_open = self.reader.place == Some((entry.clone(), place));
            let colour = if is_open {
                style.selection_text
            } else {
                style.text
            };
            let quote = clipped(label(style, short(&origin.quote, 80)).color(colour));
            let message = Message::Place(entry.clone(), place);
            let row = row_button(style, quote, is_open, app::Message::Lore(message));
            parts = parts.push(row);
            if let Some(around) = is_open.then(|| around(book, origin)).flatten() {
                let muted = |text: &str| {
                    let text = wrapped(style, short(text, LONG)).color(style.muted);
                    text.size(style.size * SMALL)
                };
                let page = app::Message::Choose(Chosen::Note(origin.page));
                let open = text_button(style, "Open the whole text", Look::Flat, Some(page));
                let own = wrapped(style, short(around.own, LONG * 2));
                let content = column![muted(around.before), own, muted(around.after), open];
                parts = parts.push(container(content.spacing(6)).padding([6, 8]));
            }
        }
        if all.len() > MOST {
            let more = format!("and {} more places", all.len() - MOST);
            let more = muted(style, more).size(style.size * SMALL);
            parts = parts.push(container(more).padding([5, 8]));
        }
        Some(parts.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quill_book::{Kind, Note};

    #[test]
    fn a_place_is_shown_with_what_stands_around_it() {
        let mut book = Book::new("a");
        let page = book.note(Note {
            page: "## Ilse\n\nShe draws maps. She limps.\n\nNobody pays her.\n".into(),
            ..Note::new(Kind::Research, "Lore", "")
        });
        let bell = Entry::Note(book.note(Note::new(Kind::Thing, "Bell", "")));
        book.add_origin(&bell, page, 24, "She limps.");
        book.add_origin(&bell, page, 9, "She draws maps.");
        let all = places(&book, &bell);
        assert_eq!(all[0].quote, "She draws maps.");
        let around = around(&book, all[1]).unwrap();
        assert_eq!(around.own, "She draws maps. She limps.");
        assert_eq!(
            (around.before, around.after),
            ("## Ilse", "Nobody pays her.")
        );
        book.remove_note(page);
        assert!(places(&book, &bell).is_empty());
    }
}
