use crate::app::carry::{Goal, Thing, lift};
use crate::app::command::Command;
use crate::app::fields::{Chosen, card};
use crate::app::popup::Target;
use crate::app::project::Project;
use crate::app::{App, Message};
use crate::kit::{
    Element, Look, SMALL, Way, button_style, clipped, ended_strong, fade, grab, heading, label,
    muted, scroll, small, spot, symbol, text_button,
};
use crate::view::list::face;
use iced::widget::text::Wrapping;
use iced::widget::{button, column, container, row, space};
use iced::{Center, Fill, Padding, Right};
pub use quill_book::branches::is_event;
use quill_book::words::short;
use quill_book::{Kind, Note};

const WHEN: f32 = 120.0;
const LINK: f32 = 120.0;
const KNOWS: f32 = 80.0;
const FACES: usize = 4;
const HINT: f32 = 2.7;

impl App {
    pub(super) fn timeline<'a>(&'a self, project: &'a Project) -> Element<'a> {
        let style = self.style;
        let title = heading(style, "Timeline").size(style.size * 1.5);
        let order = |name: &'static str, is_as_told: bool| {
            let look = if project.is_as_told == is_as_told {
                Look::Selected
            } else {
                Look::Outlined
            };
            text_button(style, name, look, Some(Message::AsTold(is_as_told)))
        };
        let new = |name: &'static str, kind: Kind| {
            let new = Some(Message::Do(Command::NewNote(kind)));
            text_button(style, name, Look::Outlined, new)
        };
        let head = row![
            order("As it happened", false),
            order("As it is told", true),
            space().width(12),
            self.drawn_or_list(project),
        ];
        let head = head.spacing(8).wrap().vertical_spacing(8);
        let title = row![
            title,
            space().width(12),
            new("New main event", Kind::Event),
            new("New minor event", Kind::Minor),
        ];
        let title = title.spacing(8).align_y(Center);
        let title = title.wrap().vertical_spacing(8);
        let is_drawn = project.is_drawn();
        let hint = if is_drawn {
            "Large marks are main events, hollow ones are planned, dashed lines are only ideas. \
             Drag a mark to move it. A double click opens the chapter, a right click a menu."
        } else if project.is_as_told {
            "The events below the chapter in which they come up. Drag an event to another \
             chapter."
        } else {
            "The events in the order in which they happen in the story. Drag an event to its \
             place."
        };
        let hint = small(style, hint).wrapping(Wrapping::WordOrGlyph);
        let hint = container(hint).height(style.size * HINT).clip(true);
        let top = column![title, hint, head].spacing(12);
        let top = container(top)
            .padding(Padding::from(28).bottom(14))
            .width(Fill);
        if is_drawn {
            return column![top, self.drawn(project)].into();
        }
        let rows = if project.is_as_told {
            self.as_told(project)
        } else {
            self.as_happened(project)
        };
        let rows = container(rows).padding(Padding::from([0, 28]).bottom(28));
        let rows = scroll(style, rows.width(Fill)).height(Fill);
        column![top, rows].into()
    }

    fn events(project: &Project) -> impl Iterator<Item = &Note> {
        let events = project.book.notes.iter().filter(|note| is_event(note));
        events.filter(|note| project.is_wanted(&[&note.name, &note.text, &note.when]))
    }

    fn as_happened<'a>(&'a self, project: &'a Project) -> Element<'a> {
        let rows = Self::events(project).map(|note| self.event(project, note, true));
        let rows: Vec<Element> = rows.collect();
        if rows.is_empty() {
            return muted(self.style, "There is no event yet.").into();
        }
        column(rows).into()
    }

    fn as_told<'a>(&'a self, project: &'a Project) -> Element<'a> {
        let mut parts = column![];
        for (id, name) in project.book.headings() {
            let own = Self::events(project).filter(|note| note.chapter == Some(id));
            parts = parts.push(self.told_in(project, name, Goal::Chapter(id)));
            parts = parts.extend(own.map(|note| self.event(project, note, false)));
        }
        let is_known = |id: Option<u32>| id.is_some_and(|id| project.book.chapter(id).is_some());
        let rest = Self::events(project).filter(|note| !is_known(note.chapter));
        let name = "In no chapter".to_owned();
        parts = parts.push(self.told_in(project, name, Goal::Outside));
        parts
            .extend(rest.map(|note| self.event(project, note, false)))
            .into()
    }

    fn told_in<'a>(&'a self, project: &'a Project, name: String, goal: Goal) -> Element<'a> {
        let style = self.style;
        let name = ended_strong(style, &name, style.text);
        let head = container(name).padding([7, 6]);
        self.target(project, head, Way::Down, goal)
    }

    fn event<'a>(&'a self, project: &'a Project, note: &'a Note, has_link: bool) -> Element<'a> {
        let style = self.style;
        let book = &project.book;
        let is_chosen = project.chosen == Chosen::Note(note.id);
        let colour = if is_chosen {
            style.selection_text
        } else {
            style.text
        };
        let sign = match note.kind {
            Kind::Event => symbol("flag", 14.0, style.accent),
            Kind::History => symbol("library", 14.0, style.mark),
            _ => symbol("circle", 9.0, style.muted),
        };
        let when = if note.when.is_empty() {
            "\u{2013}"
        } else {
            &note.when
        };
        let when = label(style, when).color(fade(colour, 0.7));
        let name = match (note.name.as_str(), note.text.as_str()) {
            ("", "") => "Without a name".into(),
            ("", text) => short(text, 90),
            (name, _) => name.to_owned(),
        };
        let text = if note.name.is_empty() { "" } else { &note.text };
        let words = row![
            label(style, name).color(colour),
            label(style, short(text, 160))
                .size(style.size * SMALL)
                .color(fade(colour, 0.6)),
        ];
        let known = note.knows.iter().filter_map(|name| card(book, name));
        let known = known.take(FACES).map(|own| face(style, own, 18.0));
        let known = container(row(known).spacing(3)).width(KNOWS).align_x(Right);
        let mut content = row![
            container(when).width(WHEN).clip(true),
            container(sign).center_x(20),
            clipped(words.spacing(10).align_y(Center)),
            known,
        ];
        if has_link {
            let chapter = note.chapter.filter(|id| book.chapter(*id).is_some());
            let chapter = chapter.map(|id| book.heading(id)).unwrap_or_default();
            let chapter = label(style, short(&chapter, 22))
                .size(style.size * SMALL)
                .color(fade(colour, 0.6));
            content = content.push(container(chapter).width(LINK).align_x(Right).clip(true));
        }
        let look = if is_chosen {
            Look::Selected
        } else {
            Look::Flat
        };
        let row = button(content.spacing(8).align_y(Center).height(Fill))
            .padding([0, 8])
            .width(Fill)
            .height((style.size * 2.4).round())
            .on_press(Message::Choose(Chosen::Note(note.id)))
            .style(move |_, status| button_style(style, look, status));
        let target = Target::Note(note.id);
        let row = spot(row, false, move |at| Message::Menu(target.clone(), at));
        let row = grab(row, lift(Thing::Note(note.id)));
        if has_link {
            self.target(project, row, Way::Down, Goal::Note(note.id))
        } else {
            row
        }
    }
}
