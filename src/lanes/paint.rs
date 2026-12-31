use super::Hit;
use super::board::{Board, Label};
use super::tones::tone;
use super::words::Words;
use crate::look::{fade, mix};
use iced::widget::canvas::{Frame, Geometry, Gradient, LineCap, LineDash, Path, Stroke, gradient};
use iced::widget::text::Shaping;
use iced::{Color, Pixels, Point, Rectangle, Renderer, Size, border};
use quill_book::lanes::{Bend, End, Lane, Mark, Row, TAIL};

const DASH: [f32; 2] = [7.0, 5.0];
const FADING: f32 = 110.0;
const EDGE: f32 = 40.0;
const TINT: f32 = 0.07;

mod ghost;
mod heads;
mod marks;

fn solid<'a>(colour: Color, width: f32) -> Stroke<'a> {
    Stroke::default().with_color(colour).with_width(width)
}

pub fn text(frame: &mut Frame, board: &Board, label: &Label, colour: Color) {
    for (place, (row, _)) in label.text.rows.iter().enumerate() {
        frame.fill_text(iced::widget::canvas::Text {
            content: row.clone(),
            position: Point::new(label.place.x, label.place.y + place as f32 * board.row()),
            color: colour,
            size: Pixels(label.face.size),
            font: label.face.font,
            line_height: Pixels(board.row()).into(),
            shaping: Shaping::Advanced,
            ..iced::widget::canvas::Text::default()
        });
    }
}

impl Board {
    fn colour(&self, lane: &Lane) -> Color {
        match lane.row {
            Row::Line(_) => tone(lane.colour, self.style.is_dark),
            Row::History => mix(self.style.muted, self.style.mark, 0.35),
            Row::Loose => self.style.muted,
        }
    }

    fn thickness(&self, lane: &Lane) -> f32 {
        let own = if lane.is_main { 4.6 } else { 2.6 };
        (own * self.sight.mark()).max(1.4)
    }

    fn is_chosen(&self, lane: &Lane) -> bool {
        matches!((lane.row, self.chosen), (Row::Line(own), Some(Hit::Line(id))) if own == id)
    }

    fn ground(&self, frame: &mut Frame) {
        let (sight, style) = (self.sight, self.style);
        let body = sight.body();
        if let Some((from, until)) = self.here.filter(|(from, until)| from < until) {
            let start = Point::new(sight.x(from), body.y);
            let size = Size::new((until - from) * sight.scale(), body.height);
            frame.fill_rectangle(start, size, fade(style.accent, TINT));
        }
        for lane in sight.seen_lanes() {
            let y = sight.y(lane);
            let line = Path::line(Point::new(body.x, y), Point::new(sight.size.width, y));
            frame.stroke(&line, solid(fade(style.border, 0.6), 1.0));
        }
        let least = 9.0 / sight.scale();
        let mut last = f32::MIN;
        for column in &self.drawing.columns {
            let is_seen = sight.seen().contains(&column.from) && column.from > 0.0;
            if !is_seen || column.from - last < least {
                continue;
            }
            last = column.from;
            let x = sight.x(column.from).round() + 0.5;
            let line = Path::line(Point::new(x, body.y), Point::new(x, sight.size.height));
            frame.stroke(&line, solid(fade(style.border, 0.6), 1.0));
        }
    }

    fn lane(&self, frame: &mut Frame, place: usize, lane: &Lane) {
        let Some(stretch) = lane.stretch else {
            return;
        };
        let (sight, colour) = (self.sight, self.colour(lane));
        let (left, right) = (sight.names() - EDGE, sight.size.width + EDGE);
        let (from, mut until) = (sight.x(stretch.from), sight.x(stretch.until));
        if stretch.end == End::Closed {
            until = until.max(sight.x(stretch.until - TAIL) + 14.0 * sight.mark());
        }
        let y = sight.y(place);
        let mut width = self.thickness(lane);
        if self.is_chosen(lane) {
            width += 2.0;
        }
        let start = from.max(left);
        let dash = if lane.is_idea { DASH.as_slice() } else { &[] };
        let period = DASH.iter().sum::<f32>();
        let stroke = |from: f32| Stroke {
            line_dash: LineDash {
                segments: dash,
                offset: ((start - from).max(0.0) % period) as usize,
            },
            ..solid(colour, width)
        };
        if start < until.min(right) {
            let line = Path::line(Point::new(start, y), Point::new(until.min(right), y));
            frame.stroke(&line, stroke(from));
        }
        if until < left || until > right {
            return;
        }
        match stretch.end {
            End::Open => {
                let (one, two) = (Point::new(until, y), Point::new(until + FADING, y));
                let fading = gradient::Linear::new(one, two)
                    .add_stop(0.0, colour)
                    .add_stop(1.0, fade(colour, 0.0));
                let stroke = Stroke {
                    style: Gradient::Linear(fading).into(),
                    ..stroke(from)
                };
                frame.stroke(&Path::line(one, two), stroke);
            }
            End::Closed => {
                let high = (width * 1.6 + 5.0) * sight.mark().max(0.7);
                let (one, two) = (Point::new(until, y - high), Point::new(until, y + high));
                frame.stroke(&Path::line(one, two), solid(colour, width.max(2.5)));
            }
            End::Joined => {}
        }
    }

    fn bend(&self, frame: &mut Frame, bend: &Bend) {
        let (sight, lane) = (self.sight, &self.drawing.lanes[bend.own]);
        let (from, until) = (sight.point(bend.from), sight.point(bend.until));
        if until.x < sight.names() || from.x > sight.size.width {
            return;
        }
        let middle = f32::midpoint(from.x, until.x);
        let path = Path::new(|path| {
            path.move_to(from);
            let (one, two) = (Point::new(middle, from.y), Point::new(middle, until.y));
            path.bezier_curve_to(one, two, until);
        });
        let stroke = Stroke {
            line_dash: LineDash {
                segments: if lane.is_idea { &DASH } else { &[] },
                offset: 0,
            },
            line_cap: if lane.is_idea {
                LineCap::Butt
            } else {
                LineCap::Round
            },
            ..solid(self.colour(lane), self.thickness(lane))
        };
        frame.stroke(&path, stroke);
    }

    fn body(&self, frame: &mut Frame, words: &Words, pointer: Option<Point>) {
        let sight = self.sight;
        self.ground(frame);
        let lanes = sight.seen_lanes();
        for (place, lane) in self.drawing.lanes.iter().enumerate() {
            if lanes.contains(&place) {
                self.lane(frame, place, lane);
            }
        }
        for bend in &self.drawing.bends {
            self.bend(frame, bend);
        }
        let seen = sight.seen();
        let marks = self.drawing.marks.iter();
        let marks: Vec<&Mark> = marks
            .filter(|mark| mark.x <= seen.end && mark.x + mark.room >= seen.start)
            .collect();
        for mark in &marks {
            self.ties(frame, mark);
        }
        for mark in marks.iter().filter(|mark| lanes.contains(&mark.lane)) {
            self.named(frame, words, mark, &marks);
        }
        for mark in marks {
            self.mark(frame, mark);
        }
        self.day(frame);
        self.ghost(frame, pointer);
        self.bars(frame);
    }

    fn day(&self, frame: &mut Frame) {
        let Some((x, _)) = self.here.filter(|(from, until)| from == until) else {
            return;
        };
        let (sight, x) = (self.sight, self.here_at(x));
        let (one, two) = (
            Point::new(x, sight.head()),
            Point::new(x, sight.size.height),
        );
        frame.stroke(
            &Path::line(one, two),
            solid(fade(self.style.accent, 0.6), 1.5),
        );
    }

    fn here_at(&self, x: f32) -> f32 {
        (self.sight.x(x) + 14.0 * self.sight.mark()).round() + 0.5
    }
}

fn rounded(place: Rectangle, radius: f32) -> Path {
    Path::rounded_rectangle(place.position(), place.size(), border::radius(radius))
}

pub fn layers(
    board: &Board,
    words: &Words,
    pointer: Option<Point>,
    renderer: &Renderer,
) -> Vec<(Rectangle, Geometry)> {
    let mut body = Frame::new(renderer, board.sight.size);
    board.body(&mut body, words, pointer);
    let mut layers = vec![(board.sight.body(), body.into_geometry())];
    layers.extend(board.edges(words, renderer));
    layers
}
