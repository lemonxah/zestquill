mod items;
mod rows;
mod slots;
mod spots;
#[cfg(test)]
mod tests;
mod ways;

use crate::book::Book;
use crate::notes::State;
pub use spots::Spot;
pub use ways::TAIL;

pub const BEND: f32 = 54.0;
const AFTER: f32 = 190.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Order {
    #[default]
    Happened,
    Told,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Head {
    History,
    Chapter(u32),
    When,
    Nowhere,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Column {
    pub head: Head,
    pub title: String,
    pub short: String,
    pub from: f32,
    pub wide: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    History,
    Line(u32),
    Loose,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    Open,
    Closed,
    Joined,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stretch {
    pub from: f32,
    pub until: f32,
    pub end: End,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Lane {
    pub row: Row,
    pub name: String,
    pub state: State,
    pub is_main: bool,
    pub is_idea: bool,
    pub colour: usize,
    pub stretch: Option<Stretch>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum What {
    Event(u32),
    Point(u32),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    pub what: What,
    pub name: String,
    pub is_main: bool,
    pub is_written: bool,
    pub is_new: bool,
    pub chapter: Option<usize>,
    pub column: usize,
    pub lane: usize,
    pub others: Vec<usize>,
    pub x: f32,
    pub room: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bend {
    pub own: usize,
    pub other: usize,
    pub event: u32,
    pub from: (f32, usize),
    pub until: (f32, usize),
    pub is_start: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Drawing {
    pub order: Order,
    pub columns: Vec<Column>,
    pub lanes: Vec<Lane>,
    pub marks: Vec<Mark>,
    pub bends: Vec<Bend>,
    pub wide: f32,
}

impl Drawing {
    pub fn of(book: &Book, order: Order) -> Self {
        let items = items::items(book, order);
        let (mut lanes, places) = rows::rows(book, &items);
        let joints = ways::joints(book, &items, &places);
        let (columns, spots) = slots::slots(book, order, &items, &places, &joints);
        let wide = columns.last().map_or(0.0, |last| last.from + last.wide) + AFTER;
        let mut marks: Vec<Mark> = items
            .into_iter()
            .zip(spots)
            .map(|(item, spot)| {
                let mut own = places.of(&item);
                let is_bent = |lane: &usize| {
                    let mut joints = joints.iter();
                    joints.any(|joint| joint.own == *lane && What::Event(joint.event) == item.what)
                };
                let lane = own.remove(0);
                own.retain(|other| !is_bent(other));
                Mark {
                    what: item.what,
                    name: item.name,
                    is_main: item.is_main,
                    is_written: item.is_written,
                    is_new: item.is_new,
                    chapter: item.chapter,
                    column: spot.column,
                    lane,
                    others: own,
                    x: spot.x,
                    room: 0.0,
                }
            })
            .collect();
        ways::make_room(&mut marks, lanes.len(), wide);
        let bends = ways::bends(&joints, &marks);
        ways::stretch(&mut lanes, &marks, &bends);
        Self {
            order,
            columns,
            lanes,
            marks,
            bends,
            wide,
        }
    }

    pub fn here(&self, place: usize, id: u32) -> Option<(f32, f32)> {
        if self.order == Order::Told {
            let mut columns = self.columns.iter();
            let own = columns.find(|column| column.head == Head::Chapter(id))?;
            return Some((own.from, own.from + own.wide));
        }
        let until = |mark: &Mark| mark.chapter.filter(|own| *own <= place);
        let last = self
            .marks
            .iter()
            .filter_map(|mark| Some((until(mark)?, mark.x)));
        let last = last.max_by(|one, two| one.0.cmp(&two.0).then(one.1.total_cmp(&two.1)));
        last.map(|(_, x)| (x, x))
    }

    pub fn mark(&self, what: What) -> Option<&Mark> {
        self.marks.iter().find(|mark| mark.what == what)
    }

    pub fn lane_of(&self, row: Row) -> Option<usize> {
        self.lanes.iter().position(|lane| lane.row == row)
    }
}
