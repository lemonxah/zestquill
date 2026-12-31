use super::*;
use crate::samples::{books, entries, wishes};
use proptest::prelude::*;
use roxmltree::{Document, Node};

fn letters_of(node: Node, look: Look, all: &mut Vec<Run>) {
    for child in node.children() {
        let mut look = look;
        let text = match child.tag_name().name() {
            "" => child.text().unwrap_or_default().to_owned(),
            "line-break" => "\n".to_owned(),
            "tab" => "\t".to_owned(),
            "s" => " ".to_owned(),
            "span" => {
                let name = child.attributes().find(|one| one.name() == "style-name");
                let bits =
                    name.and_then(|one| one.value().trim_start_matches('T').parse::<u8>().ok());
                let bits = bits.expect("a look");
                look = Look {
                    is_italic: bits & 1 != 0,
                    is_bold: bits & 2 != 0,
                    is_small: bits & 4 != 0,
                };
                String::new()
            }
            _ => String::new(),
        };
        crate::samples::add(all, &text, look);
        letters_of(child, look, all);
    }
}

fn chapters(text: &str) -> Vec<Vec<Block>> {
    let found = Document::parse(text).expect("a document");
    let body = found
        .descendants()
        .find(|one| one.tag_name().name() == "text")
        .expect("a text");
    let mut chapters = Vec::new();
    for node in body.children().filter(Node::is_element) {
        let name = node.attributes().find(|one| one.name() == "style-name");
        match (node.tag_name().name(), name.map(|one| one.value())) {
            ("h", _) => chapters.push(Vec::new()),
            ("p", Some("Scene_20_break")) => {
                if let Some(last) = chapters.last_mut() {
                    last.push(Block::Break);
                }
            }
            ("p", _) => {
                let mut runs = Vec::new();
                letters_of(node, Look::default(), &mut runs);
                if let Some(last) = chapters.last_mut() {
                    last.push(Block::Text(runs));
                }
            }
            _ => {}
        }
    }
    chapters
}

proptest! {
    #[test]
    fn an_open_document_holds_the_text_exactly(book in books(), mut wish in wishes()) {
        wish.start = Start::Plain;
        let data = write(&book, &wish, Paper::A4).expect("a file");
        let files = entries(&data);
        prop_assert_eq!(&files[0], &("mimetype".to_owned(), MIME.as_bytes().to_vec()));
        for (name, data) in &files[1..] {
            let text = std::str::from_utf8(data).expect("text");
            prop_assert!(Document::parse(text).is_ok(), "{}: {}", name, text);
        }
        let content = files.iter().find(|(name, _)| name == "content.xml").expect("content");
        let mut told = chapters(std::str::from_utf8(&content.1).expect("text"));
        let mut expected: Vec<_> = book.chapters.iter().map(|one| one.blocks.clone()).collect();
        if !book.front.about.is_empty() {
            expected.push(book.front.about.clone());
        }
        prop_assert_eq!(told.len(), expected.len());
        prop_assert_eq!(&mut told, &mut expected);
    }
}
