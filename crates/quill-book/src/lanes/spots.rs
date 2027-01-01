use super::{Drawing, Head, Mark, Order, Row, What};
use crate::book::Book;
use crate::notes::{Kind, Note};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spot {
    pub order: Order,
    pub head: Head,
    pub row: Row,
    pub beside: Option<(u32, bool)>,
}

impl Drawing {
    pub fn column_at(&self, x: f32) -> Option<usize> {
        let next = self.columns.partition_point(|column| column.from <= x);
        next.checked_sub(1)
    }

    pub fn spot(&self, x: f32, lane: usize) -> Option<Spot> {
        let row = self.lanes.get(lane)?.row;
        let column = self.column_at(x.max(0.0));
        let head = column.map_or(Head::When, |column| self.columns[column].head);
        let is_near = |mark: &&Mark| {
            let is_event = matches!(mark.what, What::Event(_));
            is_event && (self.order == Order::Happened || Some(mark.column) == column)
        };
        let near = || self.marks.iter().filter(is_near);
        let before = near().filter(|mark| mark.x <= x);
        let before = before.max_by(|one, two| one.x.total_cmp(&two.x));
        let after = near().filter(|mark| mark.x > x);
        let after = after.min_by(|one, two| one.x.total_cmp(&two.x));
        let beside = before.map(|mark| (mark, true));
        let beside = beside.or(after.map(|mark| (mark, false)));
        let beside = beside.and_then(|(mark, is_after)| match mark.what {
            What::Event(id) => Some((id, is_after)),
            What::Point(_) => None,
        });
        Some(Spot {
            order: self.order,
            head,
            row,
            beside,
        })
    }
}

impl Drawing {
    pub fn takes(&self, what: What, spot: Spot) -> bool {
        let own = self.mark(what).map(|mark| self.lanes[mark.lane].row);
        own.is_some_and(|row| fits(what, row == Row::History, spot))
    }
}

fn fits(what: What, is_history: bool, spot: Spot) -> bool {
    match what {
        What::Point(_) => {
            let has_chapter = matches!(spot.head, Head::Chapter(_));
            matches!(spot.row, Row::Line(_)) && (spot.order == Order::Happened || has_chapter)
        }
        What::Event(_) => is_history == (spot.row == Row::History),
    }
}

fn chapter(head: Head) -> Option<u32> {
    match head {
        Head::Chapter(id) => Some(id),
        _ => None,
    }
}

impl Book {
    fn put_on(&mut self, id: u32, row: Row) {
        let mut lines = self.touched(id);
        match row {
            Row::Line(line) => {
                lines.retain(|own| *own != line);
                if lines.is_empty() {
                    lines.push(line);
                } else if self.touched(id).contains(&line) {
                    lines.insert(0, line);
                } else {
                    lines[0] = line;
                }
            }
            Row::Loose => lines.clear(),
            Row::History => return,
        }
        self.touch_lines(id, &lines);
    }

    pub fn can_put(&self, what: What, spot: Spot) -> bool {
        match what {
            What::Point(id) => self.point(id).is_some() && fits(what, false, spot),
            What::Event(id) => {
                let own = self.notes.iter().find(|note| note.id == id);
                own.is_some_and(|note| fits(what, note.kind == Kind::History, spot))
            }
        }
    }

    pub fn put_event(&mut self, id: u32, spot: Spot) {
        if !self.can_put(What::Event(id), spot) {
            return;
        }
        self.put_on(id, spot.row);
        self.make_own(id);
        let Some(note) = self.notes.iter_mut().find(|note| note.id == id) else {
            return;
        };
        let old = note.chapter;
        if spot.order == Order::Told {
            note.chapter = chapter(spot.head);
            if note.chapter != old {
                return;
            }
        }
        if let Some((other, is_after)) = spot.beside {
            self.order_event(id, other, is_after);
        }
    }

    pub fn put_point(&mut self, id: u32, spot: Spot) {
        if !self.can_put(What::Point(id), spot) {
            return;
        }
        if let (Some(point), Row::Line(line)) = (self.point_mut(id), spot.row) {
            if spot.order == Order::Told {
                point.chapter = chapter(spot.head);
            }
            point.lines.retain(|own| *own != line);
            match point.lines.first_mut() {
                Some(first) => *first = line,
                None => point.lines.push(line),
            }
        }
    }

    pub fn new_event(&mut self, kind: Kind, spot: Spot) -> u32 {
        let kind = if spot.row == Row::History {
            Kind::History
        } else {
            kind
        };
        let id = self.note(Note {
            chapter: chapter(spot.head),
            is_own: true,
            ..Note::new(kind, "", "")
        });
        if let Row::Line(line) = spot.row {
            self.touch_lines(id, &[line]);
        }
        if let Some((other, is_after)) = spot.beside {
            self.order_event(id, other, is_after);
        }
        id
    }
}
