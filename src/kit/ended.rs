use super::{Element, SMALL, Style};
use crate::app::Message;
use iced::advanced::graphics::text::Paragraph;
use iced::advanced::text::{Alignment, Hit, LineHeight, Paragraph as _, Renderer as _};
use iced::advanced::text::{Shaping, Text, Wrapping};
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Layout, Widget, layout, mouse, renderer};
use iced::alignment::Vertical;
use iced::{Color, Font, Length, Point, Rectangle, Size};

const DOTS: &str = "\u{2026}";

#[derive(Clone, PartialEq)]
struct Words {
    text: String,
    size: f32,
    font: Font,
}

struct Ended {
    words: Words,
    colour: Color,
}

#[derive(Default)]
struct State {
    known: Option<(Words, f32)>,
    paragraph: Paragraph,
}

pub fn ended<'a>(style: Style, text: &str, colour: Color) -> Element<'a> {
    of_size(text, style.size, style.font, colour)
}

pub fn ended_strong<'a>(style: Style, text: &str, colour: Color) -> Element<'a> {
    of_size(text, style.size, style.strong, colour)
}

pub fn ended_small<'a>(style: Style, text: &str, colour: Color) -> Element<'a> {
    of_size(text, style.size * SMALL, style.font, colour)
}

fn of_size<'a>(text: &str, size: f32, font: Font, colour: Color) -> Element<'a> {
    let words = Words {
        text: text.replace('\n', " "),
        size,
        font,
    };
    Element::new(Ended { words, colour })
}

fn drawn(words: &Words, text: &str) -> Paragraph {
    Paragraph::with_text(Text {
        content: text,
        bounds: Size::INFINITE,
        size: words.size.into(),
        line_height: LineHeight::default(),
        font: words.font,
        align_x: Alignment::Default,
        align_y: Vertical::Top,
        shaping: Shaping::default(),
        wrapping: Wrapping::None,
    })
}

fn within(words: &Words, most: f32) -> (String, Paragraph) {
    let whole = drawn(words, &words.text);
    if whole.min_width() <= most + 0.5 {
        return (words.text.clone(), whole);
    }
    let room = (most - drawn(words, DOTS).min_width()).max(0.0);
    let middle = Point::new(room, whole.min_height() / 2.0);
    let mut end = match whole.hit_test(middle) {
        Some(Hit::CharOffset(end)) => end.min(words.text.len()),
        None => 0,
    };
    loop {
        while !words.text.is_char_boundary(end) {
            end -= 1;
        }
        let text = format!("{}{DOTS}", words.text[..end].trim_end());
        let paragraph = drawn(words, &text);
        if end == 0 || paragraph.min_width() <= most + 0.5 {
            return (text, paragraph);
        }
        end -= 1;
    }
}

impl Widget<Message, iced::Theme, iced::Renderer> for Ended {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        _renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let most = limits.max().width;
        let state = tree.state.downcast_mut::<State>();
        let known = state.known.as_ref();
        if !known.is_some_and(|(words, width)| *words == self.words && *width == most) {
            state.paragraph = within(&self.words, most).1;
            state.known = Some((self.words.clone(), most));
        }
        let own = state.paragraph.min_bounds();
        layout::Node::new(limits.resolve(Length::Fill, Length::Shrink, own))
    }

    fn operate(
        &mut self,
        _tree: &mut Tree,
        layout: Layout<'_>,
        _renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        if !self.words.text.is_empty() {
            operation.text(None, layout.bounds(), &self.words.text);
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        _theme: &iced::Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<State>();
        let Some(seen) = layout.bounds().intersection(viewport) else {
            return;
        };
        let at = layout.bounds().position();
        renderer.fill_paragraph(&state.paragraph, at, self.colour, seen);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_that_is_too_long_ends_with_dots_inside_its_place() {
        let words = |text: &str| Words {
            text: text.into(),
            size: 14.0,
            font: Font::DEFAULT,
        };
        let long = words("The landing is empty. Only the rope moves, says Søren the Ä\u{308}lder.");
        assert_eq!(within(&long, 2000.0).0, long.text);
        for most in 0..60 {
            let most = most as f32 * 8.0;
            let (text, paragraph) = within(&long, most);
            let start = text.strip_suffix(DOTS);
            assert!(long.text.starts_with(start.unwrap_or(&text)), "{text}");
            assert!(paragraph.min_width() <= most + 0.5 || text == DOTS);
        }
        assert!(within(&long, 200.0).0.len() > 20);
        assert_eq!(within(&words(""), 0.0).0, "");
    }
}
