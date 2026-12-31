use super::lines::name_of as named;
use super::{Hit, Lanes};
use crate::app::App;
use crate::app::fields::note;
use crate::app::project::Project;
use crate::kit::{Element, Style, label, raised, small, wrapped};
use iced::widget::{Column, column, container, space};
use iced::{Bottom, Fill, Left, Point, Top};
use quill_book::branches::Fork;
use quill_book::lanes::What;
use quill_book::words::{listed, short};
use quill_book::{Book, Note};

const WIDE: f32 = 300.0;
const TEXT: usize = 320;
const APART: f32 = 16.0;

fn fact<'a>(style: Style, name: &'static str, text: String) -> Element<'a> {
    let name = container(small(style, name)).width(style.size * 6.0);
    let text = small(style, text).color(style.text);
    let text = text.wrapping(iced::widget::text::Wrapping::WordOrGlyph);
    iced::widget::row![name, text.width(Fill)].spacing(8).into()
}

fn name_of(book: &Book, id: u32) -> String {
    let name = note(book, id).map(|own| named(own, 60));
    let name = name.unwrap_or_default();
    format!("\u{201c}{name}\u{201d}")
}

fn chapter<'a>(style: Style, book: &Book, id: Option<u32>) -> Option<Element<'a>> {
    let id = id.filter(|id| book.chapter(*id).is_some())?;
    Some(fact(style, "Chapter", book.heading(id)))
}

fn event<'a>(style: Style, book: &Book, own: &Note) -> Vec<Element<'a>> {
    let mut parts = Vec::new();
    if !own.when.is_empty() {
        parts.push(fact(style, "When", own.when.clone()));
    }
    parts.extend(chapter(style, book, own.chapter));
    if !own.knows.is_empty() {
        let names: Vec<&str> = own.knows.iter().map(String::as_str).collect();
        parts.push(fact(style, "Known to", short(&listed(&names), 160)));
    }
    let lines: Vec<String> = book
        .touched(own.id)
        .into_iter()
        .map(|id| name_of(book, id))
        .collect();
    if !lines.is_empty() {
        parts.push(fact(style, "Storylines", lines.join(", ")));
    }
    parts
}

fn line<'a>(style: Style, book: &Book, own: &Note) -> Vec<Element<'a>> {
    let branch = book.branches.of(own.id);
    let state = if branch.is_some_and(|own| own.is_idea) {
        format!("{}, only an idea", own.state.name())
    } else {
        own.state.name().to_owned()
    };
    let mut parts = vec![fact(style, "State", state)];
    let fork = |own: Option<&Fork>| {
        let own = own.filter(|own| note(book, own.event).is_some())?;
        Some(name_of(book, own.event))
    };
    let leaves = branch.and_then(|own| fork(own.leaves.as_ref()));
    parts.extend(leaves.map(|name| fact(style, "Begins at", name)));
    let joins = branch.and_then(|own| fork(own.joins.as_ref()));
    parts.extend(joins.map(|name| fact(style, "Joins at", name)));
    parts
}

fn shown<'a>(style: Style, project: &Project, hit: Hit) -> Option<Column<'a, crate::app::Message>> {
    let book = &project.book;
    let (name, text, facts) = match hit {
        Hit::Mark(What::Event(id)) => {
            let own = note(book, id)?;
            (own.name.clone(), own.text.clone(), event(style, book, own))
        }
        Hit::Line(id) => {
            let own = note(book, id)?;
            (own.name.clone(), own.text.clone(), line(style, book, own))
        }
        Hit::Mark(What::Point(id)) => {
            let own = book.point(id)?;
            let state = format!("Point of the storyline, {}", own.stand.name());
            let mut facts = vec![fact(style, "State", state)];
            facts.extend(chapter(style, book, own.chapter));
            (String::new(), own.text.clone(), facts)
        }
    };
    let mut parts = column![].spacing(6);
    if !name.is_empty() {
        let name = wrapped(style, short(&name, 120)).font(style.strong);
        parts = parts.push(name);
    }
    if !text.is_empty() {
        parts = parts.push(wrapped(style, short(&text, TEXT)));
    }
    if name.is_empty() && text.is_empty() {
        parts = parts.push(label(style, "Without a name"));
    }
    Some(parts.extend(facts))
}

impl App {
    pub(super) fn lanes_card<'a>(&'a self, project: &'a Project) -> Element<'a> {
        let style = self.style;
        let nothing = || container(space()).width(Fill).height(Fill).into();
        let lanes: &Lanes = &project.lanes;
        let is_free = self.popup.is_none() && self.lifted.is_none();
        let Some(hit) = lanes.over.filter(|_| is_free) else {
            return nothing();
        };
        let Some(parts) = shown(style, project, hit) else {
            return nothing();
        };
        let Some(at) = project.spot_of(hit, style.size) else {
            return nothing();
        };
        let wide = WIDE * style.size / 14.0;
        let card = container(parts)
            .padding(12)
            .width(wide)
            .style(move |_| raised(style));
        let size = lanes.size;
        let room = size.width - wide - 6.0;
        let is_low = at.y > size.height * 0.55;
        let at = Point::new((at.x + APART).min(room).max(6.0), at.y);
        let (below, above) = (at.y + APART, size.height - at.y + APART * 1.6);
        let place = container(card).width(Fill).height(Fill).align_x(Left);
        if is_low {
            let edges = iced::padding::left(at.x).bottom(above);
            place.align_y(Bottom).padding(edges).into()
        } else {
            let edges = iced::padding::left(at.x).top(below);
            place.align_y(Top).padding(edges).into()
        }
    }
}
