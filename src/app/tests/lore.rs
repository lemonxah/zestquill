use super::play::{GOOSE, HERS};
use super::*;
use crate::lore::{ENTRIES, FIRST, FOOT, Message as Own, PASTE};
use iced::widget::Id;
use iced::widget::text_editor::{Action, Edit};
use quill_book::Entry;
use quill_local::{Mind, News as Heard, State};
use quill_mate::lore::{Choice, Pick, Slot, Sort};
use quill_mate::{Job, Question};
use serde_json::{Value, json};
use std::sync::Arc;

const LORE: &str = "# The Marsh

This is a quiet fantasy with some mystery in it.

## Characters

### Ilse Marrow
She draws maps for whoever pays. She is thirty-four, thin and long-armed. She does not trust \
Corin.

### Corin Thale
Corin, called the Reeve, keeps order in Low Harrow. He limps. He is afraid of deep water and \
tells nobody.

## Places

### Low Harrow
A village on stilts, built of black wood. Everything smells of smoke and salt. The bell house is \
the oldest building.

## Rules
Maps are law. A sealed map is true in court.

## The storyline
1. Ilse comes to Low Harrow.
2. Then the Reeve finds the copy of the map.

## Open questions
Who cut the rope of the bell?

## Later notes
Ilse is thirty-one when it begins.

The bread here is always grey and nobody complains about it.";

fn lore(own: Own) -> Message {
    Message::Lore(own)
}

fn paste(text: &str) -> Action {
    Action::Edit(Edit::Paste(Arc::new(text.into())))
}

fn place(question: &Question, text: &str) -> usize {
    let mut lines = question.words.lines();
    let own = lines.find_map(|line| {
        let line = line.trim_start_matches("## ").strip_prefix('[')?;
        let (number, own) = line.split_once("] ")?;
        own.contains(text).then(|| number.parse().ok())?
    });
    own.unwrap_or(99)
}

fn answer(question: &Question) -> Value {
    let at = |text: &str| place(question, text);
    let system = &question.system;
    if system.contains("needs a page of its own") {
        return json!({"entries": [
            ["Ilse Marrow", "person", ["Ilse"]],
            ["Corin Thale", "person", ["Corin", "the Reeve"]],
            ["Low Harrow", "place", []],
        ]});
    }
    if system.contains("Go through the sentences once") {
        return json!({"facts": [
            [at("She draws"), "Ilse Marrow", "what", "draws maps for whoever pays"],
            [at("She is"), "Ilse Marrow", "looks", "thin and long-armed"],
            [at("She is"), "Ilse Marrow", "age", "thirty-four"],
            [at("She does"), "Ilse Marrow", "relation", "does not trust Corin"],
            [at("keeps order"), "Corin Thale", "what", "keeps order in Low Harrow"],
            [at("He limps"), "Corin Thale", "looks", "limps"],
            [at("He is afraid"), "Corin Thale", "hides", "afraid of deep water and tells nobody"],
            [at("A village"), "Low Harrow", "what", "a village on stilts"],
            [at("smells"), "Low Harrow", "looks", "everything smells of smoke and salt"],
            [at("thirty-one"), "Ilse Marrow", "age", "thirty-one"],
        ]});
    }
    json!({"found": [[at("quiet fantasy"), "genre", "quiet fantasy"]], "pairs": [], "doubts": []})
}

impl Rig {
    fn at_lore(text: &str) -> Self {
        let mut rig = Self::new();
        rig.app.play_on_paper();
        rig.make("The Salt Maps");
        rig.open_lore();
        rig.tell(lore(Own::Pasted(paste(text))));
        rig
    }

    fn open_lore(&mut self) {
        self.follow(Command::Lore);
        self.app.play_ready();
    }

    fn lore_asked(&mut self) -> Question {
        let question = self.app.play_asked().expect("nothing is asked");
        assert!(question.job == Job::Lore && question.number >= FIRST);
        question
    }

    fn lore_heard(&mut self) -> bool {
        let Some(question) = self.app.play_asked() else {
            return false;
        };
        let end = Heard::End(answer(&question).to_string());
        self.app.play_heard(question.number, end);
        self.tell(Message::Nothing);
        true
    }

    fn lore_read(text: &str) -> Self {
        let mut rig = Self::at_lore(text);
        rig.tell(lore(Own::Read(true)));
        while rig.lore_heard() {}
        rig
    }

    fn lore_id(&self, name: &str) -> u32 {
        let found = self.app.reader.found().iter();
        let own = found.filter(|found| found.title().starts_with(name));
        own.map(|found| found.id).next().unwrap()
    }

    fn lore_field(&self, id: u32, slot: Slot) -> usize {
        let found = self.app.reader.found().iter().find(|own| own.id == id);
        let fields = &found.unwrap().fields;
        fields.iter().position(|own| own.slot == slot).unwrap()
    }

    fn lore_places(&self) -> Vec<(String, Rectangle)> {
        let mut shown = self.simulator();
        let ids = [BAR, crate::lore::PAGE, PASTE, FOOT];
        let found = ids.into_iter().filter_map(|id| {
            let own = shown.find(selector::id(Id::new(id))).ok()?;
            Some((id.to_owned(), own.bounds()))
        });
        found.collect()
    }

    fn place_of_all(&self, names: &[&str]) -> Vec<Rectangle> {
        names.iter().map(|name| self.place_of(name)).collect()
    }
}

#[test]
fn a_lore_text_becomes_pages_in_one_step() {
    let mut rig = Rig::at_lore(LORE);
    rig.show("lore-1-choose");
    let before = rig.book().clone();
    rig.tell(lore(Own::Read(true)));
    rig.lore_heard();
    rig.show("lore-2-reading");
    while rig.lore_heard() {}
    assert_eq!(*rig.book(), before);
    rig.tell(lore(Own::Entry(rig.lore_id("Ilse"))));
    rig.show("lore-3-look-through");
    rig.click("Take over");
    assert!(!rig.app.is_lore_open());
    let ilse = rig.book().stage.card("Ilse Marrow").unwrap();
    assert_eq!(
        (ilse.look.as_str(), ilse.age),
        ("Thin and long-armed.", None)
    );
    assert_eq!(ilse.relations[0].to, "Corin Thale");
    let corin = rig.book().stage.card("Corin Thale").unwrap();
    assert!(corin.hides.starts_with("Afraid of deep water"));
    let notes = &rig.book().notes;
    let has = |kind: Kind, text: &str| {
        let mut notes = notes.iter().filter(|note| note.kind == kind);
        notes.any(|note| note.words().contains(text) || note.page.contains(text))
    };
    assert!(has(Kind::Place, "Low Harrow: A village"));
    assert!(has(Kind::Rule, "Maps are law"));
    assert!(has(Kind::Promise, "Who cut the rope"));
    assert!(has(Kind::Promise, "which one is right?"));
    assert!(has(Kind::Research, "The bread here is always grey"));
    assert_eq!(rig.book().points.len(), 2);
    assert_eq!(rig.book().genre.main, "fantasy");
    assert_eq!(rig.book().pieces, before.pieces);
    let entry = Entry::Card("Ilse Marrow".into());
    assert!(rig.book().origins_of(&entry).next().is_some());
    rig.show("lore-4-taken");
    let told = rig.app.told.clone().unwrap();
    assert!(told.text.starts_with("Taken over: "), "{}", told.text);
    rig.follow(told.way.unwrap());
    assert!(rig.book().stage.cast.is_empty() && rig.book().notes.is_empty());
    assert!(rig.book().points.is_empty());
    rig.open_lore();
    assert!(rig.app.is_lore_open());
    rig.click("Take over");
    assert!(rig.book().stage.card("Ilse Marrow").is_some());
}

#[test]
fn what_is_in_the_book_is_kept_and_only_added_to() {
    let mut rig = Rig::new();
    rig.app.play_on_paper();
    rig.make("The Salt Maps");
    rig.project().change_things(|book| {
        let mut card = quill_book::Card::new("Ilse", quill_book::Owner::Writer);
        (card.look, card.age) = ("Tall, with a scar.".into(), Some(40));
        book.stage.cast.push(card);
        let mut note = quill_book::Note::new(Kind::Place, "Harrow", "My village.");
        note.is_own = true;
        book.note(note);
    });
    rig.open_lore();
    rig.tell(lore(Own::Pasted(paste(LORE))));
    rig.tell(lore(Own::Read(true)));
    while rig.lore_heard() {}
    let ilse = rig.lore_id("Ilse");
    rig.tell(lore(Own::Entry(ilse)));
    rig.show("lore-5-adds");
    let texts: Vec<String> = rig.texts().into_iter().map(|own| own.0).collect();
    let has = |text: &str| texts.iter().any(|own| own.contains(text));
    assert!(has("Adds to \u{201c}Ilse\u{201d}, which is in the book."));
    assert!(has("\u{201c}Tall, with a scar.\u{201d}") && has("Keep what is there"));
    rig.click("Take over");
    let stage = &rig.book().stage;
    assert_eq!(stage.cast.len(), 2);
    let ilse = stage.card("Ilse").unwrap();
    assert_eq!(
        (ilse.look.as_str(), ilse.age),
        ("Tall, with a scar.", Some(40))
    );
    assert!(ilse.who.starts_with("Draws maps"));
    let places = rig
        .book()
        .notes
        .iter()
        .filter(|note| note.kind == Kind::Place);
    let [place] = places.collect::<Vec<_>>()[..] else {
        panic!("{:?}", rig.book().notes);
    };
    assert_eq!(
        (place.name.as_str(), place.text.as_str()),
        ("Harrow", "My village.")
    );
    assert!(
        place
            .extra
            .iter()
            .any(|(_, text)| text.contains("smoke and salt"))
    );
}

#[test]
fn entries_are_corrected_before_they_are_taken() {
    let mut rig = Rig::lore_read(LORE);
    let ilse = rig.lore_id("Ilse");
    rig.tell(lore(Own::Entry(ilse)));
    rig.tell(lore(Own::Name("Ilse of Tarn".into())));
    let look = rig.lore_field(ilse, Slot::Look);
    rig.tell(lore(Own::FieldText(look, Action::SelectAll)));
    rig.tell(lore(Own::FieldText(look, paste("Black fingers."))));
    let age = rig.lore_field(ilse, Slot::Age);
    rig.tell(lore(Own::FieldPick(age, Pick::One(1))));
    let shown = rig.app.reader.found().iter().find(|own| own.id == ilse);
    assert_eq!(shown.unwrap().fields[age].text, "31");
    rig.show("lore-6-chosen");
    rig.tell(lore(Own::FieldOut(rig.lore_field(ilse, Slot::Tie), false)));
    rig.tell(lore(Own::Out(rig.lore_id("Corin"), false)));
    let spots = rig.app.reader.open_spots();
    let bread = spots.iter().position(|own| own.starts_with("The bread"));
    let bread = bread.unwrap();
    rig.tell(lore(Own::Group(crate::lore::UNSORTED)));
    rig.tell(lore(Own::Spot(bread)));
    rig.show("lore-7-not-sorted-in");
    rig.tell(lore(Own::Put(Sort::Rule)));
    assert!(
        rig.app
            .reader
            .found()
            .iter()
            .any(|own| own.title().starts_with("The bread"))
    );
    rig.tell(lore(Own::Take));
    let stage = &rig.book().stage;
    assert!(stage.card("Corin Thale").is_none());
    let ilse = stage.card("Ilse of Tarn").unwrap();
    assert_eq!((ilse.look.as_str(), ilse.age), ("Black fingers.", Some(31)));
    assert!(ilse.relations.is_empty());
}

#[test]
fn a_sentence_that_led_to_nothing_is_shown_with_its_paragraph() {
    let text = LORE.replace(
        "mystery in it.",
        "mystery in it. The lamps are made of fish skin.",
    );
    let mut rig = Rig::lore_read(&text);
    let spots = rig.app.reader.open_spots();
    let place = |own: &str| spots.iter().position(|spot| spot.starts_with(own)).unwrap();
    let (lamps, bread) = (place("The lamps"), place("The bread"));
    assert!(lamps < bread, "{spots:?}");
    rig.tell(lore(Own::Group(crate::lore::UNSORTED)));
    let fixed = [
        "Not sorted in",
        "What led to no entry",
        "Take over",
        "Throw away",
    ];
    let (places, before) = (rig.lore_places(), rig.place_of_all(&fixed));
    let list = rig.bounds(Id::new(ENTRIES));
    for (shade, name) in [(Shade::Dark, "dark"), (Shade::Light, "light")] {
        rig.tell(Message::Shade(shade));
        for own in [bread, lamps] {
            rig.tell(lore(Own::Spot(own)));
            assert_eq!(rig.lore_places(), places);
            assert_eq!(rig.place_of_all(&fixed), before);
            assert_eq!(rig.bounds(Id::new(ENTRIES)), list);
            let more = rig.simulator().find("The paragraph it stands in").is_ok();
            assert_eq!(more, own == lamps);
        }
        rig.show(&format!("lore-18-single-sentence-{name}"));
    }
    let corin = rig.lore_id("Corin");
    rig.tell(lore(Own::PutTo(corin)));
    let what = rig.lore_field(corin, Slot::What);
    let found = rig.app.reader.found().iter().find(|own| own.id == corin);
    let text = &found.unwrap().fields[what].text;
    assert!(text.contains("The lamps are made of fish skin."), "{text}");
    let left = rig.app.reader.open_spots();
    assert_eq!(left.len() + 1, spots.len(), "{left:?}");
    assert!(!left.contains(&spots[lamps]));
}

#[test]
fn a_typed_field_is_taken_back_with_undo() {
    let mut rig = Rig::lore_read(LORE);
    let place = rig.lore_id("Low Harrow");
    rig.tell(lore(Own::Entry(place)));
    let text = |rig: &Rig| {
        let found = rig.app.reader.found().iter().find(|own| own.id == place);
        found.unwrap().fields[0].text.clone()
    };
    let before = text(&rig);
    rig.tell(lore(Own::FieldText(0, paste("Cold. "))));
    assert!(text(&rig).contains("Cold."));
    let number = rig.project().number();
    for command in [Command::Bold, Command::Scene, Command::NewChapter] {
        rig.follow(command);
    }
    rig.follow(Command::Back);
    assert_eq!((text(&rig), rig.project().number()), (before, number));
    assert!(rig.app.is_lore_open());
    rig.tell(lore(Own::Sort(Sort::Group)));
    assert!(rig.book().notes.is_empty());
    let other = rig.lore_id("Ilse");
    rig.tell(lore(Own::Join(other)));
    assert_eq!(
        rig.app
            .reader
            .found()
            .iter()
            .filter(|own| own.id == other)
            .count(),
        0
    );
}

#[test]
fn the_role_play_goes_first() {
    let mut rig = Rig::at_play();
    rig.answer(GOOSE);
    rig.open_lore();
    rig.tell(lore(Own::Pasted(paste(LORE))));
    rig.tell(lore(Own::Read(true)));
    let first = rig.lore_asked();
    rig.tell(lore(Own::Hide));
    rig.say(HERS);
    let turn = rig.until(Job::Tell);
    assert!(turn.number < FIRST);
    let end = Heard::End(answer(&first).to_string());
    rig.app.play_heard(first.number, end);
    assert!(rig.app.play_asked().is_none());
    rig.app.play_heard(turn.number, Heard::End(GOOSE.into()));
    rig.tell(Message::Nothing);
    while let Some(question) = rig.app.play_asked() {
        assert!(question.job != Job::Lore);
        rig.app.play_heard(question.number, Heard::End("{}".into()));
        rig.tell(Message::Nothing);
    }
    rig.tell(Message::Tick(Instant::now()));
    assert!(rig.app.play_asked().is_none() && rig.app.has_ticks());
    rig.app.reader.rested();
    rig.tell(Message::Tick(Instant::now()));
    let again = rig.lore_asked();
    assert_eq!(again.words, first.words);
}

#[test]
fn reading_goes_on_after_a_restart() {
    let mut rig = Rig::at_lore(LORE);
    rig.tell(lore(Own::Read(true)));
    assert!(rig.lore_heard());
    let question = rig.lore_asked();
    let game = Heard::Waits("The Long Game".into());
    rig.app.play_heard(question.number, game);
    rig.show("lore-8-waits");
    rig.settle();
    let folder = rig.project().folder.clone();
    let mut rig = rig.again();
    rig.app.play_on_paper();
    rig.app.open(&folder).unwrap();
    assert!(!rig.app.reader.is_running() && rig.app.play_asked().is_none());
    rig.open_lore();
    rig.click("Go on");
    while rig.lore_heard() {}
    assert!(
        rig.app
            .reader
            .found()
            .iter()
            .any(|own| own.name == "Ilse Marrow")
    );
    rig.click("Throw away");
    assert!(folder.join("import/lore.json").exists());
    rig.click("Press again");
    assert!(!folder.join("import").exists());
    assert!(rig.book().notes.is_empty() && rig.app.is_lore_open());
    assert!(rig.app.reader.texts_again().contains("Ilse"));
}

#[test]
fn without_a_model_headings_and_lists_are_read() {
    let mut rig = Rig::new();
    rig.app.play_states([State::Missing; Mind::ALL.len()], None);
    rig.make("The Salt Maps");
    rig.open_lore();
    let states = [State::Missing; Mind::ALL.len()];
    rig.app.play_states(states, None);
    let before = rig.lore_places();
    rig.tell(lore(Own::Pasted(paste(LORE))));
    assert_eq!(rig.lore_places(), before);
    rig.show("lore-8-no-model");
    rig.tell(lore(Own::Read(true)));
    assert!(!rig.app.reader.is_running());
    rig.click("Only headings and lists");
    let names: Vec<&str> = rig
        .app
        .reader
        .found()
        .iter()
        .map(|own| own.title())
        .collect();
    for name in ["Ilse Marrow", "Corin Thale", "Low Harrow", "Maps are law"] {
        assert!(names.contains(&name), "{name}: {names:?}");
    }
}

#[test]
fn files_are_read_and_a_broken_one_is_told() {
    let mut rig = Rig::at_lore("");
    let good = rig.home.path().join("World.md");
    let bad = rig.home.path().join("Broken.docx");
    std::fs::write(&good, LORE).unwrap();
    std::fs::write(&bad, "PK no archive").unwrap();
    let before = rig.lore_places();
    rig.tell(lore(Own::Picked(vec![good.clone(), bad, good])));
    for _ in 0..100 {
        rig.hear();
        if rig.texts().iter().any(|own| own.0 == "World") {
            break;
        }
    }
    assert_eq!(rig.lore_places(), before);
    rig.show("lore-9-files");
    let texts: Vec<String> = rig.texts().into_iter().map(|own| own.0).collect();
    assert_eq!(texts.iter().filter(|own| *own == "World").count(), 1);
    assert!(
        texts.iter().any(|own| own.contains("Broken.docx")),
        "{texts:?}"
    );
    rig.tell(lore(Own::Drop(0)));
    assert!(!rig.texts().iter().any(|own| own.0 == "World"));
}

#[test]
fn nothing_moves_while_the_text_is_read() {
    let mut rig = Rig::at_lore(&LORE.repeat(12));
    rig.tell(lore(Own::Read(true)));
    let fixed = [
        "Import lore",
        "Found so far",
        "Characters",
        "Languages and names",
        "Throw away",
    ];
    let (places, before) = (rig.lore_places(), rig.place_of_all(&fixed));
    let look = |rig: &Rig| {
        assert_eq!(rig.lore_places(), places);
        assert_eq!(rig.place_of_all(&fixed), before);
    };
    for _ in 0..4 {
        rig.lore_heard();
        look(&rig);
    }
    let question = rig.lore_asked();
    let game = Heard::Waits("A game with a name that is a good deal longer than usual".into());
    rig.app.play_heard(question.number, game);
    look(&rig);
    let why = "The model could not be started, because the disk is full. Free some space first.";
    rig.app
        .play_heard(question.number, Heard::Failed(why.into()));
    look(&rig);
    rig.tell(lore(Own::GoOn));
    look(&rig);
    rig.tell(lore(Own::Halt));
    look(&rig);
}

#[test]
fn nothing_moves_while_entries_are_ticked() {
    let mut rig = Rig::lore_read(LORE);
    rig.tell(lore(Own::Entry(rig.lore_id("Ilse"))));
    let fixed = [
        "Characters",
        "Not sorted in",
        "Take over",
        "All of them",
        "Corin Thale",
    ];
    let (places, before) = (rig.lore_places(), rig.place_of_all(&fixed));
    let list = rig.bounds(Id::new(ENTRIES));
    let look = |rig: &Rig| {
        assert_eq!(rig.lore_places(), places);
        assert_eq!(rig.place_of_all(&fixed), before);
        assert_eq!(rig.bounds(Id::new(ENTRIES)), list);
    };
    rig.tell(lore(Own::Out(rig.lore_id("Ilse"), false)));
    look(&rig);
    rig.tell(lore(Own::OutAll(false)));
    look(&rig);
    rig.tell(lore(Own::OutAll(true)));
    look(&rig);
    rig.tell(lore(Own::FieldPick(1, Pick::One(0))));
    look(&rig);
    rig.tell(lore(Own::FieldChoice(1, Choice::Text)));
    look(&rig);
    let fields = [
        "\u{201c}She is thirty-four, thin and long-armed.\u{201d}",
        "To Corin Thale",
    ];
    let held = rig.place_of_all(&fields);
    for pick in [Pick::Open, Pick::One(1), Pick::One(0)] {
        rig.tell(lore(Own::FieldPick(1, pick)));
        look(&rig);
        assert_eq!(rig.place_of_all(&fields), held);
    }
    rig.tell(lore(Own::FieldOut(1, false)));
    assert_eq!(rig.place_of_all(&fields), held);
    rig.tell(lore(Own::Entry(rig.lore_id("Corin"))));
    look(&rig);
}

#[test]
fn the_page_closes_and_the_reading_is_told_when_it_is_done() {
    let mut rig = Rig::at_lore(LORE);
    rig.tell(lore(Own::Read(true)));
    rig.tell(Message::Escape);
    assert!(!rig.app.is_lore_open() && rig.app.reader.is_running());
    while rig.lore_heard() {}
    let told = rig.app.told.clone().unwrap();
    assert_eq!(told.way, Some(Command::Lore));
    rig.write("The rain had stopped.");
    assert!(rig.app.reader.is_waiting() && !rig.app.reader.is_running());
    rig.show("lore-10-done");
    rig.click("Look through");
    assert!(rig.app.is_lore_open());
    rig.tell(Message::Section(Section::World));
    assert!(!rig.app.is_lore_open() && rig.app.settings.list.is_open);
    rig.show("lore-11-world");
    rig.click("Import lore");
    assert!(rig.app.is_lore_open());
}

#[test]
fn a_new_book_can_begin_with_a_lore_text() {
    let mut rig = Rig::new();
    rig.app.play_on_paper();
    rig.show("lore-12-start");
    rig.click("From a lore text");
    rig.show("lore-13-new-book");
    rig.click("Create");
    assert!(rig.app.is_lore_open() && rig.app.project.is_some());
    rig.follow(Command::NewBook);
    rig.click("A text about its world");
    rig.click("A text about its world");
    rig.click("Create");
    assert!(!rig.app.is_lore_open());
}

#[test]
fn the_page_fits_into_a_small_window() {
    let mut rig = Rig::at_lore(LORE);
    rig.tell(Message::Shade(Shade::Light));
    rig.app.size = Size::new(900.0, 600.0);
    let room = Rectangle::with_size(rig.app.size);
    let is_inside = |rig: &Rig, names: &[&str]| {
        for own in rig.place_of_all(names) {
            assert!(own.is_within(&room) && own.width > 0.0, "{names:?} {own:?}");
        }
    };
    rig.show("lore-14-small-choose");
    is_inside(&rig, &["Import lore", "Read it", "Only headings and lists"]);
    rig.tell(lore(Own::Read(true)));
    rig.show("lore-15-small-reading");
    is_inside(&rig, &["Found so far", "Ideas", "Throw away", "Stop"]);
    while rig.lore_heard() {}
    rig.show("lore-16-small-look-through");
    is_inside(&rig, &["Not sorted in", "Throw away", "Take over"]);
}

#[test]
fn a_card_shows_where_it_stands_in_the_lore_text() {
    let mut rig = Rig::lore_read(LORE);
    rig.tell(lore(Own::Take));
    rig.app.size.height = 2200.0;
    rig.tell(Message::Choose(Chosen::Card("Corin Thale".into())));
    let has = |rig: &Rig, text: &str| rig.texts().iter().any(|own| own.0 == text);
    assert!(has(&rig, "From the lore text") && !has(&rig, "### Corin Thale"));
    rig.click("He limps.");
    assert!(has(&rig, "### Corin Thale") && has(&rig, "## Places"));
    rig.show("lore-17-place");
    rig.click("He limps.");
    assert!(!has(&rig, "### Corin Thale"));
    rig.click("He limps.");
    rig.click("Open the whole text");
    let Chosen::Note(id) = rig.project().chosen else {
        panic!("no page is open");
    };
    let page = rig.book().notes.iter().find(|note| note.id == id);
    assert_eq!(page.unwrap().page, LORE);
    rig.tell(Message::Choose(Chosen::Point(rig.book().points[0].id)));
    assert!(has(&rig, "From the lore text"));
}
