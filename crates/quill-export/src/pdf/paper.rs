use crate::wish::{Face, Trim};

pub const POINTS: f32 = 72.0;
pub const FEWEST: usize = 24;
pub const MOST: usize = 828;
const SLACK: f32 = 0.02;

const INSIDE: [(usize, f32); 5] = [
    (150, 0.375),
    (300, 0.5),
    (500, 0.625),
    (700, 0.75),
    (usize::MAX, 0.875),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Page {
    pub wide: f32,
    pub high: f32,
    pub inside: f32,
    pub outside: f32,
    pub top: f32,
    pub bottom: f32,
    pub size: f32,
    pub line: f32,
    pub lines: u16,
}

pub fn least_inside(pages: usize) -> f32 {
    let found = INSIDE.iter().find(|(most, _)| pages <= *most);
    found.map_or(INSIDE[4].1, |(_, inches)| *inches)
}

fn letters(face: Face) -> (f32, f32) {
    match face {
        Face::Garamond => (11.5, 15.0),
        Face::Libertinus => (10.75, 14.5),
        Face::Source => (10.0, 14.5),
    }
}

impl Page {
    fn new(inches: (f32, f32), sides: (f32, f32), ends: (f32, f32), face: (f32, f32)) -> Self {
        let (size, line) = face;
        let (wide, high) = (inches.0 * POINTS, inches.1 * POINTS);
        let top = ends.0 * POINTS;
        let room = high - top - ends.1 * POINTS;
        let lines = ((room + line - size) / line).floor().clamp(4.0, 99.0);
        let bottom = high - top - (lines * line - (line - size)) - SLACK;
        Self {
            wide,
            high,
            inside: sides.0 * POINTS,
            outside: sides.1 * POINTS,
            top,
            bottom,
            size,
            line,
            lines: lines as u16,
        }
    }

    pub fn print(trim: Trim, face: Face, pages: usize) -> Self {
        let inches = trim.inches();
        let inside = (least_inside(pages) + 0.25).max(0.7);
        let outside = 0.5 + (inches.0 - 5.0).clamp(0.0, 2.0) * 0.12;
        let ends = 0.75 + (inches.1 - 8.0).clamp(0.0, 3.0) * 0.1;
        Self::new(inches, (inside, outside), (ends, ends), letters(face))
    }

    pub fn screen(face: Face) -> Self {
        let (size, line) = letters(face);
        Self::new(
            (6.0, 8.5),
            (0.75, 0.75),
            (0.8, 0.8),
            (size + 0.75, line + 1.0),
        )
    }

    pub fn width(&self) -> f32 {
        self.wide - self.inside - self.outside
    }

    pub fn sink(&self) -> u16 {
        (self.lines * 28 / 100).max(3)
    }
}

pub fn guess(words: usize, page: &Page) -> usize {
    let letters_in_line = page.width() / (page.size * 0.41);
    let words_in_page = letters_in_line * f32::from(page.lines) / 6.3;
    (words as f32 / words_in_page.max(20.0)) as usize + 8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_thick_book_gets_a_wide_inner_margin() {
        assert_eq!(least_inside(24), 0.375);
        assert_eq!(least_inside(150), 0.375);
        assert_eq!(least_inside(151), 0.5);
        assert_eq!(least_inside(501), 0.75);
        assert_eq!(least_inside(828), 0.875);
        for trim in Trim::NAMED {
            for pages in [24, 150, 300, 500, 700, 828] {
                let page = Page::print(trim, Face::Garamond, pages);
                assert!(page.inside >= least_inside(pages) * POINTS);
                assert!(page.outside >= 0.375 * POINTS);
                assert!(page.width() > 3.2 * POINTS);
            }
        }
    }

    #[test]
    fn the_lines_fill_the_page_exactly() {
        for face in [Face::Garamond, Face::Libertinus, Face::Source] {
            for trim in Trim::NAMED {
                let page = Page::print(trim, face, 200);
                let room = page.high - page.top - page.bottom;
                let lines = (room + page.line - page.size) / page.line;
                assert!((lines - f32::from(page.lines)).abs() < 0.01);
                assert!(page.bottom < page.top + page.line + 0.1);
                assert!((28..=42).contains(&page.lines), "{}", page.lines);
            }
        }
    }
}
