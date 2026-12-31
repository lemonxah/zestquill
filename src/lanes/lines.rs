use super::Act;
use super::menu::Deed;
use crate::app::command::Command;
use crate::app::project::Project;
use crate::app::{App, Message};
use crate::kit::{Element, adder, named, symbol, tag};
use iced::widget::{column, row};
use quill_book::branches::is_line;
use quill_book::words::short;
use quill_book::{Entry, Note};

const NAME: usize = 26;

pub fn name_of(own: &Note, most: usize) -> String {
    let name = if own.name.is_empty() {
        &own.text
    } else {
        &own.name
    };
    let name = short(name, most);
    if name.is_empty() {
        "Without a name".into()
    } else {
        name
    }
}

impl App {
    pub fn lines_touched<'a>(&self, project: &Project, own: &Note) -> Element<'a> {
        let (style, book, id) = (self.style, &project.book, own.id);
        let touched = book.touched(id);
        let touch =
            move |line: u32, is_in: bool| Message::Lanes(Act::Do(Deed::Touch(id, line, is_in)));
        let tags = touched.iter().filter_map(|line| {
            let line = book.notes.iter().find(|own| own.id == *line)?;
            let sign = symbol("git-branch", 14.0, style.muted);
            let go = Message::Do(Command::GoToEntry(Entry::Note(line.id)));
            let name = name_of(line, NAME);
            Some(tag(style, sign, name, go, touch(line.id, false)))
        });
        let tags = row(tags).spacing(4).wrap().vertical_spacing(4);
        let others = book.notes.iter();
        let others = others.filter(|own| is_line(own) && !touched.contains(&own.id));
        let others = others.map(|line| named(line.id, name_of(line, 48)));
        let hint = "Add a storyline \u{2026}";
        let add = adder(style, hint, others.collect(), move |line| touch(line, true));
        self.titled_part("Storylines", column![tags, add].spacing(6).into())
    }
}
