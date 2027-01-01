use super::ask::{Form, field};
use super::seeds::draw;
use super::stay;
use quill_book::book::Book;
use quill_book::chance::Chance;
use quill_book::words::{has_phrase, plain, root, short};
use serde_json::Value;
use std::collections::BTreeSet;

const WORLD: usize = 600;
const PLACE: usize = 90;
const LEAST: usize = 4;
const STOCK: [&str; 8] = [
    "library",
    "tavern",
    "inn",
    "castle",
    "coffee",
    "cafe",
    "caf\u{e9}",
    "mansion",
];
const ANYWHERE: [&str; 34] = [
    "meet",
    "met",
    "talk",
    "kiss",
    "love",
    "sex",
    "argue",
    "fight",
    "quarrel",
    "begin",
    "start",
    "story",
    "scene",
    "chapter",
    "book",
    "romance",
    "evening",
    "morning",
    "night",
    "secret",
    "character",
    "people",
    "woman",
    "women",
    "man",
    "men",
    "friend",
    "couple",
    "chase",
    "murder",
    "death",
    "somebody",
    "someone",
    "everybody",
];
const NOWHERE: [&str; 6] = [
    "book",
    "story",
    "scene",
    "outdoors",
    "somewhere",
    "anywhere",
];

const LEADS: [&str; 14] = [
    "in", "at", "on", "inside", "into", "under", "near", "by", "behind", "onto", "beside",
    "outside", "aboard", "through",
];
const AFTER: [&str; 12] = [
    "the", "a", "an", "his", "her", "their", "my", "our", "some", "this", "that", "front",
];
const NO_PLACE: [&str; 22] = [
    "morning",
    "evening",
    "night",
    "afternoon",
    "end",
    "beginning",
    "middle",
    "mood",
    "way",
    "moment",
    "time",
    "first",
    "past",
    "future",
    "same",
    "story",
    "scene",
    "book",
    "chapter",
    "bit",
    "hurry",
    "voice",
];
const NEW_SCENE: [&str; 9] = [
    "new scene",
    "next scene",
    "another scene",
    "new chapter",
    "next chapter",
    "somewhere else",
    "another place",
    "new place",
    "new location",
];
const OLD_TIMES: [&str; 7] = [
    "fantasy",
    "fairy",
    "historical",
    "epic",
    "sword",
    "medieval",
    "myth",
];
const LATER_TIMES: [&str; 5] = ["science", "sci", "space", "dystopia", "cyberpunk"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Begin {
    Book,
    Chapter,
    Scene,
}

pub const OLD: [&str; 40] = [
    "a ferry in the middle of a river, the rope has just torn",
    "a wash house full of steam, where the sheets of the whole street hang",
    "a salt works at low tide, everybody is barefoot",
    "a stable at night, a mare is about to foal",
    "the roof of a mill, where a sail has to be mended before the wind turns",
    "a bee yard on a slope, the smoke will not catch",
    "a glass workshop with the furnace open",
    "a cart that is stuck in a ford with the water rising",
    "a dye yard, every hand is blue to the elbow",
    "a bell tower in which the bell is being taken down",
    "an orchard at picking time, high up on two ladders",
    "a smokehouse at the edge of a village, the door jams",
    "a bakery two hours before dawn",
    "a hot spring in the snow, the clothes hang on a branch",
    "a boat shed with a half-finished hull",
    "a tannery that nobody visits without a reason",
    "a tent on the last night of a long march",
    "a vineyard hut in a hailstorm",
    "a market stall that is being packed up in a hurry",
    "the back room of a barber who also pulls teeth",
    "a hayloft above a wedding that has got too loud",
    "a quarry on a rest day",
    "a kitchen while a feast for eighty is being cooked",
    "a border post where nobody has passed for three weeks",
    "a workshop for masks, a week before the carnival",
    "a rope walk, long as a street and empty at noon",
    "a well house, the only cool place in the town",
    "a watchtower on a coast, the ladder has been pulled up",
    "a theatre cart that has lost a wheel",
    "an armoury on inventory day, half of the swords are missing",
    "a flooded meadow, seen from the only dry wall",
    "a fur trader's sledge, two people under one hide",
    "a brewery cellar where something has begun to ferment too early",
    "a chapel that is used to store turnips",
    "a tailor's shop, during a fitting that takes too long",
    "a cliff path with a gate that is locked on the wrong side",
    "a fishing pier while the nets are brought in",
    "a greenhouse of a dead duke, the plants have taken over",
    "a pass road, waiting for the snow plough oxen",
    "a public bath an hour before it closes",
];

pub const NOW: [&str; 40] = [
    "a laundrette at midnight, one machine is on fire or nearly",
    "a car wash, inside the car, with the brushes running",
    "the kitchen of a restaurant after the last guest has gone",
    "a rented van full of furniture that belongs to neither of them",
    "a swimming pool that is being drained",
    "a lift between two floors, the light flickers",
    "a flower market at five in the morning",
    "a camper van with a flat tyre and a view of the sea",
    "a tattoo studio on a slow Tuesday",
    "a repair shop for musical instruments",
    "a climbing hall, one of them holds the rope",
    "a roof terrace where the satellite dish has to be moved",
    "a night bus with the heating stuck on full",
    "a wedding, at the table for people who do not fit anywhere",
    "a vet's waiting room with a very angry goose",
    "a building site at the weekend",
    "a harbour office during a storm warning",
    "a dance class with one person too few",
    "a photo lab, red light, nobody may open the door",
    "a petrol station on a road that is closed by snow",
    "a flat with the walls half painted, all the furniture under sheets",
    "a cable car that has stopped above the trees",
    "a radio studio two minutes before going live",
    "a boat that one of them has just bought and cannot sail",
    "a pottery course, everybody is grey to the elbows",
    "a campsite after the tent has blown away",
    "a fish hall at closing time, everything half price",
    "a theatre dressing room between two acts",
    "a garage with a motorcycle in parts on the floor",
    "a hospital canteen at four in the morning",
    "a storage unit that belonged to somebody who has died",
    "a vineyard on the first day of the harvest",
    "a fitting room, the zip is stuck",
    "a police station, both of them as witnesses",
    "a sauna in a garden, in the rain",
    "a cinema on its last day, the projectionist has gone",
    "a sleeper train with one berth booked twice",
    "a beach hut that has to be cleared before the tide",
    "a bakery van on its round",
    "a stairwell, with a sofa that will not go round the corner",
];

pub const LATER: [&str; 20] = [
    "an airlock whose inner door will not open yet",
    "a greenhouse deck, the only place on board that smells of anything",
    "a scrapyard in orbit, during a coffee break",
    "a noodle stand under an elevated railway",
    "a repair pit under a walking machine",
    "a sleeping hall where two people were given the same bunk",
    "a customs queue on a moon, the ninth hour",
    "a data centre that is cooled with sea water, knee-deep",
    "a clinic for used body parts",
    "a shuttle with one seat and two passengers",
    "a rooftop farm above the smog",
    "a drowned underground station, now a market",
    "a drone hangar in a dust storm",
    "a gambling room on a freighter, gravity comes and goes",
    "a lighthouse for ships that fly",
    "the laundry of a colony ship",
    "an archive of voices, where one voice should not be there",
    "a maintenance tunnel with a birthday party in it",
    "a ration office five minutes before it closes",
    "a survey tent on a planet with two sunsets",
];

pub fn has_place(text: &str) -> bool {
    let words = plain(text);
    let mut pairs = words.windows(3);
    pairs.any(|three| {
        LEADS.contains(&three[0].as_str())
            && AFTER.contains(&three[1].as_str())
            && !NO_PLACE.contains(&three[2].as_str())
    })
}

fn pool(book: &Book) -> (&'static [&'static str], usize) {
    let idea = &book.idea;
    let names = book.genre.names().join(" ");
    let text = plain(&format!("{names} {} {}", idea.idea, idea.about));
    let has = |known: &[&str]| text.iter().any(|word| known.contains(&word.as_str()));
    let is_city = text.iter().any(|word| word == "urban");
    if has(&LATER_TIMES) {
        (&LATER, 5000)
    } else if has(&OLD_TIMES) && !is_city {
        (&OLD, 3000)
    } else {
        (&NOW, 4000)
    }
}

pub fn drawn(book: &mut Book, chance: &mut Chance) -> &'static str {
    let (pool, from) = pool(book);
    let used = book.used.iter().filter_map(|own| own.checked_sub(from));
    let used: Vec<usize> = used.filter(|own| *own < pool.len()).collect();
    let place = draw(chance, pool.len(), &used);
    if used.len() + 1 >= pool.len() {
        book.used
            .retain(|own| !(from..from + pool.len()).contains(own));
    }
    book.used.push(from + place);
    pool[place]
}

fn begins(book: &Book, wishes: &[String]) -> Option<Begin> {
    let is_first = book.pieces.is_empty();
    let is_known = is_first && !book.stage.place.is_empty();
    if is_known || wishes.iter().any(|wish| has_place(wish)) {
        return None;
    }
    let is_new = |wish: &String| NEW_SCENE.iter().any(|own| has_phrase(wish, own));
    if is_first {
        Some(Begin::Book)
    } else if book.range(book.now).is_empty() {
        Some(Begin::Chapter)
    } else {
        let is_scene = wishes.iter().any(|wish| stay::leaves(wish) || is_new(wish));
        is_scene.then_some(Begin::Scene)
    }
}

pub fn is_to_find(book: &Book, wishes: &[String]) -> bool {
    let has_words = wishes.iter().any(|wish| !plain(wish).is_empty());
    has_words && begins(book, wishes).is_some()
}

pub fn searched(book: &Book, wishes: &[String]) -> (String, String, Form) {
    let system = "You read what an author asks for and say where it happens. You do not make up a place that the words do not point to.".to_owned();
    let idea = &book.idea;
    let world = [&idea.idea, &idea.about, &idea.beginning];
    let world: Vec<&str> = world.into_iter().map(|text| text.trim()).collect();
    let mut lines = vec![
        format!("Title: {}", book.title),
        format!("Genre: {}", book.genre.names().join(", ")),
        format!("About the book: {}", short(&world.join(" "), WORLD)),
    ];
    if !book.pieces.is_empty() {
        lines.push(format!(
            "Where the story was until now: {}",
            book.stage.place
        ));
    }
    lines.push(format!("The author asks for: {}", wishes.join(" ")));
    let form = Form::default()
        .text("word", "the thing, the work or the event in what the author asks for that belongs to a certain kind of place, one word as written there, else empty")
        .text("where", "the place where one finds that, one particular spot in three to ten words, else empty");
    (system, lines.join("\n"), form)
}

pub fn found(book: &Book, wishes: &[String], value: &Value) -> String {
    let where_ = short(&field(value, "where"), PLACE);
    let idea = &book.idea;
    let texts = [&book.title, &idea.idea, &idea.about, &idea.beginning];
    let texts = texts.into_iter().chain(wishes).map(|text| plain(text));
    let known: BTreeSet<String> = texts.flatten().map(|word| root(&word).to_owned()).collect();
    let is_known = |word: &String| known.contains(root(word));
    let own = field(value, "word");
    let word = plain(&own);
    let is_shown = word.iter().any(is_known) && !word.iter().all(|word| has_any(word, &ANYWHERE));
    let places = plain(&where_);
    let is_told = places
        .iter()
        .any(|word| word.chars().count() >= LEAST && is_known(word));
    let is_stock = places
        .iter()
        .any(|word| has_any(word, &STOCK) && !is_known(word));
    let is_nowhere = places.iter().any(|word| has_any(word, &NOWHERE));
    let is_new_name = where_.split_whitespace().skip(1).any(|word| {
        let own = plain(word);
        word.starts_with(char::is_uppercase) && !own.iter().any(is_known)
    });
    let is_fine = !places.is_empty() && !is_stock && !is_nowhere && !is_new_name;
    if is_fine && (is_shown || is_told) {
        where_
    } else if is_shown {
        format!(
            "where the {} is",
            short(own.trim_start_matches("the "), PLACE)
        )
    } else {
        String::new()
    }
}

fn has_any(word: &str, all: &[&str]) -> bool {
    all.iter().any(|own| root(own) == root(word))
}

pub fn asked(book: &mut Book, wishes: &[String], found: &str, chance: &mut Chance) -> String {
    let Some(begin) = begins(book, wishes) else {
        return String::new();
    };
    if !found.is_empty() {
        let lead = match begin {
            Begin::Book => "The story begins at this place, and the first sentences show it",
            Begin::Chapter => {
                "The new chapter begins at this place, and the first sentences show it"
            }
            Begin::Scene => "The scene changes to this place, and the first sentences show it",
        };
        return format!(
            "{lead}: {found}. Begin in the middle of what the author asks for, not with the weather or a description."
        );
    }
    let lead = match begin {
        Begin::Book => {
            "The author has named no place. The story begins here, or at a place just as particular that fits its world better"
        }
        Begin::Chapter => {
            "A new chapter begins. If nothing in the text says where, it begins at a place that was not in the book yet, for example"
        }
        Begin::Scene => {
            "The scene changes. If nothing in the text says where to, go to a place that was not in the book yet, for example"
        }
    };
    let place = drawn(book, chance);
    format!(
        "{lead}: {place}. Begin in the middle of what is being done there, not with the weather or a description."
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use quill_book::book::By;
    use serde_json::json;

    #[test]
    fn a_place_is_only_given_where_the_author_named_none() {
        let mut chance = Chance::from(3);
        let mut book = Book::new("Bare");
        book.new_chapter("");
        let wish = |text: &str| vec![text.to_owned()];
        for text in ["They meet in a barn", "Anna is at the lake", "On the roof"] {
            assert!(has_place(text), "{text}");
            assert_eq!(asked(&mut book, &wish(text), "", &mut chance), "", "{text}");
        }
        for text in ["Anna meets Corin", "They meet in the evening", ""] {
            assert!(!has_place(text), "{text}");
            let own = asked(&mut book, &wish(text), "", &mut chance);
            assert!(own.starts_with("The author has named no place."), "{own}");
        }
        book.add(By::Mate, "The wheel is broken.", Vec::new());
        assert_eq!(asked(&mut book, &wish("They quarrel"), "", &mut chance), "");
        for text in ["The next morning", "Start a new scene"] {
            let next = asked(&mut book, &wish(text), "", &mut chance);
            assert!(next.starts_with("The scene changes."), "{text}");
        }
        book.new_chapter("");
        let next = asked(&mut book, &[], "", &mut chance);
        assert!(next.starts_with("A new chapter begins."));
    }

    #[test]
    fn places_fit_to_the_genre_and_do_not_come_back() {
        let mut chance = Chance::from(9);
        for (genre, pool) in [
            ("romantic fantasy", &OLD[..]),
            ("romance", &NOW[..]),
            ("urban fantasy", &NOW[..]),
            ("science fiction", &LATER[..]),
        ] {
            let mut book = Book::new("Bare");
            book.genre.main = genre.into();
            let mut seen: Vec<&str> = Vec::new();
            for _ in 0..pool.len() - 1 {
                let own = drawn(&mut book, &mut chance);
                assert!(pool.contains(&own) && !seen.contains(&own), "{genre} {own}");
                seen.push(own);
            }
        }
        let all = OLD.iter().chain(&NOW).chain(&LATER);
        assert!(all.clone().all(|own| !own.contains("library")));
        assert!(all.clone().all(|own| own.len() < 90));
    }

    #[test]
    fn a_place_comes_from_the_words_of_the_author() {
        let mut book = Book::new("a");
        book.title = "The Ledger".into();
        book.new_chapter("");
        let wish = |text: &str| vec![text.to_owned()];
        let boat = wish("A customs officer finds a boat without a crew");
        assert!(is_to_find(&book, &boat) && !is_to_find(&book, &[]));
        assert!(!is_to_find(&book, &wish("They meet in a barn")));
        let (_, words, _) = searched(&book, &boat);
        assert!(words.contains("The Ledger") && words.contains("a boat without a crew"));
        for (word, place, wanted) in [
            ("boat", "a quay in the fog", "a quay in the fog"),
            ("boats", "a quay in the fog", "a quay in the fog"),
            ("ship", "a quay in the fog", ""),
            ("", "a quay in the fog", ""),
            ("officer", "the library of the town", "where the officer is"),
            ("boat", "the harbour of Rotterdam", "where the boat is"),
            ("the boat", "somewhere in a story", "where the boat is"),
            ("boat", "", "where the boat is"),
        ] {
            let value = json!({"word": word, "where": place});
            assert_eq!(found(&book, &boat, &value), wanted, "{word}");
        }
        let value = json!({"word": "meets", "where": "a market square"});
        assert_eq!(found(&book, &wish("Anna meets Corin"), &value), "");
        book.title = "The Harbour".into();
        let value = json!({"word": "meets", "where": "the harbour"});
        assert_eq!(
            found(&book, &wish("Anna meets Corin"), &value),
            "the harbour"
        );
        let value = json!({"word": "librarian", "where": "the reading room of a library"});
        let wish = wish("A librarian of the old library hides a letter");
        assert!(!found(&book, &wish, &value).is_empty());
    }
}
