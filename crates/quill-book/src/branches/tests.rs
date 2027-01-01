use super::*;
use crate::files::Store;
use crate::lanes::{Drawing, Order};
use std::path::Path;

fn book() -> (Book, [u32; 3], [u32; 2]) {
    let mut book = Book::new("a");
    let lines = [Kind::Main, Kind::Side, Kind::Side];
    let lines = lines.map(|kind| book.note(Note::new(kind, &format!("{kind:?}"), "x")));
    let events = [Kind::Event, Kind::Minor];
    let events = events.map(|kind| book.note(Note::new(kind, &format!("{kind:?}"), "x")));
    (book, lines, events)
}

#[test]
fn an_event_touches_several_lines_and_the_first_one_is_in_the_old_field() {
    let (mut book, lines, [event, other]) = book();
    assert!(book.touch_lines(event, &[lines[1], lines[0], lines[1], 999]));
    assert_eq!(book.touched(event), [lines[1], lines[0]]);
    let note = book.notes.iter().find(|own| own.id == event).unwrap();
    assert_eq!(note.touches, Some(lines[1]));
    assert_eq!(book.branches.events[0].lines, [lines[0]]);
    assert!(book.touch_line(event, lines[2], true));
    assert!(book.touch_line(event, lines[1], false));
    assert_eq!(book.touched(event), [lines[0], lines[2]]);
    assert!(!book.touch_lines(lines[0], &[lines[1]]) && !book.touch_lines(999, &lines));
    assert!(book.touch_lines(event, &[]) && book.touched(event).is_empty());
    assert!(book.branches.is_empty() && book.touched(other).is_empty());
}

#[test]
fn a_line_leaves_and_joins_only_at_events_and_never_itself() {
    let (mut book, [main, one, two], [event, other]) = book();
    assert!(book.leave_at(one, event, Some(main)) && book.join_at(one, other, None));
    assert!(!book.leave_at(one, event, Some(one)) && !book.leave_at(one, main, None));
    assert!(!book.leave_at(event, event, None) && !book.join_at(two, event, Some(event)));
    let own = book.branches.of(one).unwrap();
    assert_eq!(own.leaves.as_ref().unwrap().line, Some(main));
    assert_eq!(own.joins.as_ref().unwrap().event, other);
    book.set_idea(one, true);
    book.leave_nowhere(one);
    book.join_nowhere(one);
    assert!(book.branches.is_idea(one) && !book.branches.is_empty());
    book.set_idea(one, false);
    assert!(book.branches.is_empty());
}

#[test]
fn a_deleted_event_takes_its_forks_along() {
    let (mut book, [main, one, _], [event, other]) = book();
    book.touch_lines(event, &[main, one]);
    let new = book.branch_off(event).unwrap();
    assert_eq!(book.notes.last().unwrap().kind, Kind::Side);
    let from = book.branches.of(new).unwrap().leaves.as_ref().unwrap();
    assert_eq!((from.event, from.line), (event, Some(main)));
    book.join_at(new, other, Some(main));
    book.drop_note(event);
    let own = book.branches.of(new).unwrap();
    assert!(own.leaves.is_none() && own.joins.is_some());
    assert!(book.branches.events.is_empty() && book.branch_off(event).is_none());
    book.drop_note(main);
    assert!(book.branches.is_empty());
}

#[test]
fn an_event_keeps_its_kind_when_it_is_moved() {
    let (mut book, _, [event, other]) = book();
    assert!(book.order_event(other, event, false) && !book.order_event(999, event, true));
    let kinds: Vec<Kind> = book.notes.iter().skip(3).map(|own| own.kind).collect();
    assert_eq!(kinds, [Kind::Minor, Kind::Event]);
}

fn paths(folder: &Path) -> Vec<String> {
    let entries = std::fs::read_dir(folder).unwrap();
    let names = entries.map(|entry| entry.unwrap().file_name().into_string().unwrap());
    names.filter(|name| name.starts_with("timeline")).collect()
}

#[test]
fn branches_have_a_file_of_their_own_only_when_there_are_some() {
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().join("a");
    let (mut book, [main, one, _], [event, other]) = book();
    let mut store = Store::create(&folder, &book).unwrap();
    assert!(paths(&folder).is_empty());
    book.touch_lines(event, &[main, one]);
    book.leave_at(one, event, Some(main));
    book.join_at(one, other, None);
    book.set_idea(one, true);
    store.save(&book).unwrap();
    assert_eq!(paths(&folder), ["timeline.json"]);
    drop(store);
    let opened = Store::open(&folder).unwrap();
    assert!(opened.damages.is_empty(), "{:?}", opened.damages);
    assert_eq!(opened.book.branches, book.branches);
    assert_eq!(opened.book.touched(event), [main, one]);
    let (mut store, mut book) = (opened.store, opened.book);
    book.touch_lines(event, &[main]);
    book.leave_nowhere(one);
    book.join_nowhere(one);
    book.set_idea(one, false);
    store.save(&book).unwrap();
    assert!(paths(&folder).is_empty());
}

#[test]
fn unknown_words_in_the_file_stay_and_a_damaged_file_is_kept_aside() {
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().join("a");
    let (mut book, [_, one, _], [event, _]) = book();
    book.leave_at(one, event, None);
    drop(Store::create(&folder, &book).unwrap());
    let file = folder.join("timeline.json");
    let text = std::fs::read_to_string(&file).unwrap();
    let text = text.replacen('{', "{\n\"shade\": \"later\",", 1);
    std::fs::write(&file, text).unwrap();
    let opened = Store::open(&folder).unwrap();
    let (mut store, mut book) = (opened.store, opened.book);
    book.set_idea(one, true);
    store.save(&book).unwrap();
    drop(store);
    let text = std::fs::read_to_string(&file).unwrap();
    assert!(text.contains("later") && text.contains("is_idea"));
    std::fs::write(&file, "{ \"events\": 7").unwrap();
    let opened = Store::open(&folder).unwrap();
    assert_eq!(opened.damages[0].path, "timeline.json");
    let (mut store, mut book) = (opened.store, opened.book);
    assert!(book.branches.is_empty() && book.notes.len() == 5);
    book.leave_at(one, event, None);
    store.save(&book).unwrap();
    let names = paths(&folder);
    assert_eq!(names.len(), 2, "{names:?}");
    let wild = "{\"events\":[{\"event\":999,\"lines\":[999]}],\
                \"lines\":[{\"line\":999,\"leaves\":{\"event\":999,\"line\":999}}]}";
    drop(store);
    std::fs::write(&file, wild).unwrap();
    let opened = Store::open(&folder).unwrap();
    let drawing = Drawing::of(&opened.book, Order::Happened);
    assert!(drawing.bends.is_empty() && drawing.marks.len() == 2);
}

#[test]
fn what_was_linked_by_hand_stays_when_its_turn_is_read_again() {
    let (mut book, [main, one, two], [event, other]) = book();
    for note in &mut book.notes {
        note.from = Some(5);
    }
    let gone = BTreeSet::from([5]);
    let ids = |book: &Book| book.notes.iter().map(|own| own.id).collect::<Vec<_>>();
    let mut plain = book.clone();
    plain.touch_lines(event, &[main]);
    plain.forget(&gone);
    assert!(plain.notes.is_empty());
    let mut linked = book.clone();
    linked.touch_line(event, one, true);
    linked.forget(&gone);
    assert_eq!(ids(&linked), [one, event]);
    assert_eq!(linked.touched(event), [one]);
    let mut forked = book.clone();
    forked.leave_at(two, other, Some(main));
    forked.forget(&gone);
    assert_eq!(ids(&forked), [main, two, other]);
    let point = book.add_point(None, "The bell rings.").unwrap();
    book.point_mut(point).unwrap().lines.push(one);
    book.forget(&gone);
    assert_eq!(ids(&book), [one]);
}
