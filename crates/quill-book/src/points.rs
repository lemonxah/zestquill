use crate::book::Book;
use crate::places::Side;
use crate::words::{cut, short};
use std::collections::BTreeSet;

const MOST: usize = 40_000;
const DEEP: usize = 12;
const LINE: usize = 4000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Stand {
    #[default]
    Open,
    Planned,
    Written,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Point {
    pub id: u32,
    pub text: String,
    pub stand: Stand,
    pub chapter: Option<u32>,
    pub cards: Vec<String>,
    pub lines: Vec<u32>,
    pub is_folded: bool,
    pub more: Vec<String>,
    pub points: Vec<Point>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shift {
    Up,
    Down,
    In,
    Out,
}

impl Stand {
    pub const ALL: [Self; 3] = [Self::Open, Self::Planned, Self::Written];

    pub fn name(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Planned => "planned",
            Self::Written => "written",
        }
    }

    pub fn sign(self) -> char {
        match self {
            Self::Open => ' ',
            Self::Planned => '~',
            Self::Written => 'x',
        }
    }
}

fn find(points: &[Point], id: u32) -> Option<&Point> {
    let mut points = points.iter();
    points.find_map(|point| {
        let is_own = point.id == id;
        is_own.then_some(point).or_else(|| find(&point.points, id))
    })
}

fn find_mut(points: &mut [Point], id: u32) -> Option<&mut Point> {
    for point in points {
        if point.id == id {
            return Some(point);
        }
        if let Some(found) = find_mut(&mut point.points, id) {
            return Some(found);
        }
    }
    None
}

fn home(points: &[Point], id: u32) -> Option<Vec<usize>> {
    for (place, point) in points.iter().enumerate() {
        if point.id == id {
            return Some(vec![place]);
        }
        if let Some(mut path) = home(&point.points, id) {
            path.insert(0, place);
            return Some(path);
        }
    }
    None
}

fn level<'a>(points: &'a mut Vec<Point>, path: &[usize]) -> &'a mut Vec<Point> {
    let mut own = points;
    for place in path {
        own = &mut own[*place].points;
    }
    own
}

fn height(points: &[Point]) -> usize {
    let inside = points.iter().map(|point| 1 + height(&point.points));
    inside.max().unwrap_or(0)
}

pub fn walk(points: &[Point]) -> Vec<(usize, &Point)> {
    fn go<'a>(points: &'a [Point], deep: usize, all: &mut Vec<(usize, &'a Point)>) {
        for point in points {
            all.push((deep, point));
            go(&point.points, deep + 1, all);
        }
    }
    let mut all = Vec::new();
    go(points, 0, &mut all);
    all
}

impl Point {
    pub fn is_missing(&self) -> bool {
        self.stand != Stand::Written
    }
}

impl Book {
    pub fn point(&self, id: u32) -> Option<&Point> {
        find(&self.points, id)
    }

    pub fn point_mut(&mut self, id: u32) -> Option<&mut Point> {
        find_mut(&mut self.points, id)
    }

    pub fn add_point(&mut self, after: Option<u32>, text: &str) -> Option<u32> {
        if walk(&self.points).len() >= MOST {
            return None;
        }
        let id = self.next_id();
        let point = Point {
            id,
            text: cut(&text.replace('\n', " "), LINE),
            ..Point::default()
        };
        let path = after.and_then(|after| home(&self.points, after));
        match path.as_deref() {
            Some([above @ .., place]) => {
                level(&mut self.points, above).insert(place + 1, point);
            }
            _ => self.points.push(point),
        }
        Some(id)
    }

    pub fn add_under(&mut self, parent: u32, text: &str) -> Option<u32> {
        let path = home(&self.points, parent)?;
        if path.len() >= DEEP || walk(&self.points).len() >= MOST {
            return None;
        }
        let id = self.next_id();
        let parent = self.point_mut(parent)?;
        parent.is_folded = false;
        parent.points.push(Point {
            id,
            text: cut(&text.replace('\n', " "), LINE),
            ..Point::default()
        });
        Some(id)
    }

    pub fn set_point(&mut self, id: u32, text: &str) {
        let text = cut(&text.replace('\n', " "), LINE);
        if let Some(point) = self.point_mut(id) {
            point.text = text;
        }
    }

    pub fn remove_point(&mut self, id: u32) -> Option<Point> {
        let path = home(&self.points, id)?;
        let (place, above) = path.split_last()?;
        Some(level(&mut self.points, above).remove(*place))
    }

    pub fn join_point(&mut self, id: u32) -> Option<u32> {
        let path = home(&self.points, id)?;
        let (place, above) = path.split_last()?;
        let before = place.checked_sub(1)?;
        let own = level(&mut self.points, above);
        let point = own.remove(*place);
        let target = &mut own[before];
        target.text = short(&format!("{} {}", target.text, point.text), LINE);
        target.points.extend(point.points);
        target.cards.extend(point.cards);
        target.lines.extend(point.lines);
        target.chapter = target.chapter.or(point.chapter);
        Some(target.id)
    }

    pub fn shift_point(&mut self, id: u32, shift: Shift) -> bool {
        let Some(path) = home(&self.points, id) else {
            return false;
        };
        let Some((place, above)) = path.split_last() else {
            return false;
        };
        let own = level(&mut self.points, above);
        match shift {
            Shift::Up if *place > 0 => own.swap(*place, place - 1),
            Shift::Down if place + 1 < own.len() => own.swap(*place, place + 1),
            Shift::In if *place > 0 && path.len() < DEEP => {
                let point = own.remove(*place);
                own[place - 1].is_folded = false;
                own[place - 1].points.push(point);
            }
            Shift::Out if !above.is_empty() => {
                let point = own.remove(*place);
                let (parent, above) = above.split_last().unwrap_or((&0, &[]));
                level(&mut self.points, above).insert(parent + 1, point);
            }
            _ => return false,
        }
        true
    }

    pub fn place_point(&mut self, id: u32, other: u32, side: Side) -> bool {
        let is_inside = self
            .point(id)
            .is_none_or(|own| own.id == other || find(&own.points, other).is_some());
        let Some(path) = home(&self.points, other).filter(|_| !is_inside) else {
            return false;
        };
        let deep = self.point(id).map_or(0, |own| height(&own.points));
        if path.len() + usize::from(side == Side::Inside) + deep > DEEP {
            return false;
        }
        let Some(point) = self.remove_point(id) else {
            return false;
        };
        if side == Side::Inside {
            if let Some(other) = self.point_mut(other) {
                other.is_folded = false;
                other.points.push(point);
            }
            return true;
        }
        let path = home(&self.points, other).unwrap_or_default();
        if let Some((place, above)) = path.split_last() {
            let place = place + usize::from(side == Side::After);
            level(&mut self.points, above).insert(place, point);
        }
        true
    }

    pub fn check_points(&mut self) {
        fn tidy(points: &mut Vec<Point>, deep: usize, seen: &mut BTreeSet<u32>) {
            points.retain_mut(|point| {
                point.text = cut(&point.text.replace('\n', " "), LINE);
                if point.id != 0 && !seen.insert(point.id) {
                    point.id = 0;
                }
                if deep + 1 >= DEEP {
                    point.points.clear();
                }
                seen.len() <= MOST
            });
            for point in points {
                tidy(&mut point.points, deep + 1, seen);
            }
        }
        fn number(points: &mut [Point], next: &mut u32) {
            for point in points {
                if point.id == 0 {
                    *next += 1;
                    point.id = *next;
                }
                number(&mut point.points, next);
            }
        }
        let mut points = std::mem::take(&mut self.points);
        let mut seen = BTreeSet::new();
        tidy(&mut points, 0, &mut seen);
        self.next = self.next.max(seen.last().copied().unwrap_or(0));
        number(&mut points, &mut self.next);
        self.points = points;
    }

    pub fn planned(&self) -> Vec<&Point> {
        let all = walk(&self.points).into_iter().map(|(_, point)| point);
        all.filter(|point| point.stand == Stand::Planned).collect()
    }

    pub fn link_points(&mut self, from: u32, to: u32) {
        fn link(points: &mut [Point], from: u32, to: u32) {
            for point in points {
                if point.chapter == Some(from) {
                    point.chapter = Some(to);
                }
                link(&mut point.points, from, to);
            }
        }
        link(&mut self.points, from, to);
    }

    pub fn points_of(&self, chapter: u32) -> Vec<&Point> {
        let all = walk(&self.points).into_iter().map(|(_, point)| point);
        all.filter(|point| point.chapter == Some(chapter)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn book() -> (Book, [u32; 4]) {
        let mut book = Book::new("a");
        let first = book.add_point(None, "Jem comes to the inn").unwrap();
        let second = book.add_point(None, "The bell rings").unwrap();
        let under = book.add_under(first, "She has no money").unwrap();
        let next = book.add_point(Some(first), "Mara hides a letter").unwrap();
        (book, [first, second, under, next])
    }

    fn told(book: &Book) -> Vec<(usize, u32)> {
        let all = walk(&book.points).into_iter();
        all.map(|(deep, point)| (deep, point.id)).collect()
    }

    #[test]
    fn points_stand_in_a_tree() {
        let (book, [first, second, under, next]) = book();
        assert_eq!(
            told(&book),
            [(0, first), (1, under), (0, next), (0, second)]
        );
        assert_eq!(book.point(under).unwrap().text, "She has no money");
        assert!(book.point(99).is_none());
    }

    #[test]
    fn points_are_moved_in_all_directions_and_stay_inside_the_tree() {
        let (mut book, [first, second, under, next]) = book();
        assert!(!book.shift_point(first, Shift::Up) && !book.shift_point(second, Shift::Down));
        assert!(!book.shift_point(first, Shift::In) && !book.shift_point(first, Shift::Out));
        assert!(book.shift_point(next, Shift::In));
        assert_eq!(
            told(&book),
            [(0, first), (1, under), (1, next), (0, second)]
        );
        assert!(book.shift_point(next, Shift::Up) && book.shift_point(under, Shift::Out));
        assert_eq!(
            told(&book),
            [(0, first), (1, next), (0, under), (0, second)]
        );
        assert!(book.place_point(second, next, Side::Before));
        assert_eq!(
            told(&book),
            [(0, first), (1, second), (1, next), (0, under)]
        );
        for side in [Side::Before, Side::Inside, Side::After] {
            assert!(!book.place_point(first, next, side) && !book.place_point(first, first, side));
        }
        assert!(book.place_point(under, second, Side::Inside));
        assert!(book.place_point(next, first, Side::After));
        assert_eq!(
            told(&book),
            [(0, first), (1, second), (2, under), (0, next)]
        );
    }

    #[test]
    fn two_points_become_one_and_nothing_is_lost() {
        let (mut book, [first, second, under, next]) = book();
        assert_eq!(book.join_point(next), Some(first));
        let point = book.point(first).unwrap();
        assert_eq!(point.text, "Jem comes to the inn Mara hides a letter");
        assert!(book.join_point(under).is_none());
        assert_eq!(book.remove_point(first).unwrap().points[0].id, under);
        assert_eq!(told(&book), [(0, second)]);
    }

    #[test]
    fn a_tree_from_a_file_gets_numbers_and_limits() {
        let mut book = Book::new("a");
        let twin = Point {
            id: 5,
            ..Point::default()
        };
        book.points = vec![twin.clone(), twin, Point::default()];
        let mut deep = Point::default();
        for _ in 0..30 {
            deep = Point {
                points: vec![deep],
                ..Point::default()
            };
        }
        book.points.push(deep);
        book.check_points();
        let ids: Vec<u32> = told(&book).into_iter().map(|(_, id)| id).collect();
        let single: BTreeSet<u32> = ids.iter().copied().collect();
        assert_eq!((single.len(), ids.len()), (3 + DEEP, 3 + DEEP));
        assert!(!single.contains(&0) && book.next >= *single.last().unwrap());
    }
}
