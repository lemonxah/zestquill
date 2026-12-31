use super::lines::name_of;
use super::{Act, Hit};
use crate::app::Message;
use crate::app::command::Command;
use crate::app::fields::note;
use crate::app::popup::Item;
use crate::app::project::Project;
use quill_book::branches::is_line;
use quill_book::lanes::{Row, Spot, What};
use quill_book::{Book, Kind};

const NAME: usize = 34;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aim {
    Event(u32),
    Line(u32),
    Free(Spot),
    Begins(u32),
    Joins(u32),
    Ends(u32),
    Touches(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deed {
    New(Kind, Spot),
    Branch(u32),
    Rank(u32, Kind),
    Touch(u32, u32, bool),
    Leave(u32, u32, Option<u32>),
    Join(u32, u32, Option<u32>),
    LeaveNowhere(u32),
    JoinNowhere(u32),
    Idea(u32, bool),
}

fn item(symbol: &'static str, name: &str, message: Message) -> Item {
    Item {
        symbol,
        name: name.into(),
        message: Some(message),
        is_apart: false,
    }
}

fn deed(symbol: &'static str, name: &str, deed: Deed) -> Item {
    item(symbol, name, Message::Lanes(Act::Do(deed)))
}

fn ask(symbol: &'static str, name: &str, aim: Aim, is_possible: bool) -> Item {
    let own = item(symbol, name, Message::Lanes(Act::Ask(aim)));
    own.only_if(is_possible)
}

fn delete(id: u32) -> Item {
    item("trash-2", "Delete", Message::Do(Command::RemoveNote(id))).apart()
}

fn of_event(project: &Project, id: u32) -> Vec<Item> {
    let book = &project.book;
    let Some(own) = note(book, id) else {
        return Vec::new();
    };
    let count = book.notes.iter().filter(|own| is_line(own)).count();
    let touched = book.touched(id).len();
    let others = count > touched.min(1);
    let way = match project.way_to(Hit::Mark(What::Event(id))) {
        Some(Command::GoTo(_)) => "Open the passage",
        _ => "Open the chapter",
    };
    let mut items = vec![
        deed("split", "Branch off here", Deed::Branch(id)),
        ask(
            "git-branch",
            "A storyline begins here \u{2026}",
            Aim::Begins(id),
            others,
        ),
        ask(
            "join",
            "Join another storyline here \u{2026}",
            Aim::Joins(id),
            others,
        ),
        ask(
            "corner-down-right",
            "End this storyline in another \u{2026}",
            Aim::Ends(id),
            others && touched > 0,
        ),
        ask(
            "link",
            "Storylines it touches \u{2026}",
            Aim::Touches(id),
            count > 0,
        ),
    ];
    items.extend(
        match own.kind {
            Kind::Event => Some(("circle", "Make it a minor event", Kind::Minor)),
            Kind::Minor => Some(("flag", "Make it a main event", Kind::Event)),
            _ => None,
        }
        .map(|(symbol, name, kind)| deed(symbol, name, Deed::Rank(id, kind))),
    );
    let go = Message::Lanes(Act::Go(Hit::Mark(What::Event(id))));
    let has_way = project.way_to(Hit::Mark(What::Event(id))).is_some();
    items.push(item("book-open", way, go).only_if(has_way));
    items.push(delete(id));
    items
}

fn of_line(project: &Project, id: u32) -> Vec<Item> {
    let own = project.book.branches.of(id);
    let is_idea = own.is_some_and(|own| own.is_idea);
    let (leaves, joins) = own.map_or((false, false), |own| {
        (own.leaves.is_some(), own.joins.is_some())
    });
    let tick = if is_idea { "check" } else { "" };
    vec![
        deed(tick, "Only an idea", Deed::Idea(id, !is_idea)),
        deed("x", "Does not branch off", Deed::LeaveNowhere(id)).only_if(leaves),
        deed("x", "Does not join", Deed::JoinNowhere(id)).only_if(joins),
        delete(id),
    ]
}

fn of_free(spot: Spot) -> Vec<Item> {
    if spot.row == Row::History {
        let new = Deed::New(Kind::History, spot);
        return vec![deed("library", "New entry of the history here", new)];
    }
    vec![
        deed("flag", "New main event here", Deed::New(Kind::Event, spot)),
        deed(
            "circle",
            "New minor event here",
            Deed::New(Kind::Minor, spot),
        ),
    ]
}

fn lines(book: &Book, but: Option<u32>, to: impl Fn(u32) -> (bool, Deed)) -> Vec<Item> {
    let lines = book.notes.iter();
    let lines = lines.filter(|own| is_line(own) && Some(own.id) != but);
    let lines = lines.map(|own| {
        let (is_on, to) = to(own.id);
        let name = name_of(own, NAME);
        deed(if is_on { "check" } else { "" }, &name, to)
    });
    lines.collect()
}

pub fn items(project: &Project, aim: Aim) -> Vec<Item> {
    let book = &project.book;
    let first = |event: u32| book.touched(event).first().copied();
    let is_at = |line: u32, event: u32, is_start: bool| {
        book.branches.of(line).is_some_and(|own| {
            let fork = if is_start { &own.leaves } else { &own.joins };
            fork.as_ref().is_some_and(|fork| fork.event == event)
        })
    };
    match aim {
        Aim::Event(id) => of_event(project, id),
        Aim::Line(id) => of_line(project, id),
        Aim::Free(spot) => of_free(spot),
        Aim::Begins(event) => lines(book, first(event), |line| {
            let deed = Deed::Leave(line, event, first(event));
            (is_at(line, event, true), deed)
        }),
        Aim::Joins(event) => lines(book, first(event), |line| {
            let deed = Deed::Join(line, event, first(event));
            (is_at(line, event, false), deed)
        }),
        Aim::Ends(event) => {
            let own = first(event);
            let end = own.and_then(|own| book.branches.of(own)?.joins.as_ref());
            let end = end.filter(|fork| fork.event == event);
            let end = end.and_then(|fork| fork.line);
            lines(book, own, |line| {
                let deed = Deed::Join(own.unwrap_or_default(), event, Some(line));
                (end == Some(line), deed)
            })
        }
        Aim::Touches(event) => {
            let touched = book.touched(event);
            lines(book, None, |line| {
                let is_in = touched.contains(&line);
                (is_in, Deed::Touch(event, line, !is_in))
            })
        }
    }
}
