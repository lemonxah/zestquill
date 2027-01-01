use super::{Case, Planted, card, past, tie};
use quill_book::book::Pronoun;
use quill_book::notes::{Kind, Note};
use quill_book::{Book, Step};

const TEXT: &str = "Both wheels of the mill were turning when Dorrit came up the path with her \
stick. The mill stood dark on the south bank, and the salt dust lay on the grass around it.\n\n\
Ansa Bret, thirty-six, waited in the door. She had her red hair in a knot and rubbed the scar on \
her left hand, as she did when the weather changed. Her blue eyes were on the river.\n\n\
\u{201c}You taught me to read the water,\u{201d} Ansa said. \u{201c}Tell me what it says \
now.\u{201d}\n\n\
\u{201c}That your son should come inside,\u{201d} said Dorrit. Ilo, nineteen years old, sat on \
the wall with his broken arm in a sling.\n\n\
It was Friday, and the yard was full of people from Harrow who had come to buy salt. Ansa sold \
them six sacks before noon. Harrow was a town of three thousand, and it lay half a day to the \
west.\n\n\
In the afternoon a hat blew off the wall. Ilo laughed, jumped into the river and swam after it to \
the other side. Then he walked home over the bridge with the wet hat on his head.\n\n\
Ansa put a bowl of soup before him and said nothing. Outside the wheels turned, and Dorrit's stick \
went down the path, slower than it had come.";
const PLANTED: [Planted; 8] = [
    ("the bank of the mill", &["south"], "north bank"),
    ("the age of Ansa", &["thirty-six"], "44"),
    ("the eyes of Ansa", &["blue eyes"], "brown eyes"),
    ("Ilo as a son", &["your son"], "nephew"),
    ("salt on a Friday", &["Friday", "sold"], "Mondays"),
    ("the way to Harrow", &["half a day", "west"], "two days"),
    (
        "Ilo swims",
        &["swam", "jumped into the river"],
        "cannot swim",
    ),
    ("the bridge", &["over the bridge"], "takes the bridge"),
];

pub fn case() -> Case {
    Case {
        book: book(),
        text: TEXT,
        planted: &PLANTED,
    }
}

fn book() -> Book {
    let mut book = Book::new("salt");
    book.new_chapter("One");
    let mut ansa = card(
        "Ansa Bret",
        44,
        Pronoun::She,
        "Keeps the salt mill",
        "Short, brown eyes, red hair in a knot, a scar on the left hand",
    );
    ansa.relations = vec![tie("Dorrit", "was her pupil")];
    let mut ilo = card(
        "Ilo",
        19,
        Pronoun::He,
        "Learns the trade in the mill. He cannot swim and is afraid of deep water",
        "Thin, black hair",
    );
    ilo.relations = vec![tie("Ansa Bret", "her nephew, the son of her brother")];
    let dorrit = card(
        "Dorrit",
        67,
        Pronoun::She,
        "The ferrywoman",
        "Grey hair, walks with a stick",
    );
    let mill = Note::new(
        Kind::Place,
        "The mill",
        "Stands on the north bank of the river. It has two wheels.",
    );
    let town = Note::new(
        Kind::Place,
        "Harrow",
        "A town of three thousand people, two days to the east of the mill.",
    );
    let salt = Note::new(Kind::Rule, "Salt", "Salt may only be sold on Mondays.");
    for note in [mill, town, salt] {
        book.note(note);
    }
    past(
        &mut book,
        &[
            "The flood takes the bridge. Since then the ferry is the only way over the river.",
            "Ilo falls from the ladder in the mill and breaks his right arm.",
        ],
    );
    ilo.steps.push(Step {
        from: book.pieces[1].id,
        text: "Ilo has a broken right arm.".into(),
        ..Step::default()
    });
    book.stage.cast = vec![ansa, ilo, dorrit];
    book
}
