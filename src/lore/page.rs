use super::marks::{GROUPS, of_group};
use super::{FOOT, Message, PAGE, Phase};
use crate::app::{self, App};
use crate::kit::{
    Element, Look, SMALL, clipped, filled, heading, label, line, muted, scroll, small,
    symbol_button, wrapped,
};
use crate::view::list::{number, words as words_of};
use iced::widget::{button, column, container, progress_bar, row, space, text};
use iced::{Background, Border, Center, Fill, Padding, Right};
use std::time::Duration;

const HEAD: f32 = 44.0;
const TALL: f32 = 56.0;
const WIDTH: f32 = 42.0;
const NOTE: &str = "This page can be closed. Reading goes on while you write. The role play \
                    always goes first, and while a game runs the model waits.";

fn left(time: Duration) -> String {
    match time.as_secs() {
        0..=90 => "about a minute left".into(),
        seconds if seconds < 5400 => format!("about {} minutes left", seconds.div_ceil(60)),
        seconds => format!("about {} hours left", seconds.div_ceil(3600)),
    }
}

impl App {
    pub(crate) fn lore_page(&self) -> Element<'_> {
        let style = self.style;
        let close = Some(app::Message::Lore(Message::Hide));
        let close = symbol_button(style, "x", "Close (Escape)", false, close);
        let head = row![heading(style, "Import lore"), space().width(Fill), close]
            .align_y(Center)
            .height(HEAD)
            .padding([0, 12]);
        let (body, foot) = match self.reader.phase() {
            Phase::Choose => (self.lore_choose(), self.lore_choose_foot()),
            Phase::Read => (self.lore_reads(), self.lore_reads_foot()),
            Phase::Review => (self.lore_review(), self.lore_review_foot()),
        };
        let foot = container(foot)
            .id(FOOT)
            .center_y(TALL)
            .width(Fill)
            .padding([0, 16]);
        let parts = column![
            head,
            line(style),
            container(body).width(Fill).height(Fill),
            line(style),
            foot
        ];
        container(parts)
            .id(PAGE)
            .width(Fill)
            .height(Fill)
            .style(move |_| filled(style.background))
            .into()
    }

    pub(crate) fn lore_button(&self) -> Element<'_> {
        let style = self.style;
        let colour = if self.reader.is_waiting() {
            style.accent
        } else {
            style.text
        };
        let name = text("Import lore")
            .size(style.size * SMALL)
            .font(style.font)
            .wrapping(text::Wrapping::None)
            .color(colour);
        let message = app::Message::Do(app::command::Command::Lore);
        button(name)
            .padding([5, 8])
            .on_press(message)
            .style(move |_, status| crate::kit::button_style(style, Look::Flat, status))
            .into()
    }

    pub(super) fn away_button(&self) -> Element<'_> {
        let style = self.style;
        let (name, look) = match (self.reader.is_taken, self.reader.doomed.is_some()) {
            (true, _) => ("Another text", Look::Outlined),
            (false, true) => ("Press again", Look::Danger),
            (false, false) => ("Throw away", Look::Outlined),
        };
        let name = label(style, name).width(Fill).align_x(Center);
        let name = name.color(match look {
            Look::Danger => style.background,
            _ => style.text,
        });
        button(name)
            .padding([6, 8])
            .width(style.size * 9.0)
            .on_press(app::Message::Lore(Message::Away))
            .style(move |_, status| crate::kit::button_style(style, look, status))
            .into()
    }

    fn reads_state(&self) -> String {
        let reader = &self.reader;
        if let Some(trouble) = &reader.trouble {
            return trouble.clone();
        }
        if !reader.is_on {
            return "Stopped. What was read so far is kept, also when the program is closed."
                .into();
        }
        match &reader.waits {
            Some(game) => format!("Waits until \u{201c}{game}\u{201d} has ended"),
            None if reader.asked.is_none() => "Waits for the role play".into(),
            None => "Reads".into(),
        }
    }

    fn lore_reads(&self) -> Element<'_> {
        let style = self.style;
        let reader = &self.reader;
        let Some(lore) = &reader.lore else {
            return space().into();
        };
        let (done, all) = lore.progress();
        let (part, parts) = lore.parts();
        let bar = progress_bar(0.0..=all as f32, done as f32)
            .girth(8)
            .style(move |_| progress_bar::Style {
                background: Background::Color(style.hover),
                bar: Background::Color(style.accent),
                border: Border {
                    radius: 4.0.into(),
                    ..Border::default()
                },
            });
        let time = reader.pace.left(all - done).filter(|_| reader.is_on);
        let time = time.map(left).unwrap_or_default();
        let place = format!("Part {} of {parts}", (part + 1).min(parts.max(1)));
        let place = row![
            clipped(label(style, place)),
            container(muted(style, time))
                .width(style.size * 14.0)
                .align_x(Right),
        ];
        let colour = if reader.trouble.is_some() {
            style.warning
        } else {
            style.muted
        };
        let state = container(wrapped(style, self.reads_state()).color(colour))
            .height(style.size * 2.8)
            .clip(true)
            .width(Fill);
        let counts = GROUPS.iter().enumerate().map(|(place, group)| {
            let count = number(of_group(lore, place).count());
            row![
                clipped(label(style, group.name)),
                container(label(style, count))
                    .width(style.size * 4.0)
                    .align_x(Right),
            ]
            .height(style.size * 1.7)
            .into()
        });
        let parts = column![
            space().height(20),
            place,
            bar,
            state,
            small(style, "Found so far").font(style.strong),
            column(counts),
            wrapped(style, NOTE)
                .size(style.size * SMALL)
                .color(style.muted),
        ];
        let parts = parts.spacing(10).max_width(style.size * WIDTH);
        let parts = container(parts).center_x(Fill).padding(Padding {
            bottom: 12.0,
            ..Padding::new(0.0).horizontal(24)
        });
        scroll(style, parts).width(Fill).height(Fill).into()
    }

    fn lore_reads_foot(&self) -> Element<'_> {
        let style = self.style;
        let words = self.reader.sum.words;
        let (name, message) = if self.reader.is_on {
            ("Stop", Message::Halt)
        } else {
            ("Go on", Message::GoOn)
        };
        let name = label(style, name).width(Fill).align_x(Center);
        let look = Look::Outlined;
        let go = button(name)
            .padding([6, 8])
            .width(style.size * 7.0)
            .on_press(app::Message::Lore(message))
            .style(move |_, status| crate::kit::button_style(style, look, status));
        row![
            container(muted(style, words_of(words))).width(Fill),
            self.away_button(),
            go,
        ]
        .spacing(8)
        .align_y(Center)
        .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_time_is_told_in_plain_words() {
        let told = |seconds: u64| left(Duration::from_secs(seconds));
        assert_eq!(told(20), "about a minute left");
        assert_eq!(told(610), "about 11 minutes left");
        assert_eq!(told(9000), "about 3 hours left");
    }
}
