use super::Style;
use iced::Size;
use iced::advanced::graphics::text::Paragraph;
use iced::advanced::text::{Alignment, LineHeight, Paragraph as _, Shaping, Text, Wrapping};
use iced::alignment::Vertical;

fn width(style: Style, words: &str) -> f32 {
    let text = Text {
        content: words,
        bounds: Size::INFINITE,
        size: style.size.into(),
        line_height: LineHeight::default(),
        font: style.font,
        align_x: Alignment::Default,
        align_y: Vertical::Top,
        shaping: Shaping::default(),
        wrapping: Wrapping::None,
    };
    Paragraph::with_text(text).min_bounds().width
}

pub fn fit(style: Style, words: &str, most: f32) -> String {
    if width(style, words) <= most {
        return words.into();
    }
    let ends: Vec<usize> = words.char_indices().map(|(place, _)| place).collect();
    let short = |many: usize| {
        let start = ends.get(many).map_or(words, |end| &words[..*end]);
        format!("{}\u{2026}", start.trim_end())
    };
    let (mut fits, mut above) = (0, ends.len());
    while above - fits > 1 {
        let middle = usize::midpoint(fits, above);
        if width(style, &short(middle)) <= most {
            fits = middle;
        } else {
            above = middle;
        }
    }
    short(fits)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_name_ends_with_dots_where_the_place_ends() {
        let style = Style::new(true, 15.0);
        let name = "What does Mara know about the letter?";
        assert_eq!(fit(style, name, 1000.0), name);
        let short = fit(style, name, 120.0);
        assert!(short.ends_with('\u{2026}') && short.starts_with("What does"));
        assert!(width(style, &short) <= 120.0);
        assert_eq!(fit(style, name, 0.0), "\u{2026}");
        assert_eq!(fit(style, "", 0.0), "");
    }
}
