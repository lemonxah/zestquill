use super::flow::{Kind, flow};
use super::foot::talk_ground;
use super::place::{NAME, pin_name};
use super::seat::{Seat, Tab};
use super::turn::{LEADING, line_height, serif, size};
use super::{MEASURE, Message};
use crate::app::project::Project;
use crate::app::{self, App};
use crate::kit::{
    Element, Look, SMALL, Style, button_style, calm, clipped, fade, fit, hinted, label, small,
    symbol, wrapped,
};
use iced::widget::text::Wrapping;
use iced::widget::text_editor::{self, Binding, KeyPress};
use iced::widget::tooltip::Position;
use iced::widget::{button, column, container, row, space, text};
use iced::{Border, Center, Color, Fill, Right};
use quill_book::Book;
use quill_book::book::{By, Piece};
use quill_book::mark::unmarked;
use quill_mate::sources;

const EMPTY: &str = "Ask about the story: who knows what, what happened where, what could come \
                     next, whether something is logical. The answers name the place in the book \
                     where it stands.\n\nNothing of this gets into the book. Only \u{201c}Keep in \
                     the notes\u{201d} and \u{201c}Put on the page\u{201d} below an answer take \
                     something over.";

const YOU: f32 = 2.6;
const SIDES: f32 = 40.0;

fn only_reads(press: KeyPress) -> Option<Binding<app::Message>> {
    let own = Binding::from_key_press(press)?;
    let is_fine = matches!(
        own,
        Binding::Unfocus
            | Binding::Copy
            | Binding::Move(_)
            | Binding::Select(_)
            | Binding::SelectWord
            | Binding::SelectLine
            | Binding::SelectAll
    );
    is_fine.then_some(own)
}

fn as_of(book: &Book, piece: &Piece) -> String {
    let ask = book.ask_of(piece);
    let chapter = book.chapter(ask.chapter);
    let place = match (chapter, &ask.pin) {
        (Some(_), Some(pin)) => pin_name(book, pin, NAME),
        (Some(chapter), None) => book.heading(chapter.id),
        (None, _) if ask.pad.is_some() => "the end of the book".into(),
        (None, _) => "the whole book".into(),
    };
    format!("as of {place}")
}

impl App {
    fn talk_text<'a>(&self, seat: &'a Seat, piece: &'a Piece, colour: Color) -> Element<'a> {
        let style = self.style;
        let id = piece.id;
        let Some(answer) = seat.answers.get(&id) else {
            return self.plain(unmarked(&piece.text), colour);
        };
        let editor = iced::widget::text_editor(&answer.content)
            .size(size(style))
            .line_height(LEADING)
            .font(serif())
            .padding(0)
            .wrapping(Wrapping::WordOrGlyph)
            .on_action(move |action| app::Message::Play(Message::Read(id, action)))
            .key_binding(only_reads)
            .style(move |_, _| text_editor::Style {
                background: Color::TRANSPARENT.into(),
                border: Border::default(),
                placeholder: colour,
                value: colour,
                selection: fade(style.accent, 0.35),
            });
        calm(editor)
    }

    fn plain<'a>(&self, words: impl text::IntoFragment<'a>, colour: Color) -> Element<'a> {
        wrapped(self.style, words)
            .size(size(self.style))
            .line_height(LEADING)
            .font(serif())
            .color(colour)
            .width(Fill)
            .into()
    }

    fn talk_sources<'a>(&self, book: &Book, piece: &Piece) -> Option<Element<'a>> {
        let style = self.style;
        let found = sources(book, &piece.text);
        if found.is_empty() {
            return None;
        }
        let buttons = found.into_iter().map(|own| {
            let name = small(style, own.name).color(style.accent);
            let message = Message::Source(own.chapter, own.scene);
            button(name)
                .padding([2, 8])
                .on_press(app::Message::Play(message))
                .style(move |_, status| button_style(style, Look::Outlined, status))
                .into()
        });
        let buttons = iced::widget::Row::from_iter(buttons).spacing(4);
        Some(buttons.wrap().vertical_spacing(4).into())
    }

    fn talk_takers<'a>(&self, seat: &Seat, id: u32) -> Element<'a> {
        let style = Style {
            size: self.style.size * SMALL,
            ..self.style
        };
        let is_part = seat.has_selection(id);
        let taker = |sign: &str, name: &'static str, width: f32, message: Message| {
            let sign = symbol(sign, 14.0, style.muted);
            let name = label(style, name);
            button(row![sign, clipped(name)].spacing(5).align_y(Center))
                .padding([4, 6])
                .width((style.size * width).round())
                .on_press(app::Message::Play(message))
                .style(move |_, status| button_style(style, Look::Flat, status))
        };
        let (notes, page) = match (is_part, self.pad_asked()) {
            (true, _) => ("Keep selection", "Put selection"),
            (false, Some(_)) => ("Keep in the notes", "Put on the pad"),
            (false, None) => ("Keep in the notes", "Put on the page"),
        };
        row![
            taker("notebook", notes, 10.8, Message::ToNotes(id)),
            taker("file-plus", page, 10.2, Message::ToPage(id)),
        ]
        .into()
    }

    fn talk_question<'a>(
        &'a self,
        project: &'a Project,
        seat: &'a Seat,
        piece: &'a Piece,
        is_busy: bool,
        wide: f32,
    ) -> Element<'a> {
        let style = self.style;
        let height = line_height(style);
        let place = as_of(&project.book, piece);
        let small_style = Style {
            size: style.size * SMALL,
            ..style
        };
        let when = small(style, fit(small_style, &place, wide - style.size * YOU));
        let when = hinted(style, clipped(when).align_x(Right), place, Position::Top);
        let name = small(style, "You").font(style.strong);
        let head = row![name, space().width(12), when];
        let mut parts = column![head.align_y(Center).height(height)];
        if let Some(edit) = self.turn_edit(seat, Tab::Talk, piece.id) {
            return self.turn_box(talk_ground(style), parts.push(edit).into());
        }
        parts = parts.push(self.plain(piece.text.as_str(), style.text));
        let tools = container(self.turn_tools(piece, is_busy, true, true));
        self.turn_box(talk_ground(style), parts.push(tools.height(height)).into())
    }

    fn talk_answer<'a>(
        &'a self,
        project: &'a Project,
        seat: &'a Seat,
        piece: &'a Piece,
        is_busy: bool,
        has_mind: bool,
    ) -> Element<'a> {
        let style = self.style;
        let height = line_height(style);
        let desk = seat.talk_desk();
        let name = clipped(small(style, "Answer").font(style.strong));
        let versions = container(self.turn_versions(piece, is_busy)).align_x(Right);
        let head = row![name, versions].align_y(Center).height(height);
        let mut parts = column![head];
        if let Some(edit) = self.turn_edit(seat, Tab::Talk, piece.id) {
            return self.turn_box(Color::TRANSPARENT, parts.push(edit).into());
        }
        let is_new = seat.again(desk).is_some_and(|(id, ..)| id == piece.id);
        let shown = seat.shown_at(desk);
        parts = parts.push(match (is_new, shown.is_empty()) {
            (true, false) => flow(style, unmarked(shown), Kind::Plain, &seat.pace),
            (true, true) => self.talk_text(seat, piece, fade(style.text, 0.45)),
            _ if seat.fresh == Some(piece.id) => {
                flow(style, unmarked(&piece.text), Kind::Plain, &seat.pace)
            }
            _ => self.talk_text(seat, piece, style.text),
        });
        if let Some(sources) = self.talk_sources(&project.book, piece) {
            parts = parts.push(container(sources).padding([6, 0]));
        }
        let tools = container(self.turn_tools(piece, is_busy, has_mind, true));
        let parts = parts
            .push(self.talk_takers(seat, piece.id))
            .push(tools.height(height));
        self.turn_box(Color::TRANSPARENT, parts.into())
    }

    fn coming_answer<'a>(&'a self, seat: &'a Seat) -> Element<'a> {
        let style = self.style;
        let height = line_height(style);
        let name = small(style, "Answer").font(style.strong);
        let shown = seat.shown_at(seat.talk_desk());
        let shown = if shown.is_empty() {
            self.plain("\u{2026}", style.muted)
        } else {
            flow(style, unmarked(shown), Kind::Plain, &seat.pace)
        };
        let parts = column![
            container(name).center_y(height),
            shown,
            space().height(height)
        ];
        self.turn_box(Color::TRANSPARENT, parts.into())
    }

    pub(super) fn play_talks<'a>(
        &'a self,
        project: &'a Project,
        seat: &'a Seat,
        wide: f32,
    ) -> Element<'a> {
        let wide = wide.min(self.style.size * MEASURE) - SIDES;
        let desk = seat.talk_desk();
        let own = project.book.leaf(desk);
        let from = own.len().saturating_sub(seat.talk.many);
        let (is_busy, has_mind) = (
            seat.is_busy_at(desk),
            self.partner.mind(&self.settings).is_some(),
        );
        let mut rows: Vec<(u32, Element)> = Vec::new();
        if from > 0 {
            rows.push(self.earlier("Earlier questions"));
        }
        rows.extend(own[from..].iter().map(|piece| {
            let row = match piece.by {
                By::Writer => self.talk_question(project, seat, piece, is_busy, wide),
                By::Mate => self.talk_answer(project, seat, piece, is_busy, has_mind),
            };
            (piece.id, row)
        }));
        if seat.is_answering(desk) && !seat.is_reading() {
            rows.push((u32::MAX, self.coming_answer(seat)));
        }
        if rows.is_empty() {
            rows.push(self.nothing_yet(EMPTY));
        }
        self.turn_list(rows, Tab::Talk, seat.talk.is_at_end)
    }
}
