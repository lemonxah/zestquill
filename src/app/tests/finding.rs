use super::*;
use crate::app::finding::Hits;
use crate::pads::Paper;

impl Rig {
    pub fn find_all(&mut self, words: &str, new: &str) {
        self.follow(Command::Find);
        self.tell(Message::Type(Line::Find, words.into()));
        self.tell(Message::Type(Line::New, new.into()));
        let places = |rig: &Self| ["All", "Word", "Aa"].map(|name| rig.place_of(name));
        let before = places(self);
        self.tell(Message::Hits(Hits::List));
        assert_eq!(places(self), before);
    }

    fn ticks(&self) -> Vec<bool> {
        let project = self.app.project.as_ref().unwrap();
        let rows = project.finding.rows.iter();
        rows.map(|row| !row.is_off).collect()
    }

    fn is_hit_free(&self) -> bool {
        let page = &self.app.project.as_ref().unwrap().page;
        let hit = page.point_of(page.at).unwrap();
        let mut shown = self.simulator();
        let list = shown.find(selector::id(Paper::Page.hits())).unwrap();
        let text = shown.find(selector::id(PAGE)).unwrap().bounds();
        text.y + hit.y >= list.bounds().y + list.bounds().height
    }
}

#[test]
fn only_the_ticked_hits_are_replaced() {
    let mut rig = Rig::sample();
    rig.follow(Command::GoToChapter(rig.book().chapters[0].id));
    rig.find_all("jem", "Anna");
    assert_eq!(rig.ticks(), [true; 4]);
    rig.show("hits");
    let before = (rig.frames(), rig.place_of("All"), rig.place_of("Word"));
    rig.tell(Message::Hits(Hits::Tick(1, false)));
    rig.tell(Message::Hits(Hits::Tick(3, false)));
    assert!(rig.tells("\u{201c}All\u{201d} replaces 2 of 4"));
    rig.show("hits-some");
    let now = (rig.frames(), rig.place_of("All"), rig.place_of("Word"));
    assert_eq!(now, before);
    rig.click("All");
    assert!(rig.tells("Replaced at 2 places."));
    let text = rig.text(0);
    assert!(text.contains("by the time Anna reached") && text.contains("\n\nJem put the coins"));
    assert!(rig.text(1).contains("Jem turned it over"));
    assert_eq!(rig.ticks(), [false, false]);
    rig.follow(Command::Undo);
    assert_eq!((rig.text(0).as_str(), rig.text(1).as_str()), (TEXT, MORE));
    rig.tell(Message::Hits(Hits::All(true)));
    rig.tell(Message::Shade(Shade::Light));
    rig.show("hits-light");
    rig.tell(Message::Escape);
    assert!(rig.ticks().is_empty());
}

#[test]
fn a_row_of_the_list_leads_to_its_place_which_is_not_covered() {
    let mut rig = Rig::sample();
    rig.find_all("the", "");
    let many = rig.ticks().len();
    assert!(many > 20, "{many}");
    for place in [many - 1, 0, many / 2, 3] {
        rig.tell(Message::Hits(Hits::Go(place)));
        let page = &rig.app.project.as_ref().unwrap().page;
        assert_eq!(
            (page.hit, page.selected().to_lowercase()),
            (place, "the".into())
        );
        assert!(rig.is_hit_free(), "{place}");
    }
    rig.show("hits-many");
    for _ in 0..many {
        rig.follow(Command::NextHit(false));
        assert!(rig.is_hit_free());
    }
}

#[test]
fn the_list_goes_on_while_the_text_changes() {
    let mut rig = Rig::sample();
    rig.find_all("jem", "Anna");
    rig.tell(Message::Hits(Hits::Tick(3, false)));
    let start = Motion::By(Step::Start);
    rig.act(Act::Go(start, false));
    rig.write("Jem slept. ");
    assert_eq!(rig.ticks(), [true, true, true, true, false]);
}

#[test]
fn a_pad_has_a_list_of_its_own() {
    let mut rig = Rig::sample();
    rig.follow(Command::NewPad);
    rig.write("The dog came. The dog slept. No dog barked.");
    rig.find_all("dog", "cat");
    let id = rig.pad_shown().unwrap();
    let paper = Paper::Pad(id);
    assert_eq!(rig.project().sought(paper).0.rows.len(), 3);
    rig.tell(Message::On(
        paper,
        Box::new(Message::Hits(Hits::Tick(1, false))),
    ));
    rig.show("hits-pad");
    rig.click("All");
    let text = "The cat came. The dog slept. No cat barked.";
    assert_eq!(rig.book().pad(id).unwrap().text, text);
    rig.click("Undo");
    assert!(
        rig.book()
            .pad(id)
            .unwrap()
            .text
            .starts_with("The dog came.")
    );
}

#[test]
fn a_list_of_thousands_stays_quick() {
    let mut rig = Rig::new();
    rig.make("Long");
    let chapter = [TEXT, MORE].join("\n\n").repeat(40);
    for _ in 0..10 {
        rig.write(&chapter);
        rig.follow(Command::NewChapter);
    }
    rig.follow(Command::GoToChapter(rig.book().chapters[0].id));
    let start = Instant::now();
    rig.find_all("the", "a");
    let listed = start.elapsed();
    assert!(rig.ticks().len() > 4000);
    let start = Instant::now();
    rig.write("x");
    let typed = start.elapsed();
    let start = Instant::now();
    drop(rig.app.view());
    let seen = start.elapsed();
    println!(
        "{} hits: listed {listed:?}, letter {typed:?}, view {seen:?}",
        rig.ticks().len()
    );
    assert!(
        typed.as_millis() < 150 && seen.as_millis() < 20,
        "{typed:?} {seen:?}"
    );
}
