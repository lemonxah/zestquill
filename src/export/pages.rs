use super::{Message, Press, Shown};
use crate::app::project::Project;
use crate::app::{self, App};
use crate::kit::{Element, clipped, filled, label, line, range, scroll, small, symbol_button};
use iced::widget::text::Wrapping;
use iced::widget::{column, container, image, mouse_area, row, sensor, space};
use iced::{Border, Center, Color, ContentFit, Fill, Size};
use quill_export::{Choice, Kind};

const EDGE: f32 = 18.0;
const SEAM: f32 = 1.0;
const LEAST: f32 = 40.0;
const SHARE: f32 = 0.8;
const FOOT: f32 = 40.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fit {
    pub wide: f32,
    pub high: f32,
    pub is_double: bool,
}

impl Fit {
    pub fn new((room, scale): (Size, f32), shape: f32, can_double: bool) -> Self {
        let shape = shape.max(0.1);
        let (most, high) = (room.width - 2.0 * EDGE, room.height - 2.0 * EDGE);
        let single = (high / shape).min(most).max(LEAST);
        let half = ((most - SEAM) / 2.0).min(single);
        let is_double = can_double && half >= single * SHARE;
        let wide = if is_double { half } else { single };
        let even = |size: f32| (size * scale / 2.0).floor() * 2.0 / scale;
        Self {
            wide: even(wide),
            high: even(even(wide) * shape),
            is_double,
        }
    }

    pub fn pixels(&self, scale: f32) -> (u32, u32) {
        let own = |size: f32| (size * scale).round() as u32;
        (own(self.wide), own(self.high))
    }

    pub fn spread(&self, page: usize, count: usize) -> Vec<Option<usize>> {
        if !self.is_double {
            return vec![Some(page)];
        }
        let right = page + page % 2;
        vec![right.checked_sub(1), Some(right).filter(|own| *own < count)]
    }

    pub fn beside(&self, page: usize, count: usize, is_back: bool) -> usize {
        let by = if self.is_double { 2 } else { 1 };
        if is_back {
            page.saturating_sub(by)
        } else {
            (page + by).min(count.saturating_sub(1))
        }
    }

    pub fn around(&self, page: usize, count: usize) -> Vec<usize> {
        let next = self.beside(page, count, false);
        let before = self.beside(page, count, true);
        let mut places = Vec::new();
        for page in [page, next, before] {
            for own in self.spread(page, count).into_iter().flatten() {
                if !places.contains(&own) {
                    places.push(own);
                }
            }
        }
        places
    }
}

fn named(spread: &[Option<usize>], count: usize) -> String {
    let pages: Vec<usize> = spread.iter().flatten().map(|page| page + 1).collect();
    match pages[..] {
        [left, right] => format!("Pages {left}\u{2013}{right} of {count}"),
        [page] => format!("Page {page} of {count}"),
        _ => String::new(),
    }
}

fn word(kind: Kind) -> &'static str {
    match kind {
        Kind::Epub => "About like this. The e-reader sets the font, the size and the pages.",
        Kind::WordSubmission | Kind::Word | Kind::OpenDocument => {
            "About like this. The writing program makes the pages itself."
        }
        Kind::Html => "About like this. A browser shows one long page.",
        Kind::Markdown | Kind::Text => "The beginning of the file.",
        Kind::Print | Kind::Screen | Kind::Submission => "",
    }
}

impl App {
    fn paper<'a>(&self, press: &Press, page: Option<usize>, fit: Fit) -> Element<'a> {
        let edge = self.style.border;
        let empty = || space().width(fit.wide).height(fit.high);
        let Some(page) = page else {
            return empty().into();
        };
        let own: Element = match press.pictures.get(&page) {
            Some(picture) => image(picture.handle.clone())
                .width(fit.wide)
                .height(fit.high)
                .content_fit(ContentFit::Fill)
                .into(),
            None => empty().into(),
        };
        container(own)
            .style(move |_| container::Style {
                border: Border {
                    color: edge,
                    width: 1.0,
                    ..Border::default()
                },
                ..filled(Color::WHITE)
            })
            .into()
    }

    fn sheets<'a>(&'a self, press: &'a Press, kind: Kind) -> Element<'a> {
        let style = self.style;
        if let Shown::Text(text) = &press.shown {
            let text = label(style, text.as_str())
                .wrapping(Wrapping::WordOrGlyph)
                .width(Fill);
            return scroll(style, container(text).padding([20, 28]))
                .height(Fill)
                .into();
        }
        let (Some(fit), Shown::Pages(pages)) = (press.fit(kind), &press.shown) else {
            return space().into();
        };
        let spread = fit.spread(press.page, pages.count());
        let papers = spread.iter().map(|page| self.paper(press, *page, fit));
        row(papers).spacing(SEAM).into()
    }

    fn press_room<'a>(&'a self, press: &'a Press, kind: Kind) -> Element<'a> {
        let style = self.style;
        let number = self.count;
        let to = move |room| app::Message::Export(number, Message::Room(room));
        let room = container(self.sheets(press, kind))
            .id(crate::view::PRESS)
            .center(Fill)
            .clip(true);
        let room = sensor(room).on_show(to).on_resize(to);
        let room = mouse_area(room)
            .on_scroll(move |delta| app::Message::Export(number, Message::Wheel(delta)));
        let word = match &press.fault {
            Some(fault) => small(style, fault.as_str()).color(style.danger),
            None => small(style, word(kind)),
        };
        let word = clipped(word.align_x(Center).width(Fill))
            .padding([0, 12])
            .height(style.size * 1.6);
        let desk = style.paint().desk;
        container(column![room, word])
            .height(Fill)
            .style(move |_| filled(desk))
            .into()
    }

    pub(crate) fn press_pages<'a>(&'a self, project: &'a Project) -> Element<'a> {
        let style = self.style;
        let Some(press) = &self.press else {
            return space().into();
        };
        let kind = Choice::read(&project.book.export).format;
        let number = self.count;
        let to = move |message: Message| app::Message::Export(number, message);
        let open = match (&press.shown, press.fit(kind)) {
            (Shown::Pages(pages), Some(fit)) => Some((fit, pages.count())),
            _ => None,
        };
        let name = open.map(|(fit, count)| named(&fit.spread(press.page, count), count));
        let name = name.unwrap_or_default();
        let turn = |name: &str, hint: &'static str, is_back: bool| {
            let is_end = open.is_none_or(|(fit, count)| {
                let next = fit.beside(press.page, count, is_back);
                fit.spread(next, count) == fit.spread(press.page, count)
            });
            let message = (!is_end).then(|| to(Message::Turn(is_back)));
            symbol_button(style, name, hint, false, message)
        };
        let last = open.map_or(0, |(_, count)| count.saturating_sub(1));
        let place = press.page.min(last) as f32;
        let slider = range(style, 0.0..=last as f32, place, 1.0, move |page| {
            to(Message::Page(page as usize))
        });
        let state = press.lay.as_ref().map(|lay| {
            let part = lay.part() * 100.0;
            format!("Making the pages \u{2026} {part:.0} %")
        });
        let state = small(style, state.unwrap_or_default());
        let foot = row![
            turn("chevron-left", "The page before", true),
            container(slider).width(Fill).padding([0, 6]),
            turn("chevron-right", "The next page", false),
            container(small(style, name)).width(style.size * 10.5),
            container(state).width(style.size * 13.0),
        ]
        .spacing(4)
        .align_y(Center)
        .padding([0, 12])
        .height(FOOT);
        let foot = container(foot).style(move |_| filled(style.sidebar));
        column![self.press_room(press, kind), line(style), foot].into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_printed_book_lies_open_with_the_first_page_at_the_right() {
        let fit = Fit::new((Size::new(1000.0, 700.0), 1.5), 1.5, true);
        assert!(fit.is_double);
        assert!(fit.high <= 700.0 - 2.0 * EDGE + 1.0);
        let (wide, high) = fit.pixels(1.5);
        assert_eq!((wide % 2, high % 2), (0, 0));
        assert_eq!(fit.spread(0, 9), [None, Some(0)]);
        assert_eq!(fit.spread(3, 9), [Some(3), Some(4)]);
        assert_eq!(fit.spread(7, 8), [Some(7), None]);
        assert_eq!(fit.beside(0, 9, false), 2);
        assert_eq!(fit.beside(1, 9, true), 0);
        assert_eq!(fit.around(3, 9), [3, 4, 5, 6, 1, 2]);
        assert_eq!(named(&fit.spread(3, 9), 9), "Pages 4\u{2013}5 of 9");
        assert_eq!(named(&fit.spread(0, 9), 9), "Page 1 of 9");
    }

    #[test]
    fn one_page_stands_alone_when_two_would_be_too_small() {
        let room = (Size::new(560.0, 700.0), 1.0);
        assert!(!Fit::new(room, 1.5, true).is_double);
        assert!(!Fit::new((Size::new(2000.0, 700.0), 1.0), 1.5, false).is_double);
        let small = Fit::new((Size::new(10.0, 10.0), 1.0), 1.5, true);
        assert!(small.wide >= LEAST && small.high.is_finite());
        assert_eq!(Fit::new(room, 1.5, false).around(0, 1), [0]);
    }
}
