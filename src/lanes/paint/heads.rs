use super::{DASH, rounded, solid, text};
use crate::lanes::board::{Board, Label};
use crate::lanes::words::Words;
use crate::look::fade;
use iced::widget::canvas::{Frame, Geometry, LineDash, Path, Stroke};
use iced::{Point, Rectangle, Renderer, Size};
use quill_book::lanes::{Column, Row};

const HERE: &str = "You are here";
const SWATCH: f32 = 24.0;
const SIDE: f32 = 12.0;
const LEAST: f32 = 26.0;

impl Board {
    fn plain(&self, words: &Words, name: &str, place: Rectangle, is_strong: bool) -> Label {
        let face = self.face(is_strong);
        let most = ((place.height / self.row()) as usize).clamp(1, 2);
        let text = words.broken(name, face, place.width, most);
        let high = text.rows.len() as f32 * self.row();
        let y = (place.center_y() - high / 2.0).round();
        Label {
            text,
            face,
            place: Rectangle {
                y,
                height: high,
                ..place
            },
        }
    }

    fn column(
        &self,
        frame: &mut Frame,
        words: &Words,
        column: &Column,
        is_here: bool,
        free: f32,
    ) -> f32 {
        let (sight, style) = (self.sight, self.style);
        let from = sight.x(column.from);
        let place = Rectangle {
            x: from + 7.0,
            y: sight.strip(),
            width: column.wide * sight.scale() - 12.0,
            height: sight.head() - sight.strip(),
        };
        let colour = if is_here { style.text } else { style.muted };
        let title = match column.title.as_str() {
            "" => "\u{2013}",
            title => title,
        };
        if place.width >= LEAST * 2.0 {
            let mut label = self.plain(words, title, place, is_here);
            let rows = label.text.rows.iter();
            let wide = rows.map(|(_, wide)| *wide).fold(0.0, f32::max);
            let end = place.x + place.width;
            label.place.x = place.x.max((sight.names() + 7.0).min(end - wide));
            text(frame, self, &label, colour);
            return end;
        }
        let face = self.face(is_here);
        let wide = words.wide(&column.short, face);
        let x = (place.center_x() - wide / 2.0).round();
        if column.short.is_empty() || x < free + 5.0 {
            return free;
        }
        let place = Rectangle {
            x,
            width: wide + 1.0,
            ..place
        };
        let label = self.plain(words, &column.short, place, is_here);
        text(frame, self, &label, colour);
        x + wide
    }

    fn head(&self, frame: &mut Frame, words: &Words) {
        let (sight, style) = (self.sight, self.style);
        let (high, wide) = (sight.head(), sight.size.width);
        frame.fill_rectangle(Point::ORIGIN, Size::new(wide, high), style.sidebar);
        let seen = sight.seen();
        let mut free = f32::MIN;
        for column in &self.drawing.columns {
            let is_seen = column.from <= seen.end && column.from + column.wide >= seen.start;
            if !is_seen {
                continue;
            }
            let here = self.here.filter(|(from, until)| from < until);
            let is_here = here.is_some_and(|(from, _)| from == column.from);
            free = self.column(frame, words, column, is_here, free);
            if column.wide * sight.scale() >= LEAST * 2.0 && column.from > 0.0 {
                let x = sight.x(column.from).round() + 0.5;
                let (one, two) = (Point::new(x, sight.strip()), Point::new(x, high));
                frame.stroke(&Path::line(one, two), solid(style.border, 1.0));
            }
        }
        self.flag(frame, words);
    }

    fn flag(&self, frame: &mut Frame, words: &Words) {
        let (sight, style) = (self.sight, self.style);
        let Some((from, until)) = self.here else {
            return;
        };
        let (left, right) = (sight.names(), sight.size.width);
        let (one, two) = if from < until {
            (sight.x(from), sight.x(until))
        } else {
            let x = self.here_at(from);
            (x, x)
        };
        if two < left || one > right {
            return;
        }
        let face = self.face(true);
        let wide = words.wide(HERE, face);
        let whole = wide + 16.0;
        let centre = f32::midpoint(one.max(left), two.min(right));
        let x = (centre - whole / 2.0)
            .max(left + 2.0)
            .min(right - whole - 2.0);
        let pill = Rectangle::new(
            Point::new(x.round(), 2.0),
            Size::new(whole, sight.strip() - 3.0),
        );
        frame.fill(&rounded(pill, pill.height / 2.0), style.accent);
        let place = Rectangle {
            x: pill.x + 8.0,
            width: wide + 1.0,
            ..pill
        };
        text(
            frame,
            self,
            &self.plain(words, HERE, place, true),
            style.accent_text,
        );
    }

    fn name(&self, frame: &mut Frame, words: &Words, lane: usize) {
        let (sight, style) = (self.sight, self.style);
        let own = &self.drawing.lanes[lane];
        let row = Rectangle {
            x: 0.0,
            y: sight.top(lane),
            width: sight.names() - 1.0,
            height: sight.lane(),
        };
        let is_chosen = self.is_chosen(own);
        if is_chosen {
            frame.fill_rectangle(row.position(), row.size(), style.selection);
        }
        let y = row.center_y().round();
        let (one, two) = (Point::new(SIDE, y), Point::new(SIDE + SWATCH, y));
        let colour = self.colour(own);
        if matches!(own.row, Row::Line(_)) {
            let stroke = Stroke {
                line_dash: LineDash {
                    segments: if own.is_idea { &DASH } else { &[] },
                    offset: 0,
                },
                ..solid(colour, if own.is_main { 4.6 } else { 2.6 })
            };
            frame.stroke(&Path::line(one, two), stroke);
        } else {
            let line = solid(fade(colour, 0.6), 1.0);
            frame.stroke(&Path::line(one, two), line);
        }
        let start = SIDE + SWATCH + 9.0;
        let place = Rectangle {
            x: start,
            width: row.width - start - 8.0,
            ..row
        };
        let colour = match (is_chosen, own.is_main) {
            (true, _) => style.selection_text,
            (_, true) => style.text,
            _ => crate::look::mix(style.text, style.muted, 0.4),
        };
        let label = self.plain(words, &own.name, place, own.is_main);
        text(frame, self, &label, colour);
    }

    pub fn edges(&self, words: &Words, renderer: &Renderer) -> [(Rectangle, Geometry); 3] {
        let (sight, style) = (self.sight, self.style);
        let body = sight.body();
        let (names, high) = (sight.names(), sight.head());
        let part = |x: f32, y: f32, width: f32, height: f32| {
            Rectangle::new(Point::new(x, y), Size::new(width, height))
        };
        let mut head = Frame::new(renderer, sight.size);
        self.head(&mut head, words);
        let mut side = Frame::new(renderer, sight.size);
        let all = Size::new(names, body.height);
        side.fill_rectangle(Point::new(0.0, high), all, style.sidebar);
        for lane in sight.seen_lanes() {
            self.name(&mut side, words, lane);
        }
        let mut corner = Frame::new(renderer, sight.size);
        corner.fill_rectangle(Point::ORIGIN, Size::new(names, high), style.sidebar);
        let place = Rectangle {
            x: SIDE,
            y: sight.strip(),
            width: names - 2.0 * SIDE,
            height: high - sight.strip(),
        };
        let label = self.plain(words, "Storylines", place, false);
        text(&mut corner, self, &label, style.muted);
        let mut line = |one: Point, two: Point| {
            corner.stroke(&Path::line(one, two), solid(style.border, 1.0));
        };
        let (width, height) = (sight.size.width, sight.size.height);
        let (x, y) = (names - 0.5, high - 0.5);
        line(Point::new(x, 0.0), Point::new(x, height));
        line(Point::new(0.0, y), Point::new(width, y));
        line(Point::new(0.0, 0.5), Point::new(width, 0.5));
        [
            (part(names, 0.0, body.width, high), head.into_geometry()),
            (part(0.0, high, names, body.height), side.into_geometry()),
            (part(0.0, 0.0, width, height), corner.into_geometry()),
        ]
    }
}
