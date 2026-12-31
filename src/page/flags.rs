use super::widget::fill;
use super::{Page, Paint};
use iced::advanced::mouse::Cursor;
use iced::advanced::text::{self, Renderer as _};
use iced::{Font, Pixels, Point, Rectangle, Size, alignment};

const LEAST: f32 = 5.0;
const MOST: f32 = 15.0;
const LETTER: f32 = 0.56;
const LETTERS: usize = 4;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flag {
    pub pad: u32,
    pub name: String,
    pub sheet: usize,
    pub para: usize,
    pub is_after: bool,
    pub is_on: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gap {
    pub sheet: usize,
    pub para: usize,
    pub is_after: bool,
    pub y: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tab {
    pub pad: u32,
    pub name: String,
    pub is_on: bool,
    pub line: Rectangle,
    pub place: Rectangle,
}

impl Tab {
    pub(super) fn draw(self, renderer: &mut iced::Renderer, paint: &Paint) {
        let place = self.place;
        let ground = if self.is_on {
            paint.flag_on
        } else {
            paint.flag
        };
        fill(renderer, self.line, paint.caret, 0.0);
        fill(renderer, place, ground, 3.0);
        let edge = Rectangle {
            width: 2.0,
            ..place
        };
        fill(renderer, edge, paint.caret, 1.0);
        let label = text::Text {
            content: self.name,
            bounds: Size::new(place.width, place.height),
            size: Pixels(paint.size),
            line_height: text::LineHeight::default(),
            font: Font::DEFAULT,
            align_x: text::Alignment::Left,
            align_y: alignment::Vertical::Center,
            shaping: text::Shaping::Advanced,
            wrapping: text::Wrapping::None,
        };
        let at = Point::new(place.x + paint.size * 0.5, place.center_y());
        renderer.fill_text(label, at, paint.text, place);
    }
}

fn cut(name: &str, room: f32, letter: f32) -> String {
    let most = (room / letter).max(1.0) as usize;
    if name.chars().count() <= most {
        return name.to_owned();
    }
    if most < LETTERS {
        return String::new();
    }
    let short: String = name.chars().take(most.saturating_sub(1)).collect();
    format!("{}\u{2026}", short.trim_end())
}

impl Page {
    pub fn gap(&self, y: f32) -> Option<Gap> {
        let mut flow = self.flow.borrow_mut();
        let seen = flow.seen(&self.pages, &self.tints);
        let under = seen.iter().find(|own| own.top + own.laid.height > y);
        let own = under.or(seen.last())?;
        let paras = self.pages.sheets[own.sheet].paras.len();
        let bottom = own.top + own.laid.height;
        if own.para == 0 && paras > 1 {
            let next = seen.iter();
            let mut next = next.filter(|next| (next.sheet, next.para) == (own.sheet, 1));
            let y = next.next().map_or(bottom, |next| next.top);
            return Some(Gap {
                sheet: own.sheet,
                para: 1,
                is_after: false,
                y,
            });
        }
        let is_after = y > own.top + own.laid.height / 2.0;
        Some(Gap {
            sheet: own.sheet,
            para: own.para,
            is_after,
            y: if is_after { bottom } else { own.top },
        })
    }

    pub(super) fn aim(&self, bounds: Rectangle, cursor: Cursor) -> Option<Rectangle> {
        let point = cursor.position_over(bounds).filter(|_| self.is_aiming)?;
        let gap = self.gap(point.y - bounds.y)?;
        let frame = self.flow.borrow().frame;
        Some(Rectangle {
            x: bounds.x + frame.left - frame.side * 0.5,
            y: (bounds.y + gap.y).round() - 1.0,
            width: frame.width + frame.side,
            height: 2.0,
        })
    }

    pub(super) fn tabs(&self, bounds: Rectangle, bar: f32, size: f32) -> Vec<Tab> {
        if self.flags.is_empty() {
            return Vec::new();
        }
        let mut flow = self.flow.borrow_mut();
        let seen = flow.seen(&self.pages, &self.tints);
        let frame = flow.frame;
        let text = bounds.x + frame.left + frame.width;
        let edge = text + frame.side;
        let last = bounds.x + bounds.width - bar - 4.0;
        let is_outside = last - edge >= size * LEAST;
        let (x, room) = if is_outside {
            (edge - 1.0, last - edge)
        } else {
            (text + 6.0, frame.side - 8.0)
        };
        let (height, inset) = ((size * 1.7).round(), size * 0.5);
        let mut tabs: Vec<Tab> = Vec::new();
        for flag in &self.flags {
            let own = seen
                .iter()
                .find(|own| (own.sheet, own.para) == (flag.sheet, flag.para));
            let Some(own) = own else {
                continue;
            };
            let y = if flag.is_after {
                own.top + own.laid.height
            } else {
                own.top
            };
            let y = (bounds.y + y).round();
            let wide = room.min(size * MOST);
            let name = cut(&flag.name, wide - inset * 2.0, size * LETTER);
            let own = name.chars().count() as f32 * size * LETTER + inset * 2.0 + 4.0;
            let first = y - (height / 2.0).round();
            let below = tabs.last().map_or(first, |tab: &Tab| {
                first.max(tab.place.y + tab.place.height + 2.0)
            });
            tabs.push(Tab {
                pad: flag.pad,
                name,
                is_on: flag.is_on,
                line: Rectangle {
                    x: text + 4.0,
                    y,
                    width: (x - text - 4.0).max(0.0),
                    height: 1.0,
                },
                place: Rectangle {
                    x,
                    y: below,
                    width: own.min(wide),
                    height,
                },
            });
        }
        tabs
    }
}

#[cfg(test)]
mod tests {
    use super::cut;

    #[test]
    fn a_long_name_is_cut_to_the_room() {
        assert_eq!(cut("Pad 1", 60.0, 7.0), "Pad 1");
        assert_eq!(cut("The road north", 60.0, 7.0), "The roa\u{2026}");
        assert_eq!(cut("The road", 21.0, 7.0), "");
    }
}
