use super::Hit;
use super::sight::Sight;
use super::words::{Broken, Face, Words};
use crate::look::{SMALL, Style};
use iced::{Point, Rectangle, Size};
use quill_book::lanes::{Drawing, Mark, Row, Spot, What};
use std::collections::HashSet;
use std::rc::Rc;

const NEAR: f32 = 10.0;
const LEAST_NAME: f32 = 26.0;
const LONGEST: f32 = 190.0;

#[derive(Clone)]
pub struct Board {
    pub style: Style,
    pub drawing: Rc<Drawing>,
    pub sight: Sight,
    pub chosen: Option<Hit>,
    pub over: Option<Hit>,
    pub here: Option<(f32, f32)>,
    pub faded: HashSet<What>,
    pub lifted: Option<What>,
}

pub struct Label {
    pub text: Broken,
    pub face: Face,
    pub place: Rectangle,
}

impl Board {
    pub fn radius(&self, mark: &Mark) -> f32 {
        let radius = if mark.is_main { 7.5 } else { 4.6 };
        radius * self.sight.mark()
    }

    pub fn face(&self, is_strong: bool) -> Face {
        let style = self.style;
        Face {
            font: if is_strong { style.strong } else { style.font },
            size: style.size * SMALL,
        }
    }

    pub fn row(&self) -> f32 {
        (self.style.size * SMALL * 1.25).round()
    }

    pub fn label(&self, mark: &Mark, words: &Words) -> Option<Label> {
        let sight = self.sight;
        let (radius, y) = (self.radius(mark), sight.y(mark.lane));
        let start = sight.x(mark.x) + radius + 6.0;
        let room = mark.room * sight.scale() - 2.0 * radius - 14.0;
        let high = y - 3.0 - sight.top(mark.lane);
        let most = ((high / self.row()) as usize).min(2);
        if room < LEAST_NAME || most == 0 {
            return None;
        }
        let face = self.face(mark.is_main);
        let text = words.broken(&mark.name, face, room.min(LONGEST), most);
        if text.rows.is_empty() || !mark.is_main && !text.is_whole {
            return None;
        }
        let wide = text.rows.iter().map(|(_, wide)| *wide).fold(0.0, f32::max);
        let high = text.rows.len() as f32 * self.row();
        let place = Rectangle {
            x: start,
            y: y - 3.0 - high,
            width: wide,
            height: high,
        };
        Some(Label { text, face, place })
    }

    fn line_at(&self, point: Point) -> Option<Hit> {
        let sight = self.sight;
        let lane = sight.lane_at(point.y)?;
        let own = &self.drawing.lanes[lane];
        let Row::Line(id) = own.row else {
            return None;
        };
        let is_on = own.stretch.is_some_and(|stretch| {
            let along = sight.x(stretch.from)..=sight.x(stretch.until);
            along.contains(&point.x) && (point.y - sight.y(lane)).abs() <= NEAR / 2.0
        });
        (point.x < sight.names() || is_on).then_some(Hit::Line(id))
    }

    pub fn hit(&self, point: Point, words: &Words) -> Option<Hit> {
        let sight = self.sight;
        if point.x < 0.0 || point.x > sight.size.width || point.y > sight.size.height {
            return None;
        }
        if !sight.body().contains(point) {
            return self.line_at(point);
        }
        let seen = sight.seen();
        let marks = self.drawing.marks.iter();
        let marks = marks.filter(|mark| mark.x <= seen.end && mark.x + mark.room >= seen.start);
        let far = |mark: &Mark| {
            let far = sight.point((mark.x, mark.lane)).distance(point);
            (far - self.radius(mark)).max(0.0)
        };
        let near = marks.clone().map(|mark| (far(mark), mark));
        let near = near.min_by(|one, two| one.0.total_cmp(&two.0));
        let near = near.filter(|(far, _)| *far <= NEAR / 2.0);
        let lane = sight.lane_at(point.y);
        let named = || {
            let mut marks = marks.filter(|mark| Some(mark.lane) == lane);
            marks.find(|mark| {
                let label = self.label(mark, words);
                label.is_some_and(|label| label.place.contains(point))
            })
        };
        let mark = near.map(|(_, mark)| mark).or_else(named);
        mark.map(|mark| Hit::Mark(mark.what))
            .or_else(|| self.line_at(point))
    }

    pub fn spot(&self, point: Point) -> Option<(usize, Spot)> {
        let sight = self.sight;
        if !sight.body().contains(point) {
            return None;
        }
        let last = self.drawing.lanes.len().checked_sub(1)?;
        let lane = sight.lane_at(point.y).unwrap_or(last);
        let spot = self.drawing.spot(sight.place(point.x), lane)?;
        Some((lane, spot))
    }

    pub fn goal(&self, point: Point) -> Option<(usize, Spot)> {
        let what = self.lifted?;
        let goal = self.spot(point);
        goal.filter(|(_, spot)| self.drawing.takes(what, *spot))
    }

    pub fn sized(&self, size: Size) -> Self {
        let sight = Sight { size, ..self.sight };
        Self {
            sight: sight.clamped(),
            ..self.clone()
        }
    }
}
