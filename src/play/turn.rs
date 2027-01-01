use super::flow::{Kind, flow};
use super::hosted::is_closed;
use super::seat::{Seat, Tab};
use super::{EDITED, Message};
use crate::app::command::Command;
use crate::app::project::Project;
use crate::app::{self, App};
use crate::kit::{
    Element, Look, SMALL, Style, calm, ended_strong, fade, label, muted, sized_button, small,
    text_button,
};
use crate::look::shade;
use crate::pads::Take;
use crate::spelling::{Where, asks};
use crate::view::side::field_style;
use iced::font::{Family, Style as Slant, Weight};
use iced::keyboard::key::{Key, Named};
use iced::widget::text_editor::{Binding, KeyPress};
use iced::widget::{column, container, rich_text, row, space, span, text, text_editor, tooltip};
use iced::{Center, Color, Fill, Font, Right};
use quill_book::book::{By, Piece};
use quill_book::mark::{Look as Marks, Shown, is_break};
use quill_book::{Book, Card, Desk, Owner};

const SERIF: &str = "Libertinus Serif";
pub(super) const LEADING: f32 = 1.4;
pub(super) const GAP: f32 = 0.5;
pub(super) const STARS: &str = "*   *   *";
const WHOLE: usize = 24_000;
pub(super) const LONG: usize = 3000;
const MOST_NAMES: usize = 3;
pub(super) const TOOL: f32 = 15.0;
const TO_PAD: &str =
    "Take this to a scratch pad. The chapter keeps its text until the pad goes back";

pub(super) fn size(style: Style) -> f32 {
    (style.size * 1.15).round()
}

pub(super) fn font(look: Marks) -> Font {
    Font {
        family: Family::Name(SERIF),
        weight: if look.is_bold {
            Weight::Bold
        } else {
            Weight::Normal
        },
        style: if look.is_italic {
            Slant::Italic
        } else {
            Slant::Normal
        },
        ..Font::DEFAULT
    }
}

pub(super) fn serif() -> Font {
    font(Marks::default())
}

pub(crate) fn prose<'a>(style: Style, source: &str, colour: Color) -> Element<'a> {
    let size = size(style);
    let paragraphs = source.split("\n\n").filter(|own| !own.trim().is_empty());
    let parts = paragraphs.map(|own| -> Element<'a> {
        if is_break(own) {
            return container(muted(style, STARS)).center_x(Fill).into();
        }
        let runs = Shown::of(own).pieces().into_iter();
        let spans = runs.map(|run| span(run.text).font(font(run.look)));
        let spans: Vec<text::Span<'a, (), Font>> = spans.collect();
        rich_text(spans)
            .size(size)
            .line_height(LEADING)
            .color(colour)
            .width(Fill)
            .into()
    });
    column(parts).spacing(size * GAP).width(Fill).into()
}

pub(super) fn end_of(source: &str, most: usize) -> (bool, &str) {
    if source.len() <= most {
        return (false, source);
    }
    let end = most / 2;
    let mut from = source.len() - end;
    while !source.is_char_boundary(from) {
        from -= 1;
    }
    let after = source[from..].find("\n\n").map(|at| from + at + 2);
    let after = after.filter(|at| at + end / 3 < source.len());
    let word = || source[from..].find(' ').map_or(from, |at| from + at + 1);
    (true, &source[after.unwrap_or_else(word)..])
}

pub fn versions(piece: &Piece) -> (usize, usize) {
    match piece.takes.len() {
        0 => (0, 1),
        many if piece.is_by_hand() => (many, many + 1),
        many => (piece.take, many),
    }
}

fn cards<'a>(book: &'a Book, by: By, speakers: &[String]) -> Vec<&'a Card> {
    let is_own = |card: &&Card| (card.owner == Owner::Writer) == (by == By::Writer);
    let mut found: Vec<&Card> = Vec::new();
    for name in speakers {
        let card = book.stage.cast.iter().find(|card| card.name == *name);
        let is_new = |card: &&Card| !found.iter().any(|known| known.name == card.name);
        found.extend(card.filter(is_own).filter(is_new));
    }
    if found.is_empty() {
        let owner = match by {
            By::Writer => Owner::Writer,
            By::Mate => Owner::Mate,
        };
        found.extend(book.stage.of(owner).next());
    }
    found.truncate(MOST_NAMES);
    found
}

fn name<'a>(style: Style, book: &Book, by: By, speakers: &[String]) -> Element<'a> {
    let cards = cards(book, by, speakers);
    let names: Vec<&str> = cards.iter().map(|card| card.name.as_str()).collect();
    let names = match (names.is_empty(), by) {
        (false, _) => names.join(", "),
        (true, By::Writer) => "You".into(),
        (true, By::Mate) => "Partner".into(),
    };
    let colour = cards.first().map_or(style.muted, |card| {
        crate::look::mix(shade(card.shade, style.is_dark), style.text, 0.15)
    });
    let small = Style {
        size: style.size * SMALL,
        ..style
    };
    ended_strong(small, &names, colour)
}

pub(super) fn line_height(style: Style) -> f32 {
    TOOL + 14.0_f32.max(style.size)
}

fn bound(press: KeyPress) -> Option<Binding<app::Message>> {
    let has_focus = matches!(press.status, text_editor::Status::Focused { .. });
    let own = |message| Some(Binding::Custom(app::Message::Play(message)));
    match press.key {
        Key::Named(Named::Enter) if has_focus && press.modifiers.command() => own(Message::Keep),
        Key::Named(Named::Escape) if has_focus => own(Message::Leave),
        _ => Binding::from_key_press(press),
    }
}

impl App {
    pub(super) fn turn_tools<'a>(
        &self,
        piece: &Piece,
        is_busy: bool,
        has_mind: bool,
        is_talk: bool,
    ) -> Element<'a> {
        let style = Style {
            text: self.style.muted,
            ..self.style
        };
        let id = piece.id;
        let tool = |symbol: &str, hint: &'static str, message: Message, is_possible: bool| {
            let message = is_possible.then_some(app::Message::Play(message));
            let side = tooltip::Position::Bottom;
            sized_button(style, symbol, TOOL, hint, false, message, side)
        };
        let mut tools = row![tool(
            "pencil",
            "Correct",
            Message::Edit(id),
            !is_busy || !is_talk
        )];
        if piece.by == By::Mate {
            let is_possible = has_mind && !is_busy;
            let again = "Write this again. Every version stays";
            tools = tools
                .push(tool("rotate-cw", again, Message::Again(id), is_possible))
                .push(tool("copy", "Copy", Message::Copy(id), true));
        }
        if !is_talk {
            let message = app::Message::Do(Command::Take(Take::Turn(id)));
            let message = (!is_busy).then_some(message);
            let side = tooltip::Position::Bottom;
            tools = tools.push(sized_button(
                style,
                "notebook-pen",
                TOOL,
                TO_PAD,
                false,
                message,
                side,
            ));
        }
        let out = if is_talk {
            "Take this out of the side chat"
        } else {
            "Take this out of the text"
        };
        tools = tools.push(tool("trash-2", out, Message::TakeOut(id), !is_busy));
        if piece.by == By::Mate && !is_talk {
            let several = "Write several answers again";
            let message = Message::Several(id);
            tools = tools.push(tool("ellipsis", several, message, !is_busy));
        }
        if !is_talk && self.settings.program.is_some() && is_closed(piece) {
            tools = tools.push(self.line_button(id));
        }
        tools.spacing(2).into()
    }

    pub(super) fn turn_versions<'a>(&self, piece: &Piece, is_busy: bool) -> Element<'a> {
        let style = self.style;
        let (now, all) = versions(piece);
        if all < 2 {
            return space().height(line_height(style)).into();
        }
        let id = piece.id;
        let step = |symbol: &str, hint: &'static str, to: Option<usize>| {
            let to = to.filter(|to| *to < all && !is_busy);
            let message = to.map(|to| app::Message::Play(Message::Choose(id, to)));
            let side = tooltip::Position::Bottom;
            sized_button(style, symbol, TOOL, hint, false, message, side)
        };
        let count = small(style, format!("{} / {all}", now + 1));
        row![
            step("chevron-left", "The version before", now.checked_sub(1)),
            container(count).center_x(style.size * 3.0),
            step("chevron-right", "The next version", Some(now + 1)),
        ]
        .align_y(Center)
        .into()
    }

    pub(super) fn turn_edit<'a>(&self, seat: &'a Seat, tab: Tab, id: u32) -> Option<Element<'a>> {
        let style = self.style;
        let (_, field) = seat
            .slate(tab)
            .edited
            .as_ref()
            .filter(|(own, _)| *own == id)?;
        let editor = text_editor(field.content())
            .id(tab.id(EDITED))
            .size(size(style))
            .font(serif())
            .padding([6, 8])
            .on_action(|action| app::Message::Play(Message::Edited(action)))
            .key_binding(bound)
            .style(move |_, status| field_style(style, status, false));
        let own = Where::Turn(tab);
        let editor = calm(asks(self.marked(editor, &own), own, [6, 8]));
        let button = |name: &'static str, look: Look, message: Message| {
            text_button(style, name, look, Some(app::Message::Play(message)))
        };
        let buttons = row![
            button("Keep", Look::Primary, Message::Keep),
            button("Cancel", Look::Outlined, Message::Leave),
        ];
        let parts = column![editor, buttons.spacing(6)];
        Some(parts.spacing(6).padding([0, 4]).into())
    }

    pub(super) fn turn_box<'a>(&self, ground: Color, content: Element<'a>) -> Element<'a> {
        let style = self.style;
        container(content)
            .width(Fill)
            .padding([4, 10])
            .style(move |_| container::Style {
                background: Some(ground.into()),
                border: iced::Border {
                    radius: style.radius.into(),
                    ..iced::Border::default()
                },
                ..container::Style::default()
            })
            .into()
    }

    pub(super) fn turn<'a>(
        &'a self,
        project: &'a Project,
        seat: &'a Seat,
        piece: &'a Piece,
        has_mind: bool,
    ) -> Element<'a> {
        let style = self.style;
        let height = line_height(style);
        let ground = match piece.by {
            By::Writer => style.surface,
            By::Mate => Color::TRANSPARENT,
        };
        let is_busy = seat.is_busy_at(Desk::Story);
        let is_new = seat.again(Desk::Story);
        let is_new = is_new.is_some_and(|(id, ..)| id == piece.id);
        let new = seat.shown_at(Desk::Story);
        let names = name(style, &project.book, piece.by, &piece.speakers);
        let versions = self.turn_versions(piece, is_busy);
        let head = row![names, container(versions).align_x(Right)]
            .align_y(Center)
            .height(height);
        let mut parts = column![head];
        if piece.by == By::Mate && !piece.wishes.is_empty() {
            let wishes = small(style, format!("({})", piece.wishes.join("; ")));
            parts = parts.push(wishes.wrapping(text::Wrapping::WordOrGlyph));
        }
        if let Some(edit) = self.turn_edit(seat, Tab::Story, piece.id) {
            return self.turn_box(ground, parts.push(edit).into());
        }
        let is_fresh = seat.fresh == Some(piece.id);
        let (is_cut, end) = if is_fresh {
            (false, piece.text.as_str())
        } else {
            end_of(&piece.text, WHOLE)
        };
        if is_cut {
            parts = parts.push(small(style, "The whole text is on the page \u{2026}"));
        }
        let shown = match (is_new, new.is_empty()) {
            (true, false) => flow(style, new, Kind::Prose, &seat.pace),
            (true, true) => prose(style, end, fade(style.text, 0.45)),
            _ if is_fresh => flow(style, end, Kind::Prose, &seat.pace),
            _ => prose(style, end, style.text),
        };
        let tools = container(self.turn_tools(piece, is_busy, has_mind, false)).height(height);
        self.turn_box(ground, parts.push(shown).push(tools).into())
    }

    pub(super) fn coming_turn<'a>(&'a self, project: &'a Project, seat: &'a Seat) -> Element<'a> {
        let style = self.style;
        let height = line_height(style);
        let head = container(name(style, &project.book, By::Mate, &[])).center_y(height);
        let shown = seat.shown_at(Desk::Story);
        let shown = if shown.is_empty() {
            let dots = label(style, "\u{2026}").color(style.muted);
            container(dots).height(size(style) * LEADING).into()
        } else {
            flow(style, shown, Kind::Prose, &seat.pace)
        };
        let parts = column![head, shown, space().height(height)];
        self.turn_box(Color::TRANSPARENT, parts.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn of_a_long_text_the_end_is_shown() {
        assert_eq!(end_of("One.\n\nTwo.", LONG), (false, "One.\n\nTwo."));
        let long = "Words \u{e4}nd more. ".repeat(300);
        let whole = format!("{long}\n\n{}", "The last ones. ".repeat(60));
        let (is_cut, end) = end_of(&whole, LONG);
        assert!(is_cut && end.starts_with("The last") && whole.ends_with(end));
        let (is_cut, end) = end_of(&long, LONG);
        assert!(is_cut && end.len() <= LONG / 2 && long.ends_with(end));
    }

    #[test]
    fn the_corrected_text_counts_as_a_version() {
        let mut piece = Piece {
            by: By::Mate,
            text: "One.".into(),
            ..Piece::default()
        };
        assert_eq!(versions(&piece), (0, 1));
        piece.add_take("Two.");
        assert_eq!(versions(&piece), (1, 2));
        piece.change("Three.".into());
        assert_eq!(versions(&piece), (2, 3));
        piece.pick(0);
        assert_eq!(versions(&piece), (0, 3));
    }
}
