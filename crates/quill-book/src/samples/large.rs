use crate::book::{Book, By, Card, Owner};
use crate::cast::Relation;
use crate::notes::{Kind, Note};
use crate::pads::Pad;
use crate::points::{Point, Stand};

const PAGE: usize = 280;
const TURN: usize = 110;
const PEOPLE: usize = 150;
const PLACES: usize = 150;

const FIRST: [&str; 16] = [
    "Bar", "Cor", "Dal", "Em", "Fen", "Gar", "Hal", "Is", "Jor", "Kel", "Lor", "Mer", "Nor", "Os",
    "Per", "Ror",
];
const LAST: [&str; 10] = [
    "dan", "wyn", "ric", "la", "mund", "beth", "gar", "sel", "ton", "vik",
];
const KINDS: [&str; 5] = ["Ford", "Mill", "Gate", "Hollow", "Bridge"];
const THINGS: [&str; 24] = [
    "lamp", "door", "letter", "rope", "bread", "coat", "knife", "table", "boat", "bell", "window",
    "fire", "cup", "ladder", "stone", "horse", "sack", "key", "barrel", "fence", "wheel",
    "blanket", "map", "bench",
];
const LINES: [&str; 20] = [
    "P puts the T on the bench and waits.",
    "\u{201c}Did you see the T?\u{201d} P asks.",
    "Nobody in L speaks of the T any more.",
    "Q shakes her head and looks for the T.",
    "The rain has reached L before noon.",
    "P walks from L to the river and counts the steps.",
    "\u{201c}It was not me,\u{201d} says Q. \u{201c}I was at L all day.\u{201d}",
    "The T is cold, and the T beside it is gone.",
    "P and Q carry the T up the stairs.",
    "Somebody has left a T at the door.",
    "Q does not answer and folds the blanket twice.",
    "In the yard a dog barks at the T.",
    "P remembers what Q said about L.",
    "The road to L is closed until the thaw.",
    "\u{201c}Take the T,\u{201d} P says, \u{201c}and don\u{2019}t come back before dark.\u{201d}",
    "It takes them an hour to mend the T.",
    "Q laughs, but P does not.",
    "Behind the mill the T lies in the grass.",
    "P holds the T against the light.",
    "Then the bell rings, and everybody goes inside.",
];

struct Dice(u64);

impl Dice {
    fn next(&mut self, most: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        usize::try_from(self.0 >> 40).unwrap_or(0) % most.max(1)
    }
}

fn person(at: usize) -> String {
    let (first, last) = (at % FIRST.len(), at / FIRST.len());
    format!("{}{}", FIRST[first], LAST[last % LAST.len()])
}

fn place(at: usize) -> String {
    format!("{} {}", person(at), KINDS[at % KINDS.len()])
}

fn said(dice: &mut Dice, words: usize) -> String {
    let mut text = String::new();
    let mut count = 0;
    while count < words {
        let gap = match (text.is_empty(), dice.next(5)) {
            (true, _) => "",
            (_, 0) => "\n\n",
            _ => " ",
        };
        text.push_str(gap);
        let line = LINES[dice.next(LINES.len())];
        for (at, word) in line.split(' ').enumerate() {
            let bare = word.trim_matches(|letter: char| !letter.is_alphanumeric());
            let own = match bare {
                "P" | "Q" => person(dice.next(PEOPLE)),
                "L" => place(dice.next(PLACES)),
                "T" => THINGS[dice.next(THINGS.len())].to_owned(),
                _ => bare.to_owned(),
            };
            text.push_str(if at > 0 { " " } else { "" });
            text.push_str(&word.replacen(bare, &own, 1));
            count += 1;
        }
    }
    text
}

pub fn large(chapters: usize, pages: usize) -> Book {
    let mut dice = Dice(7);
    let mut book = Book::new("large");
    book.title = "The Long Road".into();
    for at in 0..PEOPLE {
        let other = person((at + 1) % PEOPLE);
        let text = "An old friend of the family.".into();
        let relations = vec![Relation {
            to: other,
            text,
            ..Relation::default()
        }];
        book.stage.add(Card {
            who: said(&mut dice, 12),
            look: said(&mut dice, 20),
            wants: said(&mut dice, 20),
            history: said(&mut dice, 60),
            is_filled: true,
            relations,
            ..Card::new(&person(at), Owner::Shared)
        });
    }
    for at in 0..PLACES {
        let kind = Kind::WORLD[at % Kind::WORLD.len()];
        let text = said(&mut dice, 60);
        book.note(Note::new(kind, &place(at), &text));
    }
    for count in 0..chapters {
        let chapter = book.new_chapter(&format!("Part {}", count + 1));
        for turn in 0..pages * PAGE / TURN {
            let by = if turn % 2 == 0 { By::Writer } else { By::Mate };
            book.add(by, &said(&mut dice, TURN), Vec::new());
            let last = book.pieces.len() - 1;
            if let Some(piece) = book.piece_mut(last) {
                (piece.is_read, piece.is_checked) = (true, true);
            }
            if turn % 10 == 0 {
                let mut event = Note::new(Kind::Event, "", &said(&mut dice, 8));
                event.chapter = Some(chapter);
                event.when = format!("day {}", count * 20 + turn / 10);
                book.note(event);
                let from = book.pieces[last].id;
                let text = said(&mut dice, 8);
                book.learn(Note::new(Kind::Promise, "", &text), from);
            }
        }
        for _ in 0..8 {
            let id = book.next_id();
            book.points.push(Point {
                id,
                text: said(&mut dice, 20),
                stand: Stand::Written,
                chapter: Some(chapter),
                ..Point::default()
            });
        }
        let id = book.next_id();
        book.pads.push(Pad {
            id,
            name: format!("Pad {}", count + 1),
            text: said(&mut dice, 400),
            ..Pad::default()
        });
    }
    book
}
