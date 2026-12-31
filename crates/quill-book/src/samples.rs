use crate::book::{Book, Card, Owner, Pronoun};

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
