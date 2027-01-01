use super::*;
use quill_book::book::{By, Owner};
use quill_book::notes::INSIDE;
use quill_book::samples::book;
use serde_json::json;

const LIBRARY: &str = "Anna closed the door of the castle library behind her. Since the war in the north nobody came here after dark. \"You are late,\" Corin said. By the law of the house, servants had to be in bed at nine. He held out the Codex of Ash, and she took it. She had never disobeyed the duke before. Her own room lay two floors up, cold and small.";

fn read(texts: &[&str]) -> Book {
    let mut book = Book::new("a");
    book.new_chapter("");
    for text in texts {
        book.add(By::Mate, text, Vec::new());
        let last = book.pieces.len() - 1;
        book.piece_mut(last).unwrap().is_read = true;
    }
    book
}

fn names(book: &Book, kind: Kind) -> Vec<&str> {
    let own = book.notes.iter().filter(|note| note.kind == kind);
    own.map(|note| note.name.as_str()).collect()
}

fn people() -> Value {
    json!({
        "people": ["Anna", "Corin", "servants", "Edmund"],
        "ties": [
            {"one": "Anna", "other": "Corin", "how": "They know each other well and meet in secret."},
            {"one": "Anna", "other": "Edmund", "how": "sister"},
            {"one": "Corin", "other": "Anna", "how": "her husband"},
        ],
        "changes": [
            {"name": "Anna", "what": "Anna disobeys the duke and takes the Codex of Ash."},
            {"name": "Corin", "what": "He becomes a famous painter abroad."},
        ],
    })
}

fn world() -> Value {
    json!({
        "genre": "epic fantasy",
        "places": [
            {"name": "The castle", "inside": "", "about": "It has a library and rooms for servants."},
            {"name": "The castle library", "inside": "The castle", "about": "Nobody comes there after dark."},
            {"name": "Anna's room", "inside": "The castle", "about": "Two floors up, cold and small."},
            {"name": "The harbour of Lorn", "inside": "", "about": "Ships come and go."},
        ],
        "world": [
            {"kind": "history", "name": "The war in the north", "about": "There is a war in the north.", "words": "Since the war in the north nobody came here"},
            {"kind": "rule", "name": "Bedtime of servants", "about": "Servants have to be in bed at nine.", "words": "servants had to be in bed at nine"},
            {"kind": "thing", "name": "The Codex of Ash", "about": "A book that Corin gives to Anna.", "words": "He held out the Codex of Ash"},
            {"kind": "magic", "name": "Blood runes", "about": "Runes that burn when blood touches them.", "words": "the runes began to glow red"},
        ],
        "events": [
            {"name": "The Codex changes hands", "weight": "main", "about": "Corin gives Anna the Codex of Ash in the library."},
            {"name": "A wedding", "weight": "minor", "about": "Two strangers marry far away."},
        ],
        "line": "The Codex of Ash = What Anna does with the book that nobody may see.",
        "goes_on": ["Nothing known"],
    })
}

#[test]
fn people_and_what_binds_them_come_from_the_text() {
    let mut book = read(&[LIBRARY]);
    apply(&mut book, 0, 0, &people(), Part::People);
    let cast: Vec<&str> = book
        .stage
        .cast
        .iter()
        .map(|card| card.name.as_str())
        .collect();
    assert_eq!(cast, ["Anna", "Corin"]);
    let anna = book.stage.card("Anna").unwrap();
    assert!(anna.is_here && anna.owner == Owner::Shared);
    assert_eq!(anna.relations.len(), 1);
    assert_eq!(
        anna.relations[0].text,
        "They know each other well and meet in secret."
    );
    assert_eq!(anna.steps.len(), 1);
    assert!(book.stage.card("Corin").unwrap().steps.is_empty());
    assert_eq!(book.pieces[0].here, ["Anna", "Corin"]);
    assert_eq!(book.pieces[0].noted, 1);
}

#[test]
fn the_world_is_built_from_the_text() {
    let mut book = read(&[LIBRARY]);
    apply(&mut book, 0, 0, &world(), Part::World);
    let places = ["The castle", "The castle library", "Anna's room"];
    assert_eq!(names(&book, Kind::Place), places);
    let room = book.known_note(Kind::Place, "Anna's room").unwrap();
    assert_eq!(room.extra, [(INSIDE.to_owned(), "The castle".to_owned())]);
    assert_eq!(names(&book, Kind::History), ["The war in the north"]);
    assert_eq!(names(&book, Kind::Rule), ["Bedtime of servants"]);
    assert_eq!(names(&book, Kind::Thing), ["The Codex of Ash"]);
    assert!(names(&book, Kind::Magic).is_empty());
    assert_eq!(names(&book, Kind::Event), ["The Codex changes hands"]);
    assert!(names(&book, Kind::Minor).is_empty());
    assert_eq!(names(&book, Kind::Main), ["The Codex of Ash"]);
    assert_eq!(book.genre.main, "epic fantasy");
    let event = book.notes.iter().find(|note| note.kind == Kind::Event);
    let event = event.unwrap();
    assert_eq!(event.chapter, Some(book.now));
    assert_eq!(book.touched(event.id).len(), 1);
    let many = book.notes.len();
    apply(&mut book, 0, 0, &world(), Part::World);
    assert_eq!(book.notes.len(), many);
}

#[test]
fn a_later_text_adds_to_what_is_known() {
    let later =
        "The castle library burned in the night. Anna and Corin stood in the yard of the castle.";
    let mut book = read(&[LIBRARY, later]);
    apply(&mut book, 0, 0, &world(), Part::World);
    let value = json!({
        "places": [{"name": "The library", "inside": "", "about": "It burned down in the night."}],
        "goes_on": ["the codex of ash"],
        "events": [{"name": "The fire", "weight": "main", "about": "The castle library burned in the night."}],
    });
    apply(&mut book, 1, 1, &value, Part::World);
    assert_eq!(names(&book, Kind::Place).len(), 3);
    let place = book.known_note(Kind::Place, "The castle library").unwrap();
    assert_eq!(place.text, "Nobody comes there after dark.");
    assert_eq!(place.steps[0].text, "It burned down in the night.");
    let known = crate::known::entry(place, 60);
    assert!(
        known.contains("Later: It burned down in the night."),
        "{known}"
    );
    let fire = book.notes.iter().find(|note| note.name == "The fire");
    assert_eq!(book.touched(fire.unwrap().id).len(), 1);
}

#[test]
fn a_marriage_is_only_noted_when_the_text_tells_of_it() {
    let tie = |how: &str| json!({"ties": [{"one": "Jem", "other": "Mara", "how": how}]});
    let told = |text: &str, how: &str| {
        let mut book = book();
        book.add(By::Mate, text, Vec::new());
        apply(&mut book, 0, 0, &tie(how), Part::People);
        let relations = &book.stage.card("Jem").unwrap().relations;
        relations.first().map(|own| own.text.clone())
    };
    let married = "They are married.";
    assert_eq!(told("Jem waves to Mara.", married), None);
    assert_eq!(
        told("Jem and Mara make love.", married).as_deref(),
        Some(CLOSE)
    );
    let text = "Jem and Mara make love. \"My wife,\" says Mara.";
    assert_eq!(told(text, married).as_deref(), Some(married));
    let mut book = book();
    book.add(By::Mate, "Jem and Mara make love.", Vec::new());
    apply(&mut book, 0, 0, &json!({}), Part::People);
    let mara = book.stage.card("Mara").unwrap();
    assert_eq!(
        (
            mara.relations[0].to.as_str(),
            mara.relations[0].text.as_str()
        ),
        ("Jem", CLOSE)
    );
}

#[test]
fn an_empty_answer_ends_the_step() {
    let mut book = read(&[LIBRARY]);
    apply(&mut book, 0, 0, &Value::Null, Part::People);
    apply(&mut book, 0, 0, &Value::Null, Part::World);
    assert_eq!(Part::of(&book.pieces[0]), None);
    assert!(book.notes.is_empty() && book.stage.cast.is_empty());
    let mut piece = Piece::clone(&book.pieces[0]);
    piece.change("Something else.".into());
    assert_eq!(Part::of(&piece), Some(Part::People));
}

#[test]
fn what_is_known_is_named_in_the_question() {
    let mut book = read(&[LIBRARY]);
    apply(&mut book, 0, 0, &people(), Part::People);
    apply(&mut book, 0, 0, &world(), Part::World);
    let (_, words, form) = asked(&book, "Rain.", Part::World);
    assert!(words.contains("Known places: The castle; The castle library; Anna's room"));
    assert!(words.contains("Known storylines: The Codex of Ash"));
    assert!(!form.told().contains("genre"));
    let (_, words, form) = asked(&book, "Rain.", Part::People);
    assert!(words.contains("Anna (Corin: They know each other well"));
    let schema = form.schema();
    assert_eq!(schema["properties"]["ties"]["items"]["required"][2], "how");
}

#[test]
fn a_place_gets_only_the_name_that_the_text_gives() {
    let night = "She closed the door of the library. Skirmishes at the border kept the king awake.";
    let later = "They met again in the castle library.";
    let mut book = read(&[night, later]);
    let value = json!({
        "places": [
            {"name": "The castle library", "inside": "The castle", "about": "It has a door that closes."},
            {"name": "Edmund's library", "inside": "", "about": "Nobody goes there."},
        ],
        "world": [
            {"kind": "setting", "name": "The castle", "about": "It has a library with a door.", "words": "the door of the library"},
            {"kind": "setting", "name": "Fights at the border", "about": "There are skirmishes at the border.", "words": "Skirmishes at the border"},
        ],
    });
    apply(&mut book, 0, 0, &value, Part::World);
    assert_eq!(names(&book, Kind::Place), ["The library", "The castle"]);
    assert!(names(&book, Kind::World).is_empty());
    assert_eq!(names(&book, Kind::History), ["Fights at the border"]);
    let value = json!({
        "places": [{"name": "The castle library", "inside": "The castle", "about": "A place to meet."}],
    });
    apply(&mut book, 1, 1, &value, Part::World);
    let mut places = names(&book, Kind::Place);
    places.sort_unstable();
    assert_eq!(places, ["The castle", "The library"]);
    let library = book.known_note(Kind::Place, "The library").unwrap();
    assert_eq!(
        library.extra,
        [(INSIDE.to_owned(), "The castle".to_owned())]
    );
}

#[test]
fn an_event_that_is_told_again_is_noted_once() {
    let first = "Magnus comes into the pool hall at night and counts the chairs for the inventory.";
    let again = "Magnus says that he was in the pool hall at night for the inventory. Then Magnus comes to the office with a lamp.";
    let mut book = read(&[first, again]);
    let event = |name: &str, about: &str| json!({"name": name, "weight": "main", "about": about});
    let value = json!({"events": [event("The inventory", "Magnus counts the chairs in the pool hall at night.")]});
    apply(&mut book, 0, 0, &value, Part::World);
    let value = json!({"events": [
        event("The inventory", "Magnus was in the pool hall at night and hid a bag."),
        event("The inventory", "Magnus comes to the office with a lamp."),
    ]});
    apply(&mut book, 1, 1, &value, Part::World);
    let told = book.notes.iter().filter(|note| note.kind == Kind::Event);
    let told: Vec<(&str, bool)> = told
        .map(|note| (note.text.as_str(), note.is_over()))
        .collect();
    let wanted = [
        ("Magnus counts the chairs in the pool hall at night.", false),
        ("Magnus comes to the office with a lamp.", false),
    ];
    assert_eq!(told, wanted);
}

#[test]
fn a_known_thing_is_no_part_of_the_world_as_well() {
    let text = "The satchel lies on the floor of the pool. In the world of the pool every satchel is counted.";
    let mut book = read(&[text]);
    let id = book.pieces[0].id;
    book.note_fact(
        id,
        Note::new(Kind::Thing, "the satchel", "It lies in the pool."),
    );
    let value = json!({"world": [
        {"kind": "world", "name": "The satchel", "about": "A bag with old photographs in it.", "words": "The satchel lies on the floor"},
        {"kind": "world", "name": "The world of the pool", "about": "A modern world with a pool.", "words": "the world of the pool"},
    ]});
    apply(&mut book, 0, 0, &value, Part::World);
    assert!(names(&book, Kind::World).is_empty());
}

#[test]
fn a_thing_is_no_place_and_a_place_no_thing() {
    let text = "The ledger lies in the crate. Emil's key hangs on the skiff, and the skiff lies in the cave.";
    let mut book = read(&[text]);
    let id = book.pieces[0].id;
    for (kind, name) in [(Kind::Thing, "The ledger"), (Kind::Place, "The skiff")] {
        book.note_fact(id, Note::new(kind, name, "It is in the cave."));
    }
    let value = json!({
        "places": [
            {"name": "the ledger", "inside": "the crate", "about": "An old book with names."},
            {"name": "Emil's key", "inside": "the skiff", "about": "An old key on a hook."},
            {"name": "the cave", "inside": "the ledger", "about": "A cave below the cliff."},
        ],
        "world": [
            {"kind": "thing", "name": "Emil's key", "about": "A key of old iron.", "words": "Emil's key hangs on the skiff"},
            {"kind": "thing", "name": "The skiff", "about": "A boat of old wood.", "words": "the skiff lies in the cave"},
        ],
    });
    apply(&mut book, 0, 0, &value, Part::World);
    assert_eq!(names(&book, Kind::Place), ["The skiff", "the cave"]);
    assert_eq!(names(&book, Kind::Thing), ["The ledger", "Emil's key"]);
}

#[test]
fn furniture_and_passing_things_are_no_places_and_no_world() {
    let text = "Jem hangs the coat on the hook beside the door and goes up to the loft. The storm beats against the windows. Mara sits down on the chair in the kitchen. Behind the market stands the Door, an inn.";
    let mut book = read(&[text]);
    let place = |name: &str, inside: &str| json!({"name": name, "inside": inside, "about": "It is mentioned in the text."});
    let value = json!({
        "places": [
            place("The hook", ""), place("The door", ""), place("The loft", "The windows"),
            place("The chair in the kitchen", ""), place("The kitchen", ""), place("The Door", ""),
        ],
        "world": [
            {"kind": "setting", "name": "The storm", "about": "A storm beats against the windows.", "words": "The storm beats against the windows"},
        ],
        "events": [], "line": "", "goes_on": [],
    });
    apply(&mut book, 0, 0, &value, Part::World);
    assert_eq!(
        names(&book, Kind::Place),
        ["The loft", "The kitchen", "The Door"]
    );
    assert!(names(&book, Kind::World).is_empty());
}

#[test]
fn small_gestures_are_no_events() {
    let text = "Mara offers Jem a bowl of soup. Jem hears steps upstairs. Mara offers Jem the mill if she stays until the spring, and Jem refuses the mill.";
    let mut book = read(&[text]);
    let event = |name: &str, about: &str| json!({"name": name, "weight": "main", "about": about});
    let value = json!({
        "places": [], "world": [], "line": "", "goes_on": [],
        "events": [
            event("Mara offers Jem soup", "Mara offers Jem a bowl of soup."),
            event("Jem hears steps", "Jem hears steps upstairs."),
            event("Mara offers Jem the mill", "Mara offers Jem the mill if she stays until the spring."),
        ],
    });
    apply(&mut book, 0, 0, &value, Part::World);
    assert_eq!(names(&book, Kind::Event), ["Mara offers Jem the mill"]);
}
