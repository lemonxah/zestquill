use super::check::{Check, End};
use super::work::Work;
use super::{Act, LEAST, page_name};
use crate::app::command::Command;
use crate::app::project::Project;
use crate::app::{App, Message};
use crate::kit::{
    Element, Look, Panel, clipped, ended_small, ended_strong, filled, grip, line, row_button,
    scroll, small, symbol, symbol_button, text_button, wrapped,
};
use crate::pads::Paper;
use iced::widget::text::Wrapping;
use iced::widget::{Column, Row, column, container, row};
use iced::{Center, Fill, FillPortion, Padding, Right};
use quill_mate::{Basis, Doubt, Proof, Sure};
use std::ops::Range;

const PAGE: f32 = 90.0;
const HEAD: f32 = 36.0;
const WIDE: f32 = 620.0;
const ROW: Padding = Padding {
    top: 6.0,
    right: 16.0,
    bottom: 6.0,
    left: 6.0,
};
const SIDE: Padding = Padding {
    top: 0.0,
    right: 8.0,
    bottom: 0.0,
    left: 0.0,
};
const BARE: &str = "No model is ready. Only ages, the colours of eyes and hair, people who are \
                    dead and the spelling of names were compared.";
const NONE: &str = "Nothing was found that says something else than the book.";

fn sure(own: Sure) -> &'static str {
    match own {
        Sure::Certain => "certain",
        Sure::Likely => "likely",
        Sure::Perhaps => "perhaps",
    }
}

fn sign(page: &Basis) -> &'static str {
    match page {
        Basis::Card(..) => "user",
        Basis::Note(_) => "globe",
        Basis::Chapter(_) => "book-open",
    }
}

pub fn act(act: Act) -> Message {
    Message::Do(Command::Check(act))
}

impl App {
    pub(crate) fn with_checks<'a>(
        &'a self,
        project: &'a Project,
        paper: Paper,
        content: impl Into<Element<'a>>,
        width: f32,
        room: f32,
    ) -> Element<'a> {
        let parts = column![container(content).height(Fill)];
        let Some(check) = self.check_of(paper) else {
            return parts.into();
        };
        let style = self.style;
        let is_wide = width >= WIDE * style.size / 14.0;
        let most = (room - PAGE).max(LEAST);
        let height = self.settings.checks.clamp(LEAST, most).round();
        let own = column![
            line(style),
            self.check_head(check, is_wide),
            line(style),
            match &check.work {
                Work::Book(proof) => self.check_rows(project, check, proof, is_wide),
                Work::Facts(claims) => self.claim_rows(check, claims, is_wide),
            }
        ];
        let own = container(own)
            .height(height)
            .width(Fill)
            .style(move |_| filled(style.sidebar));
        let edge = grip(style, height, Panel::Below, Message::ChecksAt);
        parts.push(edge).push(own).into()
    }

    fn check_head<'a>(&'a self, check: &'a Check, is_wide: bool) -> Element<'a> {
        let style = self.style;
        let seat = self.partner.seat.as_ref();
        let state = seat.map_or(String::new(), |seat| seat.check_state(check));
        let (button, many, other) = match &check.work {
            Work::Facts(claims) => {
                let (button, many) = self.claims_head(check, claims);
                (button, many, "Wikipedia")
            }
            Work::Book(_) => {
                let many = match (check.rows.len(), check.has_ended()) {
                    (0, false) => String::new(),
                    (0, true) => "none found".into(),
                    (many, _) => format!("{many} found"),
                };
                let (name, press) = if check.is_running() {
                    ("Stop", Act::Stop)
                } else {
                    ("Check again", Act::Again)
                };
                let button = text_button(style, name, Look::Outlined, Some(act(press)));
                (button.into(), many, "the book")
            }
        };
        let button = container(button).width(style.size * 8.0).align_x(Right);
        let name = format!("{} and {other}", check.name);
        let name = ended_strong(style, &name, style.text);
        let state = container(ended_small(style, &state, style.muted)).width(FillPortion(2));
        let many = container(small(style, many)).width(style.size * 6.0);
        let many = many.align_x(Right);
        let close = symbol_button(style, "x", "Close", false, Some(act(Act::Close)));
        let name = container(name).width(FillPortion(2));
        let band = |parts: Row<'a, Message>, height: f32| {
            container(parts.spacing(8).align_y(Center))
                .height(height)
                .center_y(height)
                .padding([0, 8])
        };
        if is_wide {
            return band(row![name, state, many, button, close], HEAD).into();
        }
        let second = band(row![state, many], style.size * 1.7);
        column![band(row![name, button, close], HEAD), second].into()
    }

    fn check_rows<'a>(
        &'a self,
        project: &'a Project,
        check: &'a Check,
        proof: &'a Proof,
        is_wide: bool,
    ) -> Element<'a> {
        let style = self.style;
        let found = proof.found();
        let mut rows = Column::new();
        let note = match &check.end {
            End::Bare => Some(BARE),
            End::Failed(why) => Some(why.as_str()),
            _ if check.is_running() || !check.rows.is_empty() => None,
            _ => Some(NONE),
        };
        rows = rows.push(note.map(|note| {
            let note = wrapped(style, note).color(style.muted);
            container(note).padding([10, 14])
        }));
        for (place, own) in &check.rows {
            let doubt = &found[*place];
            rows = rows.push(self.check_row(project, *place, doubt, own.as_ref(), is_wide));
        }
        scroll(style, rows.width(Fill)).height(Fill).into()
    }

    fn check_row<'a>(
        &'a self,
        project: &'a Project,
        place: usize,
        doubt: &'a Doubt,
        own: Option<&Range<usize>>,
        is_wide: bool,
    ) -> Element<'a> {
        let style = self.style;
        let quote = format!("\u{201c}{}\u{201d}", doubt.quote.trim());
        let (colour, state) = if own.is_some() {
            (style.text, sure(doubt.sure))
        } else {
            (style.muted, "changed")
        };
        let state = container(small(style, state)).width(style.size * 5.0);
        let quote = ended_strong(style, &quote, colour);
        let quote = row![quote, state.align_x(Right)].spacing(8).align_y(Center);
        let quote = row_button(style, quote, false, act(Act::Show(place)));
        let name = small(style, page_name(&project.book, &doubt.page));
        let name = clipped(name).width(style.size * 9.0).align_x(Right);
        let known = row![
            symbol(sign(&doubt.page), 16.0, style.muted),
            wrapped(style, doubt.known.as_str()).width(Fill),
            is_wide.then_some(name),
        ];
        let known = row_button(style, known.spacing(8), false, act(Act::Page(place)));
        let why = small(style, doubt.why.as_str()).wrapping(Wrapping::WordOrGlyph);
        let why = container(why).width(Fill).padding([0, 8]);
        let can_change = !matches!(doubt.page, Basis::Chapter(_));
        let change = can_change.then(|| act(Act::Change(place)));
        let buttons = row![
            text_button(
                style,
                "Not a mistake",
                Look::Outlined,
                Some(act(Act::Fine(place)))
            ),
            text_button(style, "Change the page", Look::Outlined, change),
        ];
        let whole = if is_wide {
            let buttons = container(buttons.spacing(6)).padding(SIDE);
            let foot = row![why, buttons].spacing(8).align_y(Center);
            column![quote, known, foot]
        } else {
            let buttons = container(buttons.spacing(6)).padding([4, 8]);
            column![quote, known, why, buttons]
        };
        column![container(whole.width(Fill)).padding(ROW), line(style)].into()
    }
}
