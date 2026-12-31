use crate::book::Book;
use crate::points::{Point, walk};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Before,
    Inside,
    After,
}

fn carry<T>(all: &mut Vec<T>, from: usize, to: usize, is_after: bool) -> bool {
    if from == to || from >= all.len() || to >= all.len() {
        return false;
    }
    let own = all.remove(from);
    let to = if from < to { to - 1 } else { to };
    all.insert(to + usize::from(is_after), own);
    true
}

impl Book {
    pub fn place_chapter(&mut self, id: u32, other: u32, is_after: bool) -> bool {
        let (from, to) = (self.order(id), self.order(other));
        let is_moved = carry(&mut self.chapters, from, to, is_after);
        if is_moved {
            self.kept.clear();
            self.arrange();
        }
        is_moved
    }

    pub fn place_note(&mut self, id: u32, other: u32, is_after: bool) -> bool {
        let place = |id: u32| self.notes.iter().position(|note| note.id == id);
        let (Some(from), Some(to)) = (place(id), place(other)) else {
            return false;
        };
        let kind = self.notes[to].kind;
        let section = self.notes[to].section.clone();
        let is_moved = carry(&mut self.notes, from, to, is_after);
        if let Some(note) = self.notes.iter_mut().find(|note| note.id == id) {
            (note.kind, note.section) = (kind, section);
        }
        is_moved
    }

    pub fn unplanned(&self) -> Vec<u32> {
        let points = walk(&self.points).into_iter();
        let known: BTreeSet<u32> = points.filter_map(|(_, point)| point.chapter).collect();
        let ids = self.chapters.iter().map(|chapter| chapter.id);
        ids.filter(|id| !known.contains(id)).collect()
    }

    pub fn plan_chapters(&mut self) {
        let mut last = None;
        for id in self.chapters.iter().map(|own| own.id).collect::<Vec<_>>() {
            let points = walk(&self.points).into_iter();
            let mut own = points.filter(|(_, point)| point.chapter == Some(id));
            if let Some((_, point)) = own.next() {
                last = Some(point.id);
                continue;
            }
            drop(own);
            let title = self.chapter(id).map(|own| own.title.clone());
            let title = title.unwrap_or_default();
            let Some(new) = self.add_point(last, &title) else {
                return;
            };
            let is_written = !self.text(id).trim().is_empty();
            if let Some(point) = self.point_mut(new) {
                point.chapter = Some(id);
                if is_written {
                    point.stand = crate::Stand::Written;
                }
            }
            last = Some(new);
        }
    }

    pub fn planned_order(&self) -> Vec<u32> {
        fn add(points: &[Point], order: &mut Vec<u32>) {
            for point in points {
                if let Some(id) = point.chapter.filter(|id| !order.contains(id)) {
                    order.push(id);
                }
                add(&point.points, order);
            }
        }
        let mut order = Vec::new();
        add(&self.points, &mut order);
        order.retain(|id| self.chapter(*id).is_some());
        let planned: BTreeSet<u32> = order.iter().copied().collect();
        let mut order = order.into_iter();
        let ids = self.chapters.iter().map(|chapter| chapter.id);
        ids.map(|id| {
            if planned.contains(&id) {
                order.next().unwrap_or(id)
            } else {
                id
            }
        })
        .collect()
    }

    pub fn is_as_planned(&self) -> bool {
        let ids = self.chapters.iter().map(|chapter| chapter.id);
        self.planned_order().into_iter().eq(ids)
    }

    pub fn follow_plan(&mut self) {
        let order = self.planned_order();
        let place = |id: u32| order.iter().position(|own| *own == id);
        self.chapters.sort_by_key(|chapter| place(chapter.id));
        self.kept.clear();
        self.arrange();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Kind, Note, Stand};

    fn book() -> (Book, [u32; 4]) {
        let mut book = Book::new("a");
        let ids = ["One", "Two", "Three", "Four"].map(|title| {
            let id = book.new_chapter(title);
            book.rewrite(id, &format!("Text of {title}."));
            id
        });
        (book, ids)
    }

    fn titles(book: &Book) -> String {
        let titles = book.chapters.iter().map(|own| own.title.as_str());
        titles.collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn a_chapter_goes_to_any_place_with_its_text() {
        let (mut book, [one, two, three, four]) = book();
        assert!(book.place_chapter(one, three, true));
        assert_eq!(titles(&book), "Two Three One Four");
        assert!(book.place_chapter(four, two, false));
        assert_eq!(titles(&book), "Four Two Three One");
        assert!(!book.place_chapter(two, two, true) && !book.place_chapter(99, two, true));
        for (id, title) in [(one, "One"), (two, "Two"), (three, "Three"), (four, "Four")] {
            assert_eq!(book.text(id), format!("Text of {title}."));
        }
    }

    #[test]
    fn a_page_goes_beside_another_one_and_into_its_section() {
        let mut book = Book::new("a");
        let ids = ["a", "b", "c"].map(|name| book.note(Note::new(Kind::Event, name, "")));
        let place = book.note(Note::new(Kind::Minor, "d", ""));
        assert!(book.place_note(ids[2], ids[0], false));
        assert!(book.place_note(ids[0], place, true));
        let names: Vec<&str> = book.notes.iter().map(|own| own.name.as_str()).collect();
        assert_eq!(names, ["c", "b", "d", "a"]);
        assert_eq!(book.notes[3].kind, Kind::Minor);
    }

    #[test]
    fn every_chapter_gets_a_point_and_the_chapters_can_follow_the_points() {
        let (mut book, [one, two, three, four]) = book();
        let known = book.add_point(None, "Three comes early").unwrap();
        book.point_mut(known).unwrap().chapter = Some(three);
        assert_eq!(book.unplanned(), [one, two, four]);
        book.plan_chapters();
        assert!(book.unplanned().is_empty() && book.points.len() == 4);
        assert_eq!(book.points[1].stand, Stand::Written);
        let planned: Vec<Option<u32>> = book.points.iter().map(|own| own.chapter).collect();
        assert_eq!(planned, [Some(three), Some(four), Some(one), Some(two)]);
        assert!(!book.is_as_planned());
        book.follow_plan();
        assert_eq!(titles(&book), "Three Four One Two");
        assert!(book.is_as_planned() && book.text(four) == "Text of Four.");
        let extra = book.new_chapter("Five");
        assert!(book.is_as_planned());
        assert_eq!(book.planned_order()[book.order(extra)], extra);
    }
}
