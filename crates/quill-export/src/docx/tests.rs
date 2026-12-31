use super::*;
use crate::book::Look;
use crate::samples::{add, books, entries, wishes};
use proptest::prelude::*;
use roxmltree::{Document, Node};

fn value<'a>(node: Node<'a, '_>) -> &'a str {
    node.attribute((MAIN, "val")).unwrap_or_default()
}

fn child<'a, 'b>(node: Node<'a, 'b>, name: &str) -> Option<Node<'a, 'b>> {
    node.children().find(|one| one.tag_name().name() == name)
}

fn style<'a>(paragraph: Node<'a, '_>) -> &'a str {
    let own = child(paragraph, "pPr").and_then(|one| child(one, "pStyle"));
    own.map(value).unwrap_or_default()
}

fn told(paragraph: Node) -> Vec<Run> {
    let mut all = Vec::new();
    for run in paragraph
        .children()
        .filter(|one| one.tag_name().name() == "r")
    {
        let marks = child(run, "rPr");
        let is_on = |name| marks.is_some_and(|marks| child(marks, name).is_some());
        let look = Look {
            is_italic: is_on("i"),
            is_bold: is_on("b"),
            is_small: is_on("smallCaps"),
        };
        for part in run.children() {
            let text = match part.tag_name().name() {
                "t" => part.text().unwrap_or_default(),
                "br" => "\n",
                "tab" => "\t",
                "softHyphen" => "\u{ad}",
                "noBreakHyphen" => "\u{2011}",
                _ => "",
            };
            add(&mut all, text, look);
        }
    }
    all
}

fn chapters(document: &Document) -> Vec<Vec<Block>> {
    let mut chapters: Vec<Vec<Block>> = Vec::new();
    for paragraph in document
        .descendants()
        .filter(|one| one.tag_name().name() == "p")
    {
        if style(paragraph) == "Heading1" {
            chapters.push(Vec::new());
        } else if let Some(last) = chapters.last_mut() {
            last.push(match style(paragraph) {
                "SceneBreak" => Block::Break,
                _ => Block::Text(told(paragraph)),
            });
        }
    }
    chapters
}

fn forms() -> impl Strategy<Value = Form> {
    prop_oneof![
        Just(Form::Plain),
        Just(Form::Submission(Script::Times)),
        Just(Form::Submission(Script::Courier)),
    ]
}

proptest! {
    #[test]
    fn a_word_file_holds_the_text_exactly(book in books(), mut wish in wishes(), form in forms()) {
        wish.start = Start::Plain;
        let data = write(&book, &wish, form, Paper::Letter).expect("a file");
        let files = entries(&data);
        prop_assert_eq!(&files[0].0, "[Content_Types].xml");
        let text = |name: &str| {
            let found = files.iter().find(|(own, _)| own == name).expect("a part");
            std::str::from_utf8(&found.1).expect("text")
        };
        for (name, _) in &files {
            prop_assert!(Document::parse(text(name)).is_ok(), "{}: {}", name, text(name));
        }
        let document = Document::parse(text("word/document.xml")).expect("a document");
        let mut expected: Vec<_> = book.chapters.iter().map(|one| one.blocks.clone()).collect();
        if form == Form::Plain && !book.front.about.is_empty() {
            expected.push(book.front.about.clone());
        }
        prop_assert_eq!(chapters(&document), expected.clone());
        let styles = Document::parse(text("word/styles.xml")).expect("styles");
        let known: Vec<_> = styles.descendants().filter_map(|one| one.attribute((MAIN, "styleId"))).collect();
        for paragraph in document.descendants().filter(|one| one.tag_name().name() == "p") {
            prop_assert!(known.contains(&style(paragraph)), "{}", style(paragraph));
        }
        let sections = document.descendants().filter(|one| one.tag_name().name() == "sectPr");
        prop_assert_eq!(sections.count(), 1 + expected.len().max(1));
        let begins = document.descendants().filter(|one| one.attribute((MAIN, "fldCharType")).is_some());
        prop_assert_eq!(begins.count() % 3, 0);
    }
}

#[test]
fn an_empty_book_is_still_a_word_file() {
    let wish = Wish::new(crate::Format::Word(Paper::A4));
    let data = write(&Manuscript::default(), &wish, Form::Plain, Paper::A4).expect("a file");
    assert_eq!(entries(&data).len(), 9);
}
