use crate::book::{Block, Look, Manuscript, Run, Sheet};
use crate::wish::{Format, Mark, Numbers, Start, Wish};
use proptest::prelude::*;
use roxmltree::Node;
use std::io::{Cursor, Read};

const SIGNS: &[&str] = &[
    "#",
    "*",
    "**",
    "_",
    "<",
    ">",
    "&",
    "&amp;",
    "&#32;",
    "$",
    "\\",
    "@",
    "`",
    "~",
    "[",
    "](x)",
    "!",
    "|",
    "-",
    "--",
    "---",
    "+",
    "=",
    "==",
    ":",
    ".",
    "1.",
    "2)",
    "//",
    "/*",
    "\"",
    "'",
    "{",
    "}",
    "(",
    ")",
    "\n",
    " ",
    "  ",
    "\t",
    "\u{a0}",
    "\u{ad}",
    "\u{200d}",
    "\u{200b}",
    "\u{2011}",
    "“",
    "”",
    "‘",
    "’",
    "„",
    "—",
    "–",
    "…",
    "ä",
    "é",
    "ê",
    "e\u{301}",
    "ß",
    "Ł",
    "😀",
    "👩\u{200d}🚀",
    "❤\u{fe0f}",
    "漢",
    "ع",
    "<br>",
    "</p>",
    "]]>",
    "<!--",
    "%",
    "^",
    "http://a.b/c?d=e&f=g",
    "a@b.c",
    "#let x",
    "#import",
    "<open>",
    "@book",
    "\\n",
    "\\u{41}",
    "word",
    "Zoë",
    "I",
    "a",
    "0",
];

fn signs() -> impl Strategy<Value = String> {
    prop_oneof![
        6 => prop::sample::select(SIGNS).prop_map(str::to_owned),
        2 => "[a-zA-Z]{1,8}",
        2 => Just(" ".to_owned()),
    ]
}

pub fn text() -> impl Strategy<Value = String> {
    let part = prop_oneof![10 => signs(), 1 => any::<char>().prop_map(String::from)];
    prop::collection::vec(part, 0..14).prop_map(|parts| parts.concat())
}

fn run(text: impl Strategy<Value = String>) -> impl Strategy<Value = Run> {
    let look = (any::<bool>(), any::<bool>(), prop::bool::weighted(0.2));
    let look = prop_oneof![2 => Just((false, false, false)), 3 => look];
    (text, look).prop_map(|(text, (is_italic, is_bold, is_small))| Run {
        text,
        look: Look {
            is_italic,
            is_bold,
            is_small,
        },
    })
}

fn blocks_of(run: impl Strategy<Value = Run>) -> impl Strategy<Value = Vec<Block>> {
    let block = prop_oneof![
        8 => prop::collection::vec(run, 0..5).prop_map(Block::Text),
        1 => Just(Block::Break),
    ];
    prop::collection::vec(block, 0..6)
}

pub fn blocks() -> impl Strategy<Value = Vec<Block>> {
    blocks_of(run(text()))
}

pub fn signed_blocks() -> impl Strategy<Value = Vec<Block>> {
    let text = prop::collection::vec(signs(), 0..40).prop_map(|parts| parts.concat());
    blocks_of(run(text))
}

pub fn prepared(blocks: Vec<Block>) -> Vec<Block> {
    let sheet = Sheet {
        blocks,
        ..Sheet::default()
    };
    let book = Manuscript {
        chapters: vec![sheet],
        ..Manuscript::default()
    };
    let mut book = crate::text::prepared(&book);
    book.chapters
        .pop()
        .map(|sheet| sheet.blocks)
        .unwrap_or_default()
}

pub fn books() -> impl Strategy<Value = Manuscript> {
    let number = prop::option::of(1..200u32);
    let sheet = (number, text(), blocks()).prop_map(|(number, title, blocks)| Sheet {
        id: 0,
        title,
        number,
        blocks,
    });
    let lines = prop::collection::vec(text(), 6);
    let parts = prop::collection::vec(blocks(), 4);
    let sheets = prop::collection::vec(sheet, 0..4);
    (lines, parts, sheets).prop_map(|(mut lines, mut parts, chapters)| {
        let mut book = Manuscript {
            chapters,
            ..Manuscript::default()
        };
        let front = &mut book.front;
        let own = [
            &mut front.title,
            &mut front.subtitle,
            &mut front.author,
            &mut front.series,
            &mut front.publisher,
            &mut front.language,
        ];
        for (own, line) in own.into_iter().zip(lines.drain(..)) {
            *own = line;
        }
        let own = [
            &mut front.copyright,
            &mut front.dedication,
            &mut front.epigraph,
            &mut front.about,
        ];
        for (own, part) in own.into_iter().zip(parts.drain(..)) {
            *own = part;
        }
        crate::text::prepared(&book)
    })
}

pub fn wishes() -> impl Strategy<Value = Wish> {
    let numbers = prop::sample::select(vec![
        Numbers::None,
        Numbers::Figure,
        Numbers::Word,
        Numbers::ChapterFigure,
        Numbers::ChapterWord,
    ]);
    let start = prop::sample::select(vec![Start::Plain, Start::SmallCapitals, Start::DropCapital]);
    let mark = prop::sample::select(vec![Mark::Stars, Mark::Ornament]);
    let all = (numbers, start, mark, any::<bool>(), text());
    all.prop_map(|(numbers, start, mark, has_contents, contact)| Wish {
        format: Format::Text,
        numbers,
        start,
        mark,
        has_contents,
        contact: crate::text::clean(&contact).into_owned(),
    })
}

pub fn entries(data: &[u8]) -> Vec<(String, Vec<u8>)> {
    let mut pack = zip::ZipArchive::new(Cursor::new(data)).expect("a zip");
    let count = pack.len();
    let read = |at| {
        let mut file = pack.by_index(at).expect("a file");
        let mut data = Vec::new();
        file.read_to_end(&mut data).expect("its data");
        (file.name().expect("a name").into_owned(), data)
    };
    (0..count).map(read).collect()
}

pub fn add(all: &mut Vec<Run>, text: &str, look: Look) {
    match all.last_mut() {
        _ if text.is_empty() => {}
        Some(last) if last.look == look => last.text.push_str(text),
        _ => all.push(Run {
            text: text.to_owned(),
            look,
        }),
    }
}

fn page_runs(node: Node, look: Look, all: &mut Vec<Run>) {
    for child in node.children() {
        let mut look = look;
        match child.tag_name().name() {
            "" => add(all, child.text().unwrap_or_default(), look),
            "br" => add(all, "\n", look),
            "em" => look.is_italic = true,
            "strong" => look.is_bold = true,
            "span" => look.is_small |= child.attribute("class") == Some("small"),
            other => panic!("{other}"),
        }
        page_runs(child, look, all);
    }
}

pub fn page_blocks(section: Node) -> Vec<Block> {
    let paragraphs = section
        .children()
        .filter(|one| one.tag_name().name() == "p");
    let all = paragraphs.map(|one| {
        if one.attribute("class") == Some("break") {
            return Block::Break;
        }
        let mut runs = Vec::new();
        page_runs(one, Look::default(), &mut runs);
        Block::Text(runs)
    });
    all.collect()
}
