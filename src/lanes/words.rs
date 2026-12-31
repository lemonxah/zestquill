use iced::advanced::text::{self, Paragraph as _};
use iced::widget::text::{LineHeight, Shaping, Wrapping};
use iced::{Font, Pixels, Size, alignment};
use std::cell::RefCell;
use std::collections::HashMap;

type Paragraph = <iced::Renderer as text::Renderer>::Paragraph;

const MOST: usize = 20_000;
const DOTS: char = '\u{2026}';

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Face {
    pub font: Font,
    pub size: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Broken {
    pub rows: Vec<(String, f32)>,
    pub is_whole: bool,
}

#[derive(Default)]
pub struct Words {
    known: RefCell<HashMap<(String, Font, u32), f32>>,
}

fn measured(text: &str, face: Face) -> f32 {
    let paragraph = Paragraph::with_text(text::Text {
        content: text,
        bounds: Size::INFINITE,
        size: Pixels(face.size),
        line_height: LineHeight::default(),
        font: face.font,
        align_x: text::Alignment::Left,
        align_y: alignment::Vertical::Top,
        shaping: Shaping::Advanced,
        wrapping: Wrapping::None,
    });
    paragraph.min_width()
}

impl Words {
    pub fn wide(&self, text: &str, face: Face) -> f32 {
        let key = (text.to_owned(), face.font, face.size.to_bits());
        let mut known = self.known.borrow_mut();
        if known.len() > MOST {
            known.clear();
        }
        *known.entry(key).or_insert_with(|| measured(text, face))
    }

    fn shortened(&self, text: &str, face: Face, wide: f32) -> Option<(String, f32)> {
        let mut text = text.to_owned();
        loop {
            let own = format!("{}{DOTS}", text.trim_end());
            let long = self.wide(&own, face);
            if long <= wide {
                return Some((own, long));
            }
            let part = (wide / long).min(0.95);
            let keep = (text.chars().count() as f32 * part) as usize;
            if keep == 0 {
                return None;
            }
            text = text.chars().take(keep).collect();
        }
    }

    pub fn broken(&self, text: &str, face: Face, wide: f32, most: usize) -> Broken {
        let mut rows: Vec<(String, f32)> = Vec::new();
        let gap = self.wide("n n", face) - self.wide("nn", face);
        let mut words = text.split_whitespace();
        let mut rest = words.next();
        while let Some(word) = rest {
            let long = self.wide(word, face);
            let room = rows.last().map_or(0.0, |(_, taken)| wide - taken - gap);
            if long <= room
                && let Some((row, taken)) = rows.last_mut()
            {
                row.push(' ');
                row.push_str(word);
                *taken += gap + long;
            } else if long <= wide && rows.len() < most {
                rows.push((word.to_owned(), long));
            } else {
                let is_new = rows.len() < most;
                let start = if is_new { None } else { rows.pop() };
                let start = start.map(|(row, _)| row + " ").unwrap_or_default();
                rows.extend(self.shortened(&(start + word), face, wide));
                return Broken {
                    rows,
                    is_whole: false,
                };
            }
            rest = words.next();
        }
        Broken {
            rows,
            is_whole: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_broken_and_shortened_to_the_room_it_has() {
        let words = Words::default();
        let face = Face {
            font: Font::DEFAULT,
            size: 12.0,
        };
        let name = "Mara finds out who sent the letter and burns it";
        let whole = words.broken(name, face, 1000.0, 1);
        assert_eq!((whole.rows.len(), whole.is_whole), (1, true));
        assert!((words.wide(name, face) - whole.rows[0].1).abs() < 2.0);
        for wide in [200.0, 90.0, 40.0, 12.0] {
            for most in 1..4 {
                let own = words.broken(name, face, wide, most);
                assert!(own.rows.len() <= most && !own.is_whole || own.is_whole);
                assert!(own.rows.iter().all(|(_, long)| *long <= wide), "{own:?}");
                for (row, _) in &own.rows {
                    assert!(words.wide(row, face) <= wide + 1.0, "{row}");
                }
            }
        }
        assert!(words.broken(name, face, 90.0, 2).rows[1].0.ends_with(DOTS));
        assert!(words.broken(name, face, 1.0, 2).rows.is_empty());
        assert!(words.broken("", face, 50.0, 2).is_whole);
    }
}
