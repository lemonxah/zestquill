use super::*;
use crate::branches::Fork;

#[test]
fn a_branch_of_a_branch_leaves_and_joins_with_curves() {
    let mut made = Made::new(4);
    let main = made.line(Kind::Main, "Main");
    let one = made.line(Kind::Side, "One");
    let two = made.line(Kind::Side, "Two");
    let start = made.event("a", 0, &[main]);
    let split = made.event("b", 1, &[one]);
    made.event("c", 2, &[two]);
    let end = made.event("d", 3, &[one]);
    let last = made.event("e", 3, &[main]);
    made.book.leave_at(one, start, None);
    made.book.leave_at(two, split, Some(one));
    made.book.join_at(two, end, Some(one));
    made.book.join_at(one, last, Some(main));
    for drawing in [made.told(), made.happened()] {
        assert_eq!(names(&drawing)[..3], ["Main", "One", "Two"]);
        assert_eq!(drawing.bends.len(), 4);
        let bend = drawing.bends.iter().find(|own| own.event == end).unwrap();
        let mark = drawing.mark(What::Event(end)).unwrap();
        assert_eq!((bend.until, bend.from.1), ((mark.x, 1), 2));
        let first = drawing.bends.iter().find(|own| own.event == start).unwrap();
        assert_eq!((first.from.1, first.until.1), (0, 1));
        assert_eq!(stretch(&drawing, two).end, End::Joined);
        assert_eq!(stretch(&drawing, main).end, End::Open);
        assert!(stretch(&drawing, one).from <= first.until.0);
    }
}

#[test]
fn a_fork_at_an_event_of_the_line_itself_ends_there() {
    let mut made = Made::new(3);
    let main = made.line(Kind::Main, "Main");
    let side = made.line(Kind::Side, "Side");
    made.event("a", 0, &[main]);
    let own = made.event("b", 1, &[side]);
    made.event("c", 2, &[main]);
    made.book.leave_at(side, own, Some(main));
    let drawing = made.happened();
    let mark = drawing.mark(What::Event(own)).unwrap();
    assert_eq!(drawing.bends[0].until, (mark.x, 1));
    assert!(drawing.bends[0].from.0 < mark.x);
    made.book.leave_nowhere(side);
    made.book.join_at(side, own, Some(main));
    let drawing = made.happened();
    assert_eq!((drawing.bends[0].from.1, drawing.bends[0].until.1), (1, 0));
    made.book.join_at(side, own, None);
    assert!(made.happened().bends.is_empty());
}

#[test]
fn an_event_that_touches_several_lines_is_one_mark() {
    let mut made = Made::new(1);
    let lines = ["A", "B", "C"].map(|name| made.line(Kind::Main, name));
    let all = made.event("all", 0, &[lines[2], lines[0]]);
    made.event("between", 0, &[lines[1]]);
    let told = made.told();
    let mark = told.mark(What::Event(all)).unwrap();
    assert_eq!((mark.lane, mark.others.as_slice()), (2, [0].as_slice()));
    assert!(told.marks[1].x > mark.x);
    made.book.leave_at(lines[0], all, Some(lines[2]));
    assert!(
        made.told()
            .mark(What::Event(all))
            .unwrap()
            .others
            .is_empty()
    );
}

#[test]
fn a_closed_line_ends_and_a_line_without_a_start_begins_at_its_first_event() {
    let mut made = Made::new(2);
    let line = made.line(Kind::Side, "Side");
    let empty = made.line(Kind::Side, "Empty");
    let first = made.event("a", 0, &[line]);
    let last = made.event("b", 1, &[line]);
    made.book
        .notes
        .iter_mut()
        .find(|own| own.id == line)
        .unwrap()
        .state = State::Closed;
    let told = made.told();
    let own = stretch(&told, line);
    assert_eq!(own.from, told.mark(What::Event(first)).unwrap().x);
    assert!(own.until > told.mark(What::Event(last)).unwrap().x && own.end == End::Closed);
    let empty = told.lane_of(Row::Line(empty)).unwrap();
    assert!(told.lanes[empty].stretch.is_none() && told.bends.is_empty());
}

#[test]
fn broken_links_and_loops_do_no_harm() {
    let mut made = Made::new(2);
    let lines = ["A", "B", "C"].map(|name| made.line(Kind::Side, name));
    let events: Vec<u32> = (0..3)
        .map(|place| made.event(&place.to_string(), place, &[lines[place]]))
        .collect();
    for place in 0..3 {
        let (line, next) = (lines[place], lines[(place + 1) % 3]);
        made.book
            .leave_at(line, events[(place + 1) % 3], Some(next));
        made.book.join_at(line, events[(place + 2) % 3], Some(next));
    }
    assert_eq!((made.told().bends.len(), made.told().lanes.len()), (6, 4));
    assert_eq!(made.happened().bends.len(), 6);
    let mut own = made.book.branches.lines[0].clone();
    own.leaves = Some(Fork {
        event: 999,
        line: Some(888),
        ..Fork::default()
    });
    own.joins = Some(Fork {
        event: events[0],
        line: Some(777),
        ..Fork::default()
    });
    made.book.branches.lines = vec![own];
    made.book.branches.events.push(crate::branches::Touch {
        event: 5555,
        lines: vec![1, 2, 3],
        ..Default::default()
    });
    assert!(made.told().bends.is_empty());
    made.book.notes.retain(|note| note.id != events[1]);
    assert_eq!(made.told().marks.len(), 2);
}
