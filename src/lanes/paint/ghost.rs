use super::{rounded, solid};
use crate::lanes::board::Board;
use crate::look::fade;
use iced::widget::canvas::{Frame, Path};
use iced::{Point, Rectangle, Size};
use quill_book::lanes::Order;

const THIN: f32 = 3.0;

impl Board {
    pub(super) fn ghost(&self, frame: &mut Frame, at: Option<Point>) {
        let Some((at, (lane, _))) = at.and_then(|at| Some((at, self.goal(at)?))) else {
            return;
        };
        let (sight, colour) = (self.sight, self.style.mark);
        let body = sight.body();
        let row = Rectangle {
            y: sight.top(lane),
            height: sight.lane(),
            ..body
        };
        frame.fill_rectangle(row.position(), row.size(), fade(colour, 0.1));
        let column = self.drawing.column_at(sight.place(at.x));
        let column = column.map(|column| &self.drawing.columns[column]);
        if let Some(column) = column.filter(|_| self.drawing.order == Order::Told) {
            let start = Point::new(sight.x(column.from), body.y);
            let size = Size::new(column.wide * sight.scale(), body.height);
            frame.fill_rectangle(start, size, fade(colour, 0.1));
        } else {
            let (one, two) = (
                Point::new(at.x, row.y),
                Point::new(at.x, row.y + row.height),
            );
            frame.stroke(&Path::line(one, two), solid(colour, 2.0));
        }
        let centre = Point::new(at.x, sight.y(lane));
        let ring = Path::circle(centre, 7.0 * sight.mark());
        frame.fill(&ring, self.style.background);
        frame.stroke(&ring, solid(colour, 2.0));
    }

    pub(super) fn bars(&self, frame: &mut Frame) {
        for bar in self.sight.bars().into_iter().flatten() {
            let bar = bar.shrink([THIN, THIN]);
            let radius = bar.width.min(bar.height) / 2.0;
            frame.fill(&rounded(bar, radius), fade(self.style.muted, 0.5));
        }
    }
}
