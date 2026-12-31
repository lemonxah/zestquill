use super::*;
use quill_book::ties::Tie;
use quill_book::{Book, Entry, Relation, Stand};

const POINTS: [(&str, &[&str]); 5] = [
    (
        "Jem comes to the inn, soaked, with four coins and a letter nobody ordered",
        &[],
    ),
    (
        "The night under the roof",
        &[
            "The dog under the floor barks and is told to be quiet",
            "A note lies beside the bowl: Who are you, then?",
            "Mara burns something in the stove",
        ],
    ),
    ("Mara finds out who sent it", &[]),
    ("The ford is closed", &[]),
    ("Two riders come from the north and ask for the letter", &[]),
];

impl Rig {
    fn relate(&mut self, from: &str, to: &str, text: &str) {
        self.project().change_card(from, |card| {
            card.relations.push(Relation {
                to: to.into(),
                text: text.into(),
                ..Relation::default()
            });
        });
    }

    fn with_plan(&mut self) {
        self.tell(Message::Section(Section::Idea));
        for (text, inside) in POINTS {
            self.follow(Command::NewPoint(None));
            let id = self.book().points.last().unwrap().id;
            self.put(&Key::Point(id), text);
            for text in inside {
                self.follow(Command::PointUnder(id));
                let own = &self.book().points.last().unwrap().points;
                let own = own.last().unwrap().id;
                self.put(&Key::Point(own), text);
                let name = if own % 2 == 0 { "Jem" } else { "Mara" };
                self.follow(Command::PointCard(own, name.into(), true));
            }
        }
        let first = self.book().points[0].id;
        let chapter = self.book().chapters[0].id;
        self.follow(Command::LinkPoint(first, Some(chapter)));
        self.follow(Command::PointCard(first, "Jem".into(), true));
        self.follow(Command::PointCard(first, "Mara".into(), true));
        self.follow(Command::StandPoint(first, Stand::Written));
        let next = self.book().points[2].id;
        self.follow(Command::StandPoint(next, Stand::Planned));
    }

    fn with_events(&mut self) {
        let events = [
            (Kind::History, "The last war", "forty years ago"),
            (Kind::Event, "Mara writes the letter", "eleven years ago"),
            (Kind::Minor, "The bridge falls", "in spring"),
            (Kind::Event, "Jem is given the letter", "9 November"),
            (Kind::Event, "Jem reaches the inn", "12 November"),
        ];
        for (kind, name, when) in events {
            self.follow(Command::NewNote(kind));
            self.put(&Key::Name, name);
            self.put(&Key::When, when);
            self.put(&Key::Text, "Nobody at the ford speaks of it.");
        }
        let chapter = self.book().chapters[0].id;
        let last = self.book().notes.last().unwrap().id;
        self.follow(Command::NoteChapter(last, Some(chapter)));
        self.follow(Command::Knows(last, "Jem".into(), true));
        self.follow(Command::Knows(last, "Mara".into(), true));
    }

    pub fn show_both(&mut self, name: &str) {
        self.app.told = None;
        self.tell(Message::Shade(Shade::Dark));
        self.show(name);
        self.tell(Message::Shade(Shade::Light));
        self.show(&format!("{name}-light"));
        self.tell(Message::Shade(Shade::Dark));
    }
}

fn order(book: &Book) -> Vec<String> {
    let events = book.notes.iter().filter(|note| note.kind == Kind::Event);
    events.map(|note| note.name.clone()).collect()
}

#[test]
fn the_outline_shows_the_storyline_as_cards() {
    let mut rig = Rig::sample();
    rig.app.settings.is_play = false;
    rig.with_people();
    rig.with_plan();
    rig.tell(Message::Section(Section::Chapters));
    rig.tell(Message::Board(true));
    rig.tell(Message::Choose(Chosen::Nothing));
    rig.show_both("outline");
    let from = rig.place_of(POINTS[4].0).center();
    let to = rig.place_of(POINTS[0].0);
    rig.drag(from, Point::new(to.x + 4.0, to.center_y()));
    let first = rig.book().points[0].clone();
    assert_eq!(first.text, POINTS[4].0);
    rig.follow(Command::PlanChapters);
    assert!(rig.book().unplanned().is_empty());
    rig.tell(Message::Choose(Chosen::Point(rig.book().points[1].id)));
    rig.show_both("outline-point");
    rig.follow(Command::NewPoint(None));
    let new = rig.book().points.last().unwrap().id;
    assert_eq!(rig.project().chosen, Chosen::Point(new));
    rig.put(&Key::Point(new), "The letter is read aloud");
    rig.app.size = Size::new(900.0, 600.0);
    rig.tell(Message::Choose(Chosen::Nothing));
    rig.show("outline-least");
    let known = rig.book().chapters[1].id;
    let goal = Goal::Outline(new);
    rig.project()
        .put(&Thing::Chapter(known), &goal, Side::Inside);
    assert_eq!(rig.book().point(new).unwrap().chapter, Some(known));
}

#[test]
fn relationships_are_a_picture_and_a_list() {
    let mut rig = Rig::sample();
    rig.app.settings.is_play = false;
    rig.with_people();
    rig.tell(Message::Board(true));
    rig.tell(Message::Choose(Chosen::Nothing));
    for name in ["Tam", "Ilse", "Old Berrin", "The miller", "Sister Aud"] {
        rig.with_card(name, &[]);
    }
    rig.relate("Jem", "Mara", "guest\nShe came in from the rain.");
    rig.relate("Tam", "Jem", "brother, has not written for a year");
    rig.relate("Ilse", "Mara", "daughter\nLeft the inn at sixteen.");
    rig.relate("Old Berrin", "Ilse", "taught her to read");
    rig.relate("Old Berrin", "Tam", "owes him a horse");
    rig.tell(Message::Section(Section::Characters));
    rig.app.settings.list.is_open = true;
    rig.tell(Message::Board(true));
    rig.tell(Message::Choose(Chosen::Nothing));
    rig.show_both("ties");
    rig.tell(Message::Choose(Chosen::Card("Ilse".into())));
    rig.show_both("ties-chosen");
    let web = rig.project().web();
    assert_eq!(web.ties.names.len(), 5);
    assert_eq!(web.ties.alone, ["The miller", "Sister Aud"]);
    let has = |own: &Tie| own.there == "guest" && own.back.starts_with("knows");
    assert!(web.ties.ties.iter().any(has), "{:?}", web.ties.ties);
    let goal = Goal::Card("Sister Aud".into());
    let thing = Thing::Card("The miller".into());
    rig.project().put(&thing, &goal, Side::Inside);
    assert_eq!(rig.project().web().ties.names.len(), 7);
}

#[test]
fn events_stand_in_the_order_of_the_story_and_of_the_book() {
    let mut rig = Rig::sample();
    rig.app.settings.is_play = false;
    rig.with_people();
    rig.with_events();
    rig.tell(Message::Board(true));
    rig.tell(Message::Lanes(crate::lanes::Act::Draw(false)));
    rig.show_both("times");
    rig.tell(Message::Choose(Chosen::Nothing));
    let names = order(rig.book());
    let place = |rig: &Rig, text: &str| {
        let texts = rig.texts().into_iter().filter(|own| own.0 == text);
        texts
            .max_by(|one, two| one.1.x.total_cmp(&two.1.x))
            .unwrap()
    };
    let from = place(&rig, &names[2]).1.center();
    let to = place(&rig, &names[0]).1;
    rig.drag(from, Point::new(from.x, to.y + 1.0));
    let now = order(rig.book());
    assert_eq!(now[0], names[2]);
    rig.tell(Message::AsTold(true));
    rig.show_both("times-told");
    let from = place(&rig, &names[0]).1.center();
    let to = place(&rig, "Chapter 2").1.center();
    rig.drag(from, to);
    let chapter = rig.book().chapters[1].id;
    let moved = rig.book().notes.iter().find(|own| own.name == names[0]);
    assert_eq!(moved.unwrap().chapter, Some(chapter));
    rig.follow(Command::Undo);
    let moved = rig.book().notes.iter().find(|own| own.name == names[0]);
    assert_eq!(moved.unwrap().chapter, None);
}

#[test]
fn links_lead_there_and_back_and_follow_a_new_name() {
    let mut rig = Rig::sample();
    rig.app.settings.is_play = false;
    rig.with_people();
    rig.with_world();
    let inn = rig.book().notes.iter().find(|own| own.name == "The inn");
    let inn = inn.unwrap().id;
    rig.follow(Command::GoToEntry(Entry::Note(inn)));
    rig.put(
        &Key::Page,
        "Kept by @Mara, who hides @the post in the cellar.",
    );
    let links = rig.project().around.links.clone();
    assert_eq!(links[0], Entry::Card("Mara".into()));
    assert_eq!(links.len(), 2);
    rig.follow(Command::GoToEntry(links[0].clone()));
    assert_eq!(rig.project().section, Section::Characters);
    assert_eq!(rig.project().around.named_by, [Entry::Note(inn)]);
    rig.show_both("links");
    rig.tell(Message::Type(Line::Name, "Marabel".into()));
    rig.follow(Command::TakeCardName);
    rig.follow(Command::GoToEntry(links[1].clone()));
    rig.put(&Key::Name, "The letter riders");
    rig.follow(Command::GoToEntry(Entry::Note(inn)));
    let page = fields::note(rig.book(), inn).unwrap().page.clone();
    let wanted = "Kept by @Marabel, who hides @The letter riders in the cellar.";
    assert_eq!(page, wanted);
    assert_eq!(rig.project().around.links.len(), 2);
}
