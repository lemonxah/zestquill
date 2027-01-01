use crate::prompts::{head, is_seen};
use quill_book::Step;
use quill_book::book::{Book, Card, Owner};
use quill_book::genre::{Degree, Genre};
use quill_book::notes::{Kind, Note, State};
use quill_book::pace::Pace;
use quill_book::points::{Point, walk};
use quill_book::words::{count, listed, plain, root, sentences};
use std::collections::BTreeSet;

const MEANS: usize = 25;
const IDEA: usize = 60;
const ABOUT: usize = 25;
const TONE: usize = 15;
const HERE: usize = 50;
const NEXT: usize = 40;
pub const LASTING: usize = 170;
const LAW: usize = 70;
const PLACE: usize = 60;
const MOST_SHEETS: usize = 5;
const MOST_AWAY: usize = 8;
const STEP: usize = 6;
const STEPS: usize = 4;
const WHOLE: usize = 24_000;
const MOST_WHOLE: usize = 36_000;
const ENDS: [char; 6] = ['.', '!', '?', '\u{2026}', '"', '\u{201d}'];

pub fn brief(text: &str, most: usize) -> String {
    let mut kept = String::new();
    let mut left = most;
    for sentence in sentences(text) {
        let long = count(&sentence);
        if long > left {
            if kept.is_empty() && most > 0 {
                let words: Vec<&str> = sentence.split_whitespace().take(most).collect();
                let words = words.join(" ");
                kept = format!("{}\u{2026}", words.trim_end_matches([',', ';', ':']));
            }
            break;
        }
        left -= long;
        if !kept.is_empty() {
            kept.push(' ');
        }
        kept.push_str(&sentence);
    }
    kept
}

pub fn ended(text: &str) -> String {
    let text = text.trim();
    if text.is_empty() || text.ends_with(ENDS) {
        text.to_owned()
    } else {
        format!("{text}.")
    }
}

fn degree(name: &str, degree: Degree, names: [&str; 2]) -> String {
    match degree {
        Degree::Low => format!("{name}: {}. ", names[0]),
        Degree::Middle => String::new(),
        Degree::High => format!("{name}: {}. ", names[1]),
    }
}

fn sub_genre(genre: &Genre, name: &str) -> String {
    let guide = genre.guide(name).trim();
    let part = |start: &str| {
        let mut lines = guide.lines();
        lines.find_map(|line| line.strip_prefix(start).map(str::trim))
    };
    let means = brief(part("Means:").unwrap_or(guide), MEANS);
    let wanted = part("Readers expect:").map(|text| brief(text, MEANS));
    let wanted = wanted.map_or(String::new(), |text| format!(" Readers expect: {text}"));
    if means.is_empty() {
        String::new()
    } else {
        format!("It is {name} as well: {means}{wanted}\n")
    }
}

pub fn genre(book: &Book) -> String {
    let genre = &book.genre;
    let names = genre.names();
    let mut text = String::new();
    if let Some((first, others)) = names.split_first() {
        text.push_str(&format!("Genre: {}.\n", listed(&names)));
        let guide = genre.guide(first).trim();
        if !guide.is_empty() {
            text.push_str(&format!("{guide}\n"));
        }
        text.extend(others.iter().map(|name| sub_genre(genre, name)));
    }
    let degrees = [
        degree("Mood", genre.light, ["dark", "light"]),
        degree("Detail", genre.detail, ["sparse", "rich"]),
    ];
    let degrees = degrees.concat();
    if !degrees.is_empty() {
        text.push_str(&format!("{}\n", degrees.trim_end()));
    }
    if !genre.is_for_adults() {
        text.push_str(&format!("The readers are {}.\n", genre.audience.name()));
    }
    text
}

pub fn premise(book: &Book) -> String {
    let idea = &book.idea;
    let parts = [
        ("The book", &idea.idea, IDEA),
        ("What it is about", &idea.about, ABOUT),
        ("Tone", &idea.tone, TONE),
    ];
    let parts = parts.into_iter().filter(|(_, text, _)| !text.is_empty());
    parts
        .map(|(name, text, most)| format!("{name}: {}\n", ended(&brief(text, most))))
        .collect()
}

pub fn plan(book: &Book) -> (Option<&Point>, Option<&Point>) {
    let leaves = walk(&book.points).into_iter().map(|(_, point)| point);
    let leaves: Vec<&Point> = leaves
        .filter(|point| point.points.is_empty() && !point.text.trim().is_empty())
        .collect();
    let is_ours = |point: &&Point| point.chapter == Some(book.now);
    let here = leaves
        .iter()
        .position(|point| is_ours(point) && point.is_missing());
    let last = leaves
        .iter()
        .rposition(is_ours)
        .or_else(|| leaves.iter().rposition(|point| !point.is_missing()));
    let from = here.or(last).map_or(0, |place| place + 1);
    let mut later = leaves[from..].iter().copied();
    (
        here.map(|place| leaves[place]),
        later.find(|point| point.is_missing()),
    )
}

pub fn direction(book: &Book) -> String {
    let (here, next) = plan(book);
    let next = next.filter(|_| here.is_none() || book.pace() != Pace::Slowest);
    if here.is_none() && next.is_none() {
        return String::new();
    }
    let mut text = "What the author plans. It is a direction: nothing of it has happened, nobody in the story knows it, and it is never told as done. Go there in small steps, and only if the scene leads there.\n".to_owned();
    for (name, point, most) in [("In this part", here, HERE), ("After that", next, NEXT)] {
        if let Some(point) = point {
            text.push_str(&format!("- {name}: {}\n", ended(&brief(&point.text, most))));
        }
    }
    text
}

fn later(steps: &[Step]) -> impl Iterator<Item = &str> {
    let last = steps.len().saturating_sub(STEPS);
    steps[last..].iter().map(|step| step.text.as_str())
}

pub fn entry(note: &Note, most: usize) -> String {
    let state = match (note.kind.is_line(), note.state) {
        (true, State::Planned) => "(planned, not told yet)",
        (true, State::Turned) => "(has turned)",
        _ => "",
    };
    let fields = note.extra.iter();
    let fields = fields.map(|(name, text)| (name.as_str(), text.as_str()));
    let later: Vec<&str> = later(&note.steps).collect();
    let parts = std::iter::once(("", note.text.as_str()))
        .chain(later.into_iter().map(|text| ("Later", text)))
        .chain(fields)
        .chain([
            ("Still has to happen", note.todo.as_str()),
            ("", &note.page),
        ]);
    let mut left = most;
    let mut told = String::new();
    for (name, text) in parts {
        let text = brief(text, left);
        if text.is_empty() {
            continue;
        }
        left = left.saturating_sub(count(&text) + count(name));
        if !told.is_empty() {
            told = format!("{} ", ended(&told));
        }
        if !name.is_empty() {
            told.push_str(&format!("{name}: "));
        }
        told.push_str(&text);
    }
    format!("{state} {told}").trim().to_owned()
}

pub fn named(name: &str, text: &str) -> String {
    match (name, text) {
        ("", text) => text.to_owned(),
        (name, "") => name.to_owned(),
        (name, text) => format!("{name}: {text}"),
    }
}

fn is_lasting(note: &Note) -> bool {
    let is_law = matches!(
        note.kind,
        Kind::Rule | Kind::Magic | Kind::World | Kind::Style
    );
    !note.is_over() && is_law || note.is_pinned
}

pub fn lasting(book: &Book, room: usize) -> (String, BTreeSet<u32>) {
    let order = |note: &&Note| match note.kind {
        _ if note.is_pinned => 0,
        Kind::Style => 1,
        Kind::Rule => 2,
        Kind::Magic => 3,
        _ => 4,
    };
    let mut notes: Vec<&Note> = book.notes.iter().filter(|note| is_lasting(note)).collect();
    notes.sort_by_key(order);
    let mut left = room;
    let (mut world, mut style) = (String::new(), String::new());
    let mut ids = BTreeSet::new();
    for note in notes {
        let line = named(&note.name, &entry(note, LAW));
        let long = count(&line);
        if long > left {
            continue;
        }
        left -= long;
        ids.insert(note.id);
        let part = if note.kind == Kind::Style {
            &mut style
        } else {
            &mut world
        };
        part.push_str(&format!("- {}\n", ended(&line)));
    }
    let mut text = String::new();
    for (name, part) in [
        (
            "True in this world. Nothing that is written breaks it, and what has a price is paid",
            world,
        ),
        ("The way of writing", style),
    ] {
        if !part.is_empty() {
            text.push_str(&format!("{name}:\n{part}"));
        }
    }
    (text, ids)
}

fn field(name: &str, text: &str, most: usize) -> String {
    let text = brief(text, most);
    if text.is_empty() {
        String::new()
    } else {
        format!(" {name}: {}", ended(&text))
    }
}

fn speech(card: &Card) -> String {
    let speech = brief(&card.speech, 20);
    if card.sample.is_empty() {
        return speech;
    }
    let sample = format!("for example \"{}\"", brief(&card.sample, 20));
    if speech.is_empty() {
        sample
    } else {
        format!("{}, {sample}", speech.trim_end_matches('.'))
    }
}

pub fn sheet(book: &Book, card: &Card, has_secret: bool) -> String {
    let hides = if has_secret { &card.hides } else { "" };
    let is_new = card.owner == Owner::Writer || !is_seen(book, card);
    let look = if is_new { &card.look } else { "" };
    let mut text = format!("{}.", head(card));
    for (name, own, most) in [
        ("Look", look, 18),
        ("Way of talking", &speech(card), 45),
        ("Wants", &card.wants, 25),
        (
            "Hides, nobody else knows it and it is never said openly",
            hides,
            25,
        ),
        ("To the others", &card.stands, 25),
        ("Knows", &card.knows, 30),
        ("Before the book", &card.history, 35),
        (
            "Way through the book, a direction that has not happened yet",
            &card.arc,
            25,
        ),
    ] {
        text.push_str(&field(name, own, most));
    }
    let steps: Vec<String> = later(&card.steps).map(ended).collect();
    text.push_str(&field("Since the beginning", &steps.join(" "), 60));
    let near = |name: &str| {
        let mut here = book.stage.here().filter(|other| other.name != card.name);
        let words = plain(name);
        here.any(|other| other.name == name || other.is_named(&words))
    };
    let ties = card.relations.iter().filter(|tie| near(&tie.to));
    for tie in ties.take(MOST_SHEETS) {
        text.push_str(&field(&format!("To {}", tie.to), &tie.text, 20));
    }
    text
}

pub fn people(book: &Book, is_help: bool) -> String {
    let mut text = String::new();
    let own = book.stage.of(Owner::Writer);
    let own: Vec<String> = own.map(|card| sheet(book, card, true)).collect();
    if !own.is_empty() {
        let name = if is_help {
            "Main character"
        } else {
            "Played by the other writer"
        };
        text.push_str(&format!("{name}: {}\n", own.join(" ")));
    }
    let is_other = |card: &&Card| card.owner != Owner::Writer;
    let mut here: Vec<&Card> = book.stage.here().filter(is_other).collect();
    here.sort_by_key(|card| card.owner != Owner::Mate);
    if !here.is_empty() {
        text.push_str("Those who are there:\n");
    }
    for (place, card) in here.iter().enumerate() {
        let line = if place < MOST_SHEETS {
            sheet(book, card, card.owner == Owner::Mate)
        } else {
            format!("{}.", head(card))
        };
        text.push_str(&format!("- {line}\n"));
    }
    let away = book.stage.cast.iter().filter(|card| !card.is_here);
    let away = away.filter(|card| card.owner != Owner::Writer && !card.is_unnamed());
    let away = away.filter(|card| !card.who.is_empty());
    let away = away.take(MOST_AWAY).map(|card| brief(&head(card), 12));
    let away: Vec<String> = away.collect();
    if !away.is_empty() {
        text.push_str(&format!("Known, but not there now: {}.\n", away.join("; ")));
    }
    text
}

pub fn place_note(book: &Book) -> Option<&Note> {
    let roots = |text: &str| -> BTreeSet<String> {
        let words = plain(text).into_iter();
        let words = words.filter(|word| word.chars().count() > 2 && word != "the");
        words.map(|word| root(&word).to_owned()).collect()
    };
    let now = roots(&book.stage.place);
    let places = book.notes.iter();
    let places = places.filter(|note| note.kind == Kind::Place && !note.is_over());
    let shared = places.map(|note| {
        let own = roots(&note.name);
        let common = own.intersection(&now).count();
        (common * 100 / own.len().max(1), common, note)
    });
    let shared = shared.filter(|(part, ..)| *part >= 50);
    let best = shared.max_by_key(|(part, common, _)| (*common, *part));
    best.map(|(.., note)| note)
}

pub fn place(book: &Book) -> String {
    let name = &book.stage.place;
    if name.is_empty() {
        return String::new();
    }
    let Some(note) = place_note(book) else {
        return format!("Place now: {}", ended(name));
    };
    let known = ended(&entry(note, PLACE));
    let is_same = plain(&note.name) == plain(name);
    let named = if is_same {
        name.clone()
    } else {
        format!("{name} ({})", note.name)
    };
    format!("Place now: {} {known}", ended(&named))
        .trim()
        .to_owned()
}

pub fn window(book: &Book) -> usize {
    let mut best = book.recent();
    let mut long: usize = book.latest().iter().map(|piece| piece.text.len()).sum();
    while long > MOST_WHOLE && best + 1 < book.pieces.len() {
        long -= book.pieces[best].text.len();
        best += 1;
    }
    let now = book.order(book.now);
    for from in (0..best).rev() {
        let before = &book.pieces[from];
        long += before.text.len();
        if long > WHOLE || book.order(before.chapter) > now {
            break;
        }
        if from.is_multiple_of(STEP) {
            best = from;
        }
    }
    best
}

pub fn stands(book: &Book) -> &[String] {
    let own = book.pieces.iter().rev();
    let mut own = own.take_while(|piece| piece.chapter == book.now);
    own.find(|piece| !piece.now.is_empty())
        .map_or(&[], |piece| &piece.now)
}

pub fn past(book: &Book) -> String {
    let range = book.range(book.now);
    let until = window(book).clamp(range.start, range.end) - range.start;
    book.told_until(book.now, until)
}

#[cfg(test)]
mod tests {
    use super::*;
    use quill_book::Relation;
    use quill_book::book::By;
    use quill_book::points::Stand;
    use quill_book::samples::book;

    #[test]
    fn a_text_is_shortened_at_the_end_of_a_sentence() {
        let text = "Magic is cold. It takes the warmth of a hand. Who has none left, dies.";
        let two = "Magic is cold. It takes the warmth of a hand.";
        assert_eq!(brief(text, 10), two);
        assert_eq!(brief(text, 3), "Magic is cold.");
        assert_eq!(brief("One, two, three, four", 2), "One, two\u{2026}");
        assert_eq!(brief(text, 0), "");
        assert_eq!(brief(text, 90), text);
    }

    #[test]
    fn the_main_genre_is_told_whole_and_the_others_in_short() {
        let mut book = book();
        book.genre.main = "epic fantasy".into();
        book.genre.more = vec!["romance".into(), "my own".into()];
        let own = "Everybody eats. Nobody pays.";
        book.genre.set_guide("my own", own);
        let text = genre(&book);
        for part in [
            "Avoid: chosen ones without a doubt",
            "It is romance as well: two people who want",
            "Readers expect: a clear centre in these two",
            "It is my own as well: Everybody eats. Nobody pays.",
        ] {
            assert!(text.contains(part), "{part}: {text}");
        }
        assert!(!text.contains("eyes like oceans"));
    }

    fn point(id: u32, text: &str, stand: Stand, chapter: Option<u32>) -> Point {
        Point {
            id,
            text: text.into(),
            stand,
            chapter,
            ..Point::default()
        }
    }

    #[test]
    fn the_plan_of_the_chapter_and_the_next_open_point_are_told_as_a_direction() {
        let mut book = book();
        let now = Some(book.now);
        assert_eq!(direction(&book), "");
        let mut act = point(1, "Act one", Stand::Open, None);
        act.points = vec![
            point(2, "Jem comes to the inn", Stand::Written, Some(99)),
            point(3, "Jem finds the letter", Stand::Planned, now),
            point(4, "Mara burns the letter", Stand::Open, None),
        ];
        book.points = vec![act, point(5, "The ferry sinks", Stand::Open, None)];
        let text = direction(&book);
        for part in [
            "- In this part: Jem finds the letter.",
            "- After that: Mara burns the letter.",
            "nothing of it has happened",
        ] {
            assert!(text.contains(part), "{part}: {text}");
        }
        assert!(!text.contains("Jem comes") && !text.contains("ferry"));
        book.points[0].points[1].stand = Stand::Written;
        let text = direction(&book);
        assert!(!text.contains("In this part") && text.contains("- After that: Mara burns"));
        book.points[0].points[1].chapter = None;
        assert_eq!(plan(&book).1.map(|point| point.id), Some(4));
    }

    #[test]
    fn a_note_is_told_with_its_fields_and_its_page() {
        let mut note = Note::new(Kind::Magic, "Warmcraft", "Heat can be moved.");
        note.extra = vec![
            ("Rules".into(), "Only by touch".into()),
            ("What it costs".into(), "The own warmth".into()),
            ("Limits".into(), String::new()),
            ("Who can do it".into(), "Those born in winter".into()),
        ];
        note.page = "The first one was a smith. He froze in June.".into();
        assert_eq!(
            entry(&note, 60),
            "Heat can be moved. Rules: Only by touch. What it costs: The own warmth. Who can do \
             it: Those born in winter. The first one was a smith. He froze in June."
        );
        assert!(!entry(&note, 20).contains("smith"));
        let mut book = book();
        book.note(note);
        let (text, ids) = lasting(&book, LASTING);
        assert!(text.contains("- Warmcraft: Heat can be moved.") && ids.len() == 1);
    }

    #[test]
    fn what_does_not_fit_is_left_for_the_search() {
        let mut book = book();
        for count in 0..20 {
            let text = format!("In the land {count} nobody may own a boat longer than a horse.");
            book.note(Note::new(Kind::Rule, "", &text));
        }
        let id = book.note(Note::new(Kind::Thing, "the bell", "It rings by itself."));
        book.pin_note(id, true);
        let (text, ids) = lasting(&book, LASTING);
        assert!(count(&text) < LASTING + 40 && ids.contains(&id) && ids.len() < 21);
    }

    #[test]
    fn a_sheet_has_the_history_and_the_ties_to_those_who_are_there() {
        let mut book = book();
        let tie = |to: &str, text: &str| Relation {
            to: to.into(),
            text: text.into(),
            ..Relation::default()
        };
        let mara = book.stage.card_mut("Mara").unwrap();
        mara.history = "Came from the coast after the fire.".into();
        mara.arc = "Learns to let somebody in".into();
        mara.hides = "she set the fire".into();
        mara.relations = vec![tie("Jem", "her sister's child"), tie("Rook", "an old debt")];
        let text = people(&book, false);
        for part in [
            "Before the book: Came from the coast after the fire.",
            "a direction that has not happened yet: Learns to let somebody in.",
            "To Jem: her sister's child.",
            "never said openly: she set the fire.",
        ] {
            assert!(text.contains(part), "{part}: {text}");
        }
        assert!(!text.contains("an old debt"));
        book.stage.cast[2].hides = "a deserter".into();
        assert!(!people(&book, false).contains("deserter"));
        book.stage.cast[2].is_here = false;
        let text = people(&book, false);
        let away = "Known, but not there now: Tobin (he, 30), a drunk soldier.";
        assert!(text.contains(away), "{text}");
    }

    #[test]
    fn the_note_of_the_place_is_always_told() {
        let mut book = book();
        book.note(Note::new(Kind::Place, "the mill", "It stands still."));
        let mut inn = Note::new(Kind::Place, "The inn at the ford", "The roof leaks.");
        inn.extra = vec![("Who lives there".into(), "Mara and a goose".into())];
        book.stage.place = "the cellar".into();
        book.note(inn);
        assert_eq!(place(&book), "Place now: the cellar.");
        book.stage.place = "the kitchen of the inn at the ford".into();
        assert_eq!(
            place(&book),
            "Place now: the kitchen of the inn at the ford (The inn at the ford). The roof leaks. \
             Who lives there: Mara and a goose."
        );
        book.stage.place = "The mill".into();
        assert_eq!(place(&book), "Place now: The mill. It stands still.");
    }

    #[test]
    fn the_window_of_the_turns_moves_in_steps() {
        let mut book = book();
        let mut starts = BTreeSet::new();
        let long = "Rain. ".repeat(250);
        for count in 0..40 {
            book.add(By::Writer, &format!("Piece {count}. {long}"), Vec::new());
            let place = book.pieces.len() - 1;
            book.piece_mut(place).unwrap().happened = format!("Thing {count}.");
            starts.insert(window(&book));
            assert!(window(&book) <= book.recent());
            let told = book.pieces[window(&book)..].iter();
            let told: usize = told.map(|piece| piece.text.len()).sum();
            assert!(told <= WHOLE && (count < 16 || told > WHOLE / 2), "{told}");
        }
        assert_eq!(
            starts.into_iter().collect::<Vec<_>>(),
            [0, 6, 12, 18, 24, 30]
        );
        assert!(past(&book).ends_with("Thing 29."));
        for _ in 0..4 {
            book.add(By::Writer, &"Rain. ".repeat(2000), Vec::new());
        }
        assert_eq!(book.recent() + 1, window(&book));
    }
}
