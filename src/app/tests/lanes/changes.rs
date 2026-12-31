use super::*;

#[test]
fn a_mark_is_dragged_to_another_chapter_and_storyline_and_undone() {
    let mut rig = Rig::with_tale(small);
    rig.tell(Message::AsTold(true));
    let (letter, dog) = (
        rig.note_named("Who wrote the letter?"),
        rig.note_named("The dog under the floor"),
    );
    let chapters: Vec<u32> = rig.book().chapters.iter().map(|own| own.id).collect();
    let from = rig.at_mark("A dog barks");
    let to = rig.below("The note beside the bowl", "Who wrote the letter?");
    let before = rig.book().clone();
    rig.drag(from, to + iced::Vector::new(60.0, 0.0));
    let own = rig.own("A dog barks");
    assert_eq!(
        (own.chapter, own.touches),
        (Some(chapters[1]), Some(letter))
    );
    assert_eq!(own.kind, Kind::Minor);
    assert_eq!(rig.project().chosen, Chosen::Nothing);
    rig.follow(Command::Undo);
    let own = rig.own("A dog barks");
    assert_eq!((own.chapter, own.touches), (Some(chapters[0]), Some(dog)));
    assert_eq!(rig.book().notes, before.notes);
    let history = rig.at_mark("The last war");
    rig.drag(rig.at_mark("A dog barks"), history);
    assert_eq!(rig.book().notes, before.notes);
    rig.tell(Message::AsTold(false));
    let end = rig.at_mark("Jem finds the cellar");
    let to = rig.below("The note beside the bowl", "The dog under the floor");
    rig.drag(end, to - iced::Vector::new(20.0, 0.0));
    let place = |rig: &Rig, name: &str| {
        let mut notes = rig.book().notes.iter();
        notes.position(|own| own.name == name)
    };
    assert!(place(&rig, "Jem finds the cellar") < place(&rig, "The note beside the bowl"));
    let cellar = rig.own("Jem finds the cellar");
    assert_eq!(
        (cellar.chapter, cellar.kind),
        (Some(chapters[2]), Kind::Event)
    );
}

#[test]
fn the_goal_is_shown_while_dragging_and_a_point_of_the_storyline_moves_too() {
    let mut rig = Rig::with_tale(small);
    rig.tell(Message::AsTold(true));
    let point = rig.book().points[0].id;
    let own = Hit::Mark(What::Point(point));
    let size = rig.app.style.size;
    let at = rig
        .app
        .project
        .as_ref()
        .unwrap()
        .spot_of(own, size)
        .unwrap();
    let from = rig.drawn().position() + iced::Vector::new(at.x, at.y);
    let to = rig.below("The note beside the bowl", "Who wrote the letter?");
    let to = to + iced::Vector::new(40.0, 0.0);
    rig.tell(Message::Lift(Some(Thing::Point(point))));
    let mut shown = rig.simulator();
    shown.point_at(to);
    let picture = shown.snapshot(&rig.app.style.theme()).unwrap();
    if let Ok(folder) = std::env::var("QUILL_PICTURES") {
        let path = Path::new(&folder).join("lanes-dragged.png");
        let _ = std::fs::remove_file(Path::new(&folder).join("lanes-dragged-tiny-skia.png"));
        picture.matches_image(path).unwrap();
    }
    drop(shown);
    rig.tell(Message::Lift(None));
    rig.drag(from, to);
    let second = rig.book().chapters[1].id;
    let letter = rig.note_named("Who wrote the letter?");
    let own = rig.book().point(point).unwrap();
    assert_eq!(
        (own.chapter, own.lines.as_slice()),
        (Some(second), [letter].as_slice())
    );
    rig.follow(Command::Undo);
    let third = rig.book().chapters[2].id;
    assert_eq!(rig.book().point(point).unwrap().chapter, Some(third));
}

#[test]
fn an_event_of_the_list_can_be_dropped_on_the_drawing() {
    let mut rig = Rig::with_tale(small);
    rig.tell(Message::AsTold(true));
    let list = rig.texts().into_iter();
    let mut list = list.filter(|own| own.0 == "The bridge falls");
    let from = list.next().unwrap().1.center();
    let to = rig.below("Jem reaches the inn", "The dog under the floor");
    rig.drag(from, to);
    let own = rig.own("The bridge falls");
    let dog = rig.note_named("The dog under the floor");
    let first = rig.book().chapters[0].id;
    assert_eq!((own.chapter, own.touches), (Some(first), Some(dog)));
}

#[test]
fn an_empty_place_and_the_bars_drag_the_view() {
    let mut rig = Rig::with_tale(large);
    rig.tell(Message::AsTold(true));
    let name = "The bell rings at night 15";
    let slide = |rig: &mut Rig, from: Point, by: iced::Vector| {
        let left = mouse::Button::Left;
        let position = from + by;
        let mut shown = rig.simulator();
        shown.point_at(from);
        shown.simulate([Event::Mouse(mouse::Event::ButtonPressed(left))]);
        shown.point_at(position);
        shown.simulate([Event::Mouse(mouse::Event::CursorMoved { position })]);
        shown.simulate([Event::Mouse(mouse::Event::ButtonReleased(left))]);
        let messages: Vec<Message> = shown.into_messages().collect();
        messages.into_iter().for_each(|message| rig.tell(message));
    };
    let (before, drawn) = (rig.at_mark(name), rig.drawn());
    let empty = before + iced::Vector::new(30.0, 14.0);
    slide(&mut rig, empty, iced::Vector::new(-70.0, -30.0));
    let now = rig.at_mark(name);
    let end = before - iced::Vector::new(70.0, 30.0);
    assert!(now.distance(end) < 1.0, "{now:?} {end:?}");
    assert_eq!(rig.project().chosen, Chosen::Nothing);
    let bar = Point::new(drawn.x + 200.0, drawn.y + drawn.height - 5.0);
    slide(&mut rig, bar, iced::Vector::new(20.0, 0.0));
    let slid = rig.at_mark(name);
    assert!(slid.x < now.x - 200.0 && slid.y == now.y);
    let bar = Point::new(drawn.x + drawn.width - 5.0, drawn.y + 120.0);
    slide(&mut rig, bar, iced::Vector::new(0.0, 400.0));
    let last = rig.at_mark("Mara and her daughter");
    assert!(last.y < drawn.y + drawn.height);
}
