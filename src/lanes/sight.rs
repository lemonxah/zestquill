use iced::{Point, Rectangle, Size, Vector};
use std::ops::Range;

#[cfg(test)]
mod tests;

pub const LEAST: f32 = 0.02;
pub const MOST: f32 = 2.0;
const LANE: f32 = 66.0;
const LEAST_LANE: f32 = 20.0;
const MOST_LANE: f32 = 100.0;
const FULL: f32 = 1.2;
const BOTTOM: f32 = 52.0;
const LEFT: f32 = 8.0;
const NORMAL: f32 = 14.0;
const BAR: f32 = 10.0;
const BAR_LEAST: f32 = 36.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sight {
    pub zoom: f32,
    pub at: Vector,
    pub size: Size,
    pub text: f32,
    pub wide: f32,
    pub lanes: usize,
}

impl Sight {
    fn part(&self) -> f32 {
        self.text / NORMAL
    }

    pub fn scale(&self) -> f32 {
        self.zoom * self.part()
    }

    pub fn mark(&self) -> f32 {
        self.zoom.sqrt().clamp(0.55, 1.2) * self.part()
    }

    pub fn names(&self) -> f32 {
        (self.text * 12.5).round()
    }

    pub fn strip(&self) -> f32 {
        (self.text * 1.6).round()
    }

    pub fn head(&self) -> f32 {
        self.strip() + (self.text * 2.9).round()
    }

    pub fn lane(&self) -> f32 {
        (LANE * self.zoom).clamp(LEAST_LANE, MOST_LANE) * self.part()
    }

    pub fn whole(&self) -> Size {
        let high = self.lanes as f32 * self.lane() + BOTTOM * self.part();
        Size::new(LEFT + self.wide * self.scale(), high)
    }

    pub fn body(&self) -> Rectangle {
        let start = Point::new(self.names(), self.head());
        let size = Size::new(self.size.width - start.x, self.size.height - start.y);
        Rectangle::new(start, Size::new(size.width.max(0.0), size.height.max(0.0)))
    }

    pub fn clamped(mut self) -> Self {
        let (whole, body) = (self.whole(), self.body());
        self.at.x = self.at.x.min(whole.width - body.width).max(0.0).round();
        self.at.y = self.at.y.min(whole.height - body.height).max(0.0).round();
        self
    }

    pub fn x(&self, place: f32) -> f32 {
        self.names() + LEFT + place * self.scale() - self.at.x
    }

    pub fn top(&self, lane: usize) -> f32 {
        self.head() + lane as f32 * self.lane() - self.at.y
    }

    pub fn y(&self, lane: usize) -> f32 {
        (self.top(lane) + self.lane() * 0.68).round()
    }

    pub fn point(&self, place: (f32, usize)) -> Point {
        Point::new(self.x(place.0), self.y(place.1))
    }

    pub fn place(&self, x: f32) -> f32 {
        (x - self.names() - LEFT + self.at.x) / self.scale()
    }

    pub fn lane_at(&self, y: f32) -> Option<usize> {
        let lane = (y - self.head() + self.at.y) / self.lane();
        (y >= self.head() && lane >= 0.0 && lane < self.lanes as f32).then_some(lane as usize)
    }

    pub fn seen(&self) -> Range<f32> {
        let body = self.body();
        self.place(body.x)..self.place(body.x + body.width)
    }

    pub fn seen_lanes(&self) -> Range<usize> {
        let first = (self.at.y / self.lane()) as usize;
        let last = ((self.at.y + self.body().height) / self.lane()) as usize + 1;
        first.min(self.lanes)..last.min(self.lanes)
    }

    pub fn bars(&self) -> [Option<Rectangle>; 2] {
        let (whole, body) = (self.whole(), self.body());
        let part = |own: f32, all: f32, at: f32| {
            let long = (own * own / all).max(BAR_LEAST).min(own);
            let start = at / (all - own).max(1.0) * (own - long);
            (all > own + 1.0).then_some((start, long))
        };
        let across = part(body.width, whole.width, self.at.x).map(|(start, long)| {
            let y = body.y + body.height - BAR;
            Rectangle::new(Point::new(body.x + start, y), Size::new(long, BAR))
        });
        let down = part(body.height, whole.height, self.at.y).map(|(start, long)| {
            let x = body.x + body.width - BAR;
            Rectangle::new(Point::new(x, body.y + start), Size::new(BAR, long))
        });
        [across, down]
    }

    pub fn slid(&self, is_across: bool, by: Vector) -> Vector {
        let (whole, body) = (self.whole(), self.body());
        let [across, down] = self.bars();
        let way = |own: f32, all: f32, long: f32| (all - own) / (own - long).max(1.0);
        match (is_across, across, down) {
            (true, Some(bar), _) => {
                Vector::new(by.x * way(body.width, whole.width, bar.width), 0.0)
            }
            (false, _, Some(bar)) => {
                Vector::new(0.0, by.y * way(body.height, whole.height, bar.height))
            }
            _ => Vector::ZERO,
        }
    }

    pub fn zoomed(self, by: f32, anchor: Option<Point>) -> Self {
        let body = self.body();
        let anchor = anchor
            .filter(|own| body.contains(*own))
            .unwrap_or(body.center());
        let place = self.place(anchor.x);
        let lane = (anchor.y - self.head() + self.at.y) / self.lane();
        let mut new = Self {
            zoom: (self.zoom * by).clamp(LEAST, MOST),
            ..self
        };
        new.at.x = LEFT + place * new.scale() - (anchor.x - self.names());
        new.at.y = lane * new.lane() - (anchor.y - self.head());
        new.clamped()
    }

    pub fn fitted(self) -> Self {
        let body = self.body();
        let part = self.part();
        let across = (body.width - LEFT) / (self.wide * part).max(1.0);
        let down = (body.height - BOTTOM * part) / (self.lanes as f32 * LANE * part).max(1.0);
        Self {
            zoom: across.min(down).clamp(LEAST, FULL),
            at: Vector::ZERO,
            ..self
        }
        .clamped()
    }

    pub fn placed(mut self, place: f32) -> Self {
        let (place, wide) = (place * self.scale(), self.body().width);
        self.at.x = if place < wide * 0.7 {
            0.0
        } else {
            place - wide * 0.4
        };
        self.clamped()
    }
}
