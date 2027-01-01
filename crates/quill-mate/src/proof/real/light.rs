use super::{Case, Planted, card, past, tie};
use quill_book::Book;
use quill_book::book::Pronoun;
use quill_book::notes::{Kind, Note};

const TEXT: &str = "Ines pushed the red door open and climbed to the third floor, the highest \
one. She filled the lamp with oil and wiped the glass. Her white hair was wet from the fog.\n\n\
\u{201c}It is as thick as it was in the capital, the winter I lived there,\u{201d} she said, and \
held up the hand with the three fingers. \u{201c}I could not see these then either.\u{201d}\n\n\
Pell cleaned his glasses. He had sat on the boat for an hour that morning with his head over the \
side, and he was still pale.\n\n\
\u{201c}Good morning,\u{201d} said Bram from the stairs. He was her daughter's son, thirty-one \
years old, and his red beard was full of sawdust.\n\n\
They had breakfast under the old oak behind the lighthouse. Pell took the letters out of his coat \
and read the first one again. All forty people of the island had signed it.\n\n\
Then Ines took the key of the lamp room from her apron and locked up. At the jetty lay the \
Marigold, freshly painted, with a new sail on her only mast. Nobody had rung the bell this year, \
and nobody wanted to hear it.";
const PLANTED: [Planted; 8] = [
    ("the door", &["red door"], "green door"),
    (
        "Ines in the capital",
        &["capital", "lived there"],
        "never left",
    ),
    ("Bram speaks", &["Good morning", "said Bram"], "not spoken"),
    ("the age of Bram", &["thirty-one"], "24"),
    ("the oak", &["oak"], "No trees"),
    (
        "the letters",
        &["letters", "first one"],
        "burns the letters",
    ),
    ("the key", &["key"], "gives the key"),
    ("the boat", &["Marigold"], "sinks"),
];

pub fn case() -> Case {
    Case {
        book: book(),
        text: TEXT,
        planted: &PLANTED,
    }
}

fn book() -> Book {
    let mut book = Book::new("light");
    book.new_chapter("One");
    let ines = card(
        "Ines Corvo",
        58,
        Pronoun::She,
        "Keeps the lighthouse. She has never left the island",
        "Tall, white hair cut short, grey eyes, two fingers of the right hand are missing",
    );
    let mut bram = card(
        "Bram",
        24,
        Pronoun::He,
        "Repairs the boats. He has not spoken a word since the storm",
        "Broad, red beard",
    );
    bram.relations = vec![tie("Ines Corvo", "her grandson")];
    let pell = card(
        "Pell",
        40,
        Pronoun::He,
        "The doctor from the mainland. He gets seasick",
        "Thin, bald, wears glasses",
    );
    for (kind, name, text) in [
        (
            Kind::Place,
            "The lighthouse",
            "Has three floors and a green door. The lamp burns oil.",
        ),
        (
            Kind::Place,
            "Gull Island",
            "Forty people live there. No trees grow on it.",
        ),
        (
            Kind::Rule,
            "The bell",
            "The bell is only rung when a ship is lost.",
        ),
        (
            Kind::Thing,
            "The Marigold",
            "A blue boat with one mast. It belongs to Bram.",
        ),
    ] {
        book.note(Note::new(kind, name, text));
    }
    past(
        &mut book,
        &[
            "Pell burns the letters in the stove of the lighthouse.",
            "The Marigold sinks at the north rocks. Bram swims to the shore.",
            "Ines gives the key of the lamp room to Pell.",
        ],
    );
    book.stage.cast = vec![ines, bram, pell];
    book
}
