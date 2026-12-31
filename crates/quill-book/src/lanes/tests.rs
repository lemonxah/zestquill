use super::*;
use crate::notes::{Kind, Note};
use crate::points::Stand;
use std::time::{Duration, Instant};

mod forks;

struct Made {
    book: Book,
    chapters: Vec<u32>,
}

impl Made {
    fn new(chapters: usize) -> Self {
        let mut book = Book::new("a");
        let chapters = (1..=chapters).map(|count| {
            let id = book.new_chapter(&format!("Part {count}"));
            book.rewrite(id, "Rain falls on the ford.");
            id
        });
        let chapters = chapters.collect();
        Self { book, chapters }
    }

    fn line(&mut self, kind: Kind, name: &str) -> u32 {
        self.book.note(Note::new(kind, name, ""))
    }

    fn event(&mut self, name: &str, chapter: usize, lines: &[u32]) -> u32 {
        let id = self.book.note(Note {
            chapter: self.chapters.get(chapter).copied(),
            when: format!("day {name}"),
            ..Note::new(Kind::Event, name, "")
        });
        self.book.touch_lines(id, lines);
        id
    }

    fn told(&self) -> Drawing {
        checked(Drawing::of(&self.book, Order::Told))
    }

    fn happened(&self) -> Drawing {
        checked(Drawing::of(&self.book, Order::Happened))
    }
}

fn checked(drawing: Drawing) -> Drawing {
    let lanes = drawing.lanes.len();
    let mut from = 0.0;
    for column in &drawing.columns {
        assert!(column.from == from && column.wide > 0.0);
        from += column.wide;
    }
    for mark in &drawing.marks {
        let own = &drawing.columns[mark.column];
        assert!(
            mark.x >= own.from && mark.x < own.from + own.wide,
            "{mark:?}"
        );
        assert!(mark.lane < lanes && mark.others.iter().all(|other| *other < lanes));
        assert!(mark.room >= 0.0 && !mark.others.contains(&mark.lane));
    }
    for bend in &drawing.bends {
        assert!(
            bend.from.0 <= bend.until.0 && bend.from.1 != bend.until.1,
            "{bend:?}"
        );
        assert!(bend.until.0 - bend.from.0 <= BEND * 2.4 + 0.1);
    }
    let mut taken: Vec<(usize, u32)> = Vec::new();
    for mark in &drawing.marks {
        for lane in mark.others.iter().chain([&mark.lane]) {
            let own = (*lane, mark.x as u32);
            assert!(!taken.contains(&own), "two marks at {own:?}");
            taken.push(own);
        }
    }
    drawing
}

fn names(drawing: &Drawing) -> Vec<&str> {
    drawing
        .lanes
        .iter()
        .map(|lane| lane.name.as_str())
        .collect()
}

fn stretch(drawing: &Drawing, line: u32) -> Stretch {
    let lane = drawing.lane_of(Row::Line(line)).unwrap();
    drawing.lanes[lane].stretch.unwrap()
}

#[test]
fn an_empty_book_and_a_single_event_are_drawn() {
    let none = Drawing::of(&Book::new("a"), Order::Happened);
    assert_eq!((none.marks.len(), names(&none)), (0, vec!["No storyline"]));
    assert!(none.spot(10.0, 0).is_some() && none.spot(10.0, 1).is_none());
    let mut made = Made::new(0);
    made.event("The bridge falls", 0, &[]);
    for drawing in [made.told(), made.happened()] {
        assert_eq!((drawing.marks.len(), drawing.columns.len()), (1, 1));
        assert_eq!(drawing.lanes[drawing.marks[0].lane].row, Row::Loose);
        assert!(!drawing.marks[0].is_written);
    }
}

#[test]
fn chapters_or_days_are_the_columns() {
    let mut made = Made::new(3);
    let line = made.line(Kind::Main, "The letter");
    made.event("b", 2, &[line]);
    made.event("a", 0, &[line]);
    made.event("c", 9, &[]);
    let told = made.told();
    let heads: Vec<&str> = told.columns.iter().map(|own| own.title.as_str()).collect();
    assert_eq!(
        heads,
        ["1. Part 1", "2. Part 2", "3. Part 3", "In no chapter"]
    );
    assert_eq!(told.marks[0].column, 2);
    let happened = made.happened();
    let heads: Vec<&str> = happened
        .columns
        .iter()
        .map(|own| own.title.as_str())
        .collect();
    assert_eq!(heads, ["day b", "day a", "day c"]);
    let second = made.chapters[1];
    let here = told.here(1, second).unwrap();
    assert_eq!(here.0, told.columns[1].from);
    let (from, until) = happened.here(1, second).unwrap();
    assert!(from == until && from == happened.marks[1].x);
    assert!(made.happened().here(0, 999).is_some() && told.here(0, 999).is_none());
}

#[test]
fn history_stands_before_the_first_chapter_and_main_lines_come_first() {
    let mut made = Made::new(2);
    let side = made.line(Kind::Side, "The dog");
    let main = made.line(Kind::Main, "The letter");
    made.event("a", 0, &[side]);
    made.event("b", 1, &[main]);
    let war = made.book.note(Note::new(Kind::History, "The last war", ""));
    let told = made.told();
    let wanted = [
        "History of the world",
        "The letter",
        "The dog",
        "No storyline",
    ];
    assert_eq!(names(&told), wanted);
    assert_eq!(told.columns[0].head, Head::History);
    let own = told.mark(What::Event(war)).unwrap();
    assert_eq!((own.lane, own.column, own.is_written), (0, 0, true));
    assert!(told.lanes[0].stretch.is_none() && told.lanes[1].stretch.is_some());
    let colours: Vec<usize> = told.lanes[1..3].iter().map(|own| own.colour).collect();
    assert_eq!(colours, [1, 0]);
}

#[test]
fn points_are_planned_marks_unless_an_event_stands_for_them() {
    let mut made = Made::new(2);
    let line = made.line(Kind::Main, "The letter");
    let event = made.event("Jem reaches the inn", 0, &[line]);
    let texts = [
        "Jem reaches the inn, soaked, with four coins",
        "Mara finds out who sent it",
        "The ford is closed",
    ];
    let points = texts.map(|text| made.book.add_point(None, text).unwrap());
    for (place, id) in points.into_iter().take(2).enumerate() {
        let chapter = made.chapters[place];
        let point = made.book.point_mut(id).unwrap();
        (point.chapter, point.lines) = (Some(chapter), vec![line]);
        point.stand = Stand::Planned;
    }
    for drawing in [made.told(), made.happened()] {
        let whats: Vec<What> = drawing.marks.iter().map(|own| own.what).collect();
        assert_eq!(whats, [What::Event(event), What::Point(points[1])]);
        assert!(drawing.marks.iter().all(|own| !own.is_written));
    }
    made.book.point_mut(points[0]).unwrap().stand = Stand::Written;
    assert!(made.told().marks[0].is_written);
}

#[test]
fn an_event_is_put_into_another_chapter_line_and_order() {
    let mut made = Made::new(3);
    let main = made.line(Kind::Main, "Main");
    let side = made.line(Kind::Side, "Side");
    let ids = ["a", "b", "c"].map(|name| made.event(name, 0, &[main]));
    let told = made.told();
    let spot = told.spot(told.columns[2].from + 30.0, 1).unwrap();
    assert_eq!(
        (spot.head, spot.beside),
        (Head::Chapter(made.chapters[2]), None)
    );
    made.book.put_event(ids[0], spot);
    let note = |made: &Made, id: u32| {
        let mut notes = made.book.notes.iter();
        notes.find(|own| own.id == id).unwrap().clone()
    };
    let now = note(&made, ids[0]);
    assert_eq!(
        (now.chapter, now.touches),
        (Some(made.chapters[2]), Some(side))
    );
    let happened = made.happened();
    let spot = happened.spot(happened.marks[2].x + 1.0, 0).unwrap();
    assert_eq!(spot.beside, Some((ids[2], true)));
    made.book.put_event(ids[0], spot);
    let order: Vec<u32> = made.book.notes.iter().map(|own| own.id).skip(2).collect();
    assert_eq!(order, [ids[1], ids[2], ids[0]]);
    assert_eq!(note(&made, ids[0]).chapter, Some(made.chapters[2]));
    let first = made.happened().spot(-5.0, 2).unwrap();
    assert_eq!(first.beside, Some((ids[1], false)));
    let new = made.book.new_event(Kind::Minor, first);
    assert_eq!(made.happened().marks[0].what, What::Event(new));
    assert!(made.book.touched(new).is_empty());
}

fn large() -> Made {
    let mut made = Made::new(40);
    let kinds = [Kind::Main, Kind::Side, Kind::Side];
    let lines: Vec<u32> = (0..12)
        .map(|count| made.line(kinds[count % 3], &format!("Line {count}")))
        .collect();
    let mut events = Vec::new();
    for count in 0..300 {
        let own = [lines[count * 7 % 12], lines[count * 5 % 12]];
        let own = if count % 9 == 0 { &own[..] } else { &own[..1] };
        let id = made.event(&format!("Something happens {count}"), count * 40 / 300, own);
        if count % 3 != 0 {
            made.book.notes.last_mut().unwrap().kind = Kind::Minor;
        }
        events.push(id);
    }
    for (place, line) in lines.iter().enumerate().skip(1) {
        let other = lines[place - 1];
        made.book.leave_at(*line, events[place * 9], Some(other));
        made.book
            .join_at(*line, events[299 - place * 9], Some(other));
    }
    for (count, chapter) in made.chapters.clone().into_iter().enumerate() {
        let text = format!("A plan for the part {count} of the long way home");
        let id = made.book.add_point(None, &text).unwrap();
        let point = made.book.point_mut(id).unwrap();
        (point.chapter, point.lines) = (Some(chapter), vec![lines[count % 12]]);
    }
    made
}

#[test]
fn a_long_book_is_laid_out_quickly() {
    let made = large();
    let told = made.told();
    assert_eq!((told.marks.len(), told.lanes.len()), (340, 13));
    assert_eq!(made.happened().marks.len(), 340);
    let mut best = Duration::MAX;
    for order in [Order::Told, Order::Happened].repeat(20) {
        let start = Instant::now();
        let drawing = Drawing::of(&made.book, order);
        best = best.min(start.elapsed());
        assert_eq!(drawing.bends.len(), 22);
    }
    println!("300 events, 12 lines, 40 chapters: {best:?}");
    assert!(best < Duration::from_millis(40), "{best:?}");
}
