mod large;

use crate::book::{Book, By, Card, Owner, Pronoun};
use crate::notes::{Kind, Note};
use crate::points::{Point, Stand};
pub use large::large;

pub fn book() -> Book {
    let mut book = Book::new("test");
    book.new_chapter("");
    book.title = "The Cellar".into();
    book.stage.place = "the old inn".into();
    for (name, owner, pronoun, who) in [
        ("Jem", Owner::Writer, Pronoun::She, "a thief"),
        ("Mara", Owner::Mate, Pronoun::She, "the innkeeper"),
        ("Tobin", Owner::Shared, Pronoun::He, "a drunk soldier"),
    ] {
        book.stage.add(Card {
            pronoun,
            who: who.into(),
            age: Some(30),
            is_filled: true,
            ..Card::new(name, owner)
        });
    }
    book
}

pub const LATER: [(usize, &str); 4] = [
    (8, "bridge burns"),
    (11, "deserter"),
    (15, "Tobin is dead"),
    (15, "The death"),
];

const DAYS: [&str; 20] = [
    "Jem comes to the inn at the ford with a bag of letters. Mara pours soup and asks for four coins. Tobin the ferryman sits by the fire and carves a spoon.",
    "Jem sorts the letters on the long table. One of them has no name on it. Mara puts it behind the clock.",
    "Tobin takes Jem across the river to the mill. The bridge beside the ferry is old and nobody mends it.",
    "The miller pays for his letter with a sack of flour. Jem carries it home on her back.",
    "Mara and Jem bake bread. Mara says that her sister went to the coast and never wrote.",
    "It rains for a week. The river comes up to the second step of the inn.",
    "Two riders ask for a man with a scar on his hand. Mara says that nobody like that lives here. Tobin keeps his hand under the table.",
    "In the night the bridge burns. In the morning only two black posts stand in the water. From now on Tobin's ferry is the only way across.",
    "The miller's daughter brings eggs. She and Jem count the posts that are left of the crossing.",
    "Jem opens the letter without a name. It is only a list of numbers.",
    "Tobin tells Jem and Mara that he is a deserter. He ran from the war three winters ago, and the riders look for him.",
    "Mara hides Tobin's coat in the cellar. Jem reads the numbers again and finds that they are days.",
    "The riders come back. Jem tells them that the ferryman has gone north.",
    "The river falls. A cart gets stuck in the ford, and Jem pulls it out with the miller.",
    "The rope of the ferry breaks and the water takes the boat. In the evening Tobin is dead. They find him below the mill.",
    "They bury the ferryman under the willow. Mara says his name, and nobody else speaks.",
    "Jem writes a letter to his mother and does not know where to send it.",
    "Mara takes over the ferry. She cannot swim and tells nobody.",
    "The last number on the list is today. Nothing happens until noon.",
    "At noon Mara's sister stands at the door of the inn.",
];

pub fn long() -> Book {
    let mut book = book();
    book.title = "The Post at the Ford".into();
    book.stage.place = "the inn".into();
    book.stage.card_mut("Tobin").unwrap().who = "the ferryman".into();
    book.chapters.clear();
    book.idea.idea = "A woman who carries letters stays at an inn by a river.".into();
    book.idea.end = "Tobin is dead, and the sister comes home.".into();
    for (place, text) in DAYS.into_iter().enumerate() {
        let number = place + 1;
        let title = if number == 15 { "The death" } else { "" };
        book.new_chapter(title);
        let is_dead = number > 15;
        for card in &mut book.stage.cast {
            card.is_here = card.name != "Tobin" || !is_dead;
        }
        for text in text.split_inclusive(". ") {
            book.add(By::Writer, text, Vec::new());
            let place = book.pieces.len() - 1;
            let piece = book.piece_mut(place).unwrap();
            piece.happened = text.trim().to_owned();
            (piece.is_read, piece.is_checked) = (true, true);
        }
        let from = book.pieces.last().unwrap().id;
        let chapter = book.now;
        let count = book.range(chapter).len();
        book.sum_up(chapter, count, text);
        let mut note = |kind: Kind, name: &str, text: &str| {
            book.learn(Note::new(kind, name, text), from);
        };
        match number {
            3 => note(Kind::Place, "the bridge", "Old, beside the ferry."),
            7 => note(Kind::Promise, "", "Whom do the two riders look for?"),
            8 => note(Kind::Place, "the bridge", "Gone since the bridge burns."),
            11 => note(Kind::Thing, "the coat", "The coat of a deserter."),
            _ => {}
        }
        if [8, 11, 15].contains(&number) {
            let mut event = Note::new(Kind::Event, "", text);
            (event.chapter, event.is_own) = (Some(chapter), true);
            book.note(event);
            book.points.push(Point {
                id: 9000 + chapter,
                text: text.into(),
                stand: Stand::Written,
                chapter: Some(chapter),
                ..Point::default()
            });
        }
    }
    let (first, _) = DAYS[0].split_once('.').unwrap();
    book.points.insert(
        0,
        Point {
            id: 9999,
            text: first.into(),
            stand: Stand::Written,
            chapter: Some(book.chapters[0].id),
            ..Point::default()
        },
    );
    book
}
