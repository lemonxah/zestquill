use super::{TINT, solid, text};
use crate::lanes::Hit;
use crate::lanes::board::Board;
use crate::lanes::words::Words;
use crate::look::{fade, mix};
use iced::widget::canvas::{Frame, Path};
use iced::{Color, Point, Rectangle};
use quill_book::lanes::{Mark, Row, What};

const PALE: f32 = 0.22;

impl Board {
    fn strength(&self, mark: &Mark) -> f32 {
        if self.faded.contains(&mark.what) {
            PALE
        } else {
            1.0
        }
    }

    pub(super) fn ties(&self, frame: &mut Frame, mark: &Mark) {
        let (sight, style) = (self.sight, self.style);
        let strength = self.strength(mark);
        let lanes = mark.others.iter().copied().chain([mark.lane]);
        let (Some(low), Some(high)) = (lanes.clone().min(), lanes.max()) else {
            return;
        };
        if low == high {
            return;
        }
        let (one, two) = (sight.point((mark.x, low)), sight.point((mark.x, high)));
        let thin = solid(fade(style.muted, 0.9 * strength), 1.3);
        frame.stroke(&Path::line(one, two), thin);
        for lane in &mark.others {
            let colour = self.colour(&self.drawing.lanes[*lane]);
            let ring = Path::circle(sight.point((mark.x, *lane)), 3.8 * sight.mark());
            frame.fill(&ring, style.background);
            frame.stroke(&ring, solid(fade(colour, strength), 1.8));
        }
    }

    pub(super) fn mark(&self, frame: &mut Frame, mark: &Mark) {
        let (sight, style) = (self.sight, self.style);
        let strength = self.strength(mark);
        let lane = &self.drawing.lanes[mark.lane];
        let colour = fade(self.colour(lane), strength);
        let (centre, radius) = (sight.point((mark.x, mark.lane)), self.radius(mark));
        let shape = |radius: f32| {
            let is_round = matches!(mark.what, What::Event(_)) && lane.row != Row::History;
            if is_round {
                return Path::circle(centre, radius);
            }
            let radius = radius * 1.2;
            Path::new(|path| {
                path.move_to(Point::new(centre.x, centre.y - radius));
                path.line_to(Point::new(centre.x + radius, centre.y));
                path.line_to(Point::new(centre.x, centre.y + radius));
                path.line_to(Point::new(centre.x - radius, centre.y));
                path.close();
            })
        };
        let hit = Some(Hit::Mark(mark.what));
        let ring = match (hit == self.chosen, hit == self.over) {
            (true, _) => Some(style.accent),
            (_, true) => Some(fade(style.text, 0.55)),
            _ => None,
        };
        if let Some(ring) = ring {
            frame.fill(&shape(radius + 5.5), ring);
        }
        let apart = if ring.is_some() {
            3.0
        } else {
            3.0 * sight.mark()
        };
        frame.fill(&shape(radius + apart), style.background);
        if mark.is_written {
            frame.fill(&shape(radius), colour);
        } else {
            let width = (radius * 0.36).max(1.4);
            frame.fill(&shape(radius), style.background);
            frame.stroke(&shape(radius - width / 2.0), solid(colour, width));
        }
        if mark.is_new {
            let place = Point::new(centre.x + radius, centre.y - radius);
            frame.fill(&Path::circle(place, 3.0), fade(style.mark, strength));
        }
    }

    fn ground_at(&self, x: f32) -> Color {
        let ground = self.style.background;
        let is_here = |(from, until): (f32, f32)| (from..until).contains(&x);
        if self.here.is_some_and(is_here) {
            mix(ground, self.style.accent, TINT)
        } else {
            ground
        }
    }

    fn is_crossed(&self, place: Rectangle, marks: &[&Mark]) -> bool {
        let sight = self.sight;
        let crosses = |left: f32, right: f32, one: usize, two: usize| {
            let (top, bottom) = (sight.y(one.min(two)), sight.y(one.max(two)));
            let is_across = left < place.x + place.width && right > place.x;
            is_across && top < place.y + place.height && bottom > place.y
        };
        let mut bends = self.drawing.bends.iter();
        let is_bent = bends.any(|bend| {
            let (from, until) = (sight.x(bend.from.0), sight.x(bend.until.0));
            crosses(from, until, bend.from.1, bend.until.1)
        });
        let mut ties = marks.iter().filter(|mark| !mark.others.is_empty());
        let mut is_tied = || {
            ties.any(|mark| {
                let x = sight.x(mark.x);
                let mut others = mark.others.iter();
                others.any(|other| crosses(x, x, mark.lane, *other))
            })
        };
        is_bent || is_tied()
    }

    pub(super) fn named(&self, frame: &mut Frame, words: &Words, mark: &Mark, marks: &[&Mark]) {
        let Some(label) = self.label(mark, words) else {
            return;
        };
        let place = label.place.expand([0.0, 2.0]);
        if self.is_crossed(place, marks) {
            let ground = fade(self.ground_at(mark.x), 0.85);
            frame.fill_rectangle(place.position(), place.size(), ground);
        }
        let colour = if mark.is_main {
            self.style.text
        } else {
            mix(self.style.text, self.style.muted, 0.55)
        };
        text(frame, self, &label, fade(colour, self.strength(mark)));
    }
}
