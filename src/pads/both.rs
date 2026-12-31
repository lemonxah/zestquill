use super::Take;
use crate::app::command::Command;
use crate::app::{App, Message};
use crate::kit::{
    Element, Look, SMALL, clipped, fade, filled, label, line, scroll, small, text_button, wrapped,
};
use crate::play::prose;
use crate::view::popups::{sheet, title};
use iced::widget::{column, container, row};
use iced::{Fill, Padding};
use quill_book::Book;
use quill_book::compare::compare;
use std::collections::BTreeSet;

const WIDTH: f32 = 860.0;
const AROUND: f32 = 21.0;
const LEAST: f32 = 9.0;
const BAR: f32 = 14.0;
const MOST: usize = 600;
const ABOUT: &str = "The passage was changed in the chapter while it was on the pad. Coloured \
                     paragraphs are not as they were when the passage was taken.";
const GONE: &str = "The passage is no longer in the chapter. The text of the pad goes in where it \
                    was.";
const UNDO: &str = "Undo brings the other version back.";

#[derive(Clone, Debug, Default, PartialEq)]
struct Side {
    text: String,
    is_new: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Both {
    pad: u32,
    rows: Vec<[Vec<Side>; 2]>,
    is_same: bool,
    is_gone: bool,
}

impl Both {
    pub fn of(book: &Book, id: u32) -> Option<Self> {
        let pad = book.pad(id)?;
        let own = pad.passage.as_ref()?;
        let now = book.passage_now(id)?;
        let taken: BTreeSet<&str> = own.text.split("\n\n").map(str::trim).collect();
        let side = |text: String| {
            let is_new = !taken.contains(text.as_str());
            Some(Side { text, is_new }).filter(|own| !own.text.is_empty())
        };
        let pairs = compare(&now, &pad.text);
        Some(Self {
            pad: id,
            is_same: pairs.iter().all(|pair| pair.is_same),
            is_gone: now.is_empty(),
            rows: pairs
                .chunk_by(|one, two| !one.is_same && !two.is_same)
                .map(|run| {
                    let left = run.iter().filter_map(|pair| side(pair.left.clone()));
                    let right = run.iter().filter_map(|pair| side(pair.right.clone()));
                    [left.collect(), right.collect()]
                })
                .collect(),
        })
    }

    pub fn is_same(&self) -> bool {
        self.is_same
    }
}

impl App {
    fn sides<'a>(&self, sides: &[Side]) -> Element<'a> {
        let style = self.style;
        let sides = sides.iter().map(|side| {
            let is_new = side.is_new;
            container(prose(style, &side.text, style.text))
                .padding([4, 10])
                .width(Fill)
                .style(move |_| {
                    if is_new {
                        filled(fade(style.mark, 0.22))
                    } else {
                        container::Style::default()
                    }
                })
                .into()
        });
        column(sides).spacing(style.size * 0.5).into()
    }

    pub(crate) fn both_sheet<'a>(&'a self, both: &'a Both) -> Element<'a> {
        let style = self.style;
        let halves = |left: Element<'a>, right: Element<'a>| {
            let half = |own: Element<'a>| container(own).width(Fill);
            let edge = Padding::ZERO.right(BAR);
            row![half(left), half(right)].spacing(BAR).padding(edge)
        };
        let name = |text: &'static str| clipped(label(style, text).font(style.strong)).into();
        let names = halves(name("In the chapter now"), name("On the pad"));
        let rows = both
            .rows
            .iter()
            .take(MOST)
            .map(|[left, right]| halves(self.sides(left), self.sides(right)).into());
        let rows = column(rows).spacing(style.size * 0.5);
        let is_long = both.rows.len() > MOST;
        let rest = is_long.then(|| small(style, "The rest is not shown."));
        let room = self.size_of(self.popup_at).height - style.size * AROUND;
        let rows = container(scroll(style, column![rows, rest].spacing(8)))
            .max_height(room.max(style.size * LEAST));
        let button = |name: &'static str, look: Look, take: Option<Take>| {
            let message = take.map(|take| Message::Do(Command::Take(take)));
            text_button(style, name, look, message).into()
        };
        let chapter = (!both.is_gone).then_some(Take::Chapter(both.pad));
        let buttons = halves(
            button("Take this onto the pad", Look::Outlined, chapter),
            button(
                "Put this into the chapter",
                Look::Primary,
                Some(Take::Pad(both.pad)),
            ),
        );
        let about = if both.is_gone { GONE } else { ABOUT };
        let about = wrapped(style, about).color(style.muted);
        let undo = small(style, UNDO).size(style.size * SMALL);
        let parts = column![
            title(style, "Two versions of this passage"),
            about,
            names,
            line(style),
            rows,
            line(style),
            buttons,
            undo,
        ];
        sheet(style, WIDTH, parts)
    }
}
