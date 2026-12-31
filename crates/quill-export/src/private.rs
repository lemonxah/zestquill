use crate::book::Manuscript;
use crate::cover::Cover;
use crate::samples::entries;
use crate::wish::{Format, Paper, Script, Wish};
use crate::work::Work;
use crate::{export, pdf};
use quill_book::cast::Relation;
use quill_book::chapters::Sum;
use quill_book::front::Matter;
use quill_book::{
    Book, Card, Chapter, Chat, Genre, Idea, Note, Piece, Point, Remark, Stage, Thought,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::sync::Arc;

#[derive(Default)]
struct Words(Vec<String>);

impl Words {
    fn next(&mut self) -> String {
        let word = format!("geheim{:03}x", self.0.len());
        self.0.push(word.clone());
        word
    }

    fn walk(&mut self, value: &mut Value) {
        match value {
            Value::String(text) if text.is_empty() => *text = self.next(),
            Value::Array(all) => all.iter_mut().for_each(|one| self.walk(one)),
            Value::Object(all) => all.values_mut().for_each(|one| self.walk(one)),
            _ => {}
        }
    }

    fn fill<T: Serialize + DeserializeOwned>(&mut self, value: T) -> T {
        let mut value = serde_json::to_value(value).expect("a value");
        self.walk(&mut value);
        serde_json::from_value(value).expect("the value again")
    }
}

fn one() -> Vec<String> {
    vec![String::new()]
}

fn card() -> Card {
    Card {
        others: one(),
        relations: vec![Relation::default()],
        pictures: one(),
        ..Card::default()
    }
}

fn piece(words: &mut Words, id: u32, chapter: u32) -> Piece {
    let piece = words.fill(Piece {
        wishes: one(),
        here: one(),
        speakers: one(),
        takes: vec![String::new(), String::new()],
        ..Piece::default()
    });
    Piece {
        id,
        chapter,
        ..piece
    }
}

fn told(piece: Piece, gap: &str, text: &str) -> Arc<Piece> {
    Arc::new(Piece {
        gap: gap.into(),
        text: text.into(),
        ..piece
    })
}

fn book(words: &mut Words) -> Book {
    let mut book = words.fill(Book {
        genre: Genre {
            more: one(),
            ..Genre::default()
        },
        sections: one(),
        uses: one(),
        chapters: vec![
            Chapter {
                id: 1,
                sums: vec![Sum::default()],
                ..Chapter::default()
            },
            Chapter {
                id: 2,
                is_out: true,
                sums: vec![Sum::default()],
                ..Chapter::default()
            },
        ],
        now: 1,
        next: 90,
        stage: Stage {
            cast: vec![card()],
            ..Stage::default()
        },
        notes: vec![Note {
            knows: one(),
            extra: vec![(String::new(), String::new())],
            pictures: one(),
            ..Note::default()
        }],
        refused: one(),
        kept: vec![(
            1,
            Stage {
                cast: vec![card()],
                ..Stage::default()
            },
        )],
        ..Book::default()
    });
    book.stage.cast[0].page = words.next();
    book.genre.guides.insert(words.next(), words.next());
    book.idea = words.fill(Idea::default());
    book.thoughts = vec![Thought {
        id: 30,
        text: words.next(),
        ..Thought::default()
    }];
    let point = |words: &mut Words, points: Vec<Point>| Point {
        text: words.next(),
        cards: vec![words.next()],
        points,
        ..Point::default()
    };
    let inner = point(words, Vec::new());
    book.points = vec![point(words, vec![inner])];
    book.notes[0].page = words.next();
    book.remarks = vec![words.fill(Remark {
        chapter: 1,
        ..Remark::default()
    })];
    let mut chat = words.fill(Chat::default());
    chat.pieces = vec![Arc::new(piece(words, 40, 0))];
    book.chats = vec![chat];
    let left_out = Piece {
        is_out: true,
        ..piece(words, 11, 1)
    };
    book.pieces = vec![
        told(piece(words, 10, 1), "", "Offenbar kam das Boot."),
        Arc::new(left_out),
        told(piece(words, 12, 1), "\n\n", "Es kam *spät*."),
        Arc::new(piece(words, 13, 2)),
    ];
    book.title = "Offen Eins".into();
    book.subtitle = "Offen Zwei".into();
    book.author = "Offen Drei".into();
    book.language = "de".into();
    book.matter = Matter {
        series: "Offen Vier".into(),
        publisher: "Offen Fünf".into(),
        copyright: "Offen Sechs".into(),
        dedication: "Offen Sieben".into(),
        epigraph: "Offen Acht".into(),
        about: "Offen Neun".into(),
        ..Matter::default()
    };
    book.chapters[0].title = "Offen Zehn".into();
    book.chapters[0].tail = String::new();
    book
}

fn has(data: &[u8], word: &str) -> bool {
    data.windows(word.len()).any(|part| part == word.as_bytes())
}

fn check(name: &str, data: &[u8], words: &Words) {
    for word in &words.0 {
        assert!(!has(data, word), "{word} is in {name}");
    }
}

fn formats() -> Vec<Format> {
    let (script, paper) = (Script::Times, Paper::A4);
    vec![
        Format::Epub,
        Format::Word(paper),
        Format::WordSubmission { script, paper },
        Format::OpenDocument(paper),
        Format::Html,
        Format::Markdown,
        Format::Text,
    ]
}

fn sample() -> (Manuscript, Words) {
    let mut words = Words::default();
    let book = book(&mut words);
    assert!(words.0.len() > 80, "{}", words.0.len());
    let whole = serde_json::to_vec(&book).expect("the book");
    assert!(has(&whole, &words.0[0]));
    (book.manuscript(None), words)
}

#[test]
fn only_the_manuscript_goes_into_a_file() {
    let (book, words) = sample();
    let folder = tempfile::tempdir().expect("a folder");
    for format in formats() {
        let path = folder.path().join("book");
        let done = export(&book, &Wish::new(format), &path, &Work::default());
        assert!(done.is_ok(), "{format:?}");
        let data = std::fs::read(&path).expect("the file");
        let is_pack = matches!(format.ending(), "epub" | "docx" | "odt");
        let mut whole = if is_pack { Vec::new() } else { data.clone() };
        for (name, part) in if is_pack { entries(&data) } else { Vec::new() } {
            whole.extend(name.into_bytes());
            whole.extend(part);
        }
        check(format.ending(), &data, &words);
        check(format.ending(), &whole, &words);
        for word in ["Offen Eins", "Offen Drei", "Offen Zehn", "Offenbar", "spät"] {
            assert!(has(&whole, word), "{word} is missing in {format:?}");
        }
    }
}

#[test]
fn only_the_manuscript_goes_onto_the_pages() {
    let (book, words) = sample();
    let cover = None::<&Cover>;
    for (name, text) in pdf::tests::all_pages(&book, cover) {
        check(name, text.as_bytes(), &words);
        for word in ["Eins", "Drei", "Zehn", "Offenbar", "spät"] {
            assert!(text.contains(word), "{word} is missing in {name}: {text}");
        }
    }
}
