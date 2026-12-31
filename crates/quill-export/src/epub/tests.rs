use super::*;
use crate::book::{Block, Sheet, Told, paragraph};
use crate::cover::tests::DOT;
use crate::samples::{books, entries, page_blocks, wishes};
use crate::wish::{Format, Start};
use proptest::prelude::*;
use roxmltree::{Document, Node, ParsingOptions};
use std::collections::{BTreeMap, BTreeSet};

const XHTML: &str = "application/xhtml+xml";

struct Held {
    files: BTreeMap<String, Vec<u8>>,
}

impl Held {
    fn new(data: &[u8]) -> Self {
        let files = entries(data);
        assert_eq!(files[0].0, "mimetype");
        assert_eq!(files[0].1, b"application/epub+zip");
        assert_eq!(&data[30..58], b"mimetypeapplication/epub+zip");
        let count = files.len();
        let files: BTreeMap<_, _> = files.into_iter().collect();
        assert_eq!(files.len(), count);
        Self { files }
    }

    fn text(&self, name: &str) -> &str {
        let data = self
            .files
            .get(name)
            .unwrap_or_else(|| panic!("no file {name}"));
        std::str::from_utf8(data).expect("text")
    }
}

fn parsed(text: &str) -> Document<'_> {
    let options = ParsingOptions {
        allow_dtd: true,
        ..ParsingOptions::default()
    };
    Document::parse_with_options(text, options).unwrap_or_else(|fault| panic!("{fault}: {text}"))
}

fn named<'a, 'b>(page: &'a Document<'b>, name: &'a str) -> impl Iterator<Item = Node<'a, 'b>> {
    page.descendants()
        .filter(move |one| one.tag_name().name() == name)
}

fn ids(page: &Document) -> BTreeSet<String> {
    let all: Vec<_> = page
        .descendants()
        .filter_map(|one| one.attribute("id"))
        .collect();
    let own: BTreeSet<_> = all.iter().map(|id| (*id).to_owned()).collect();
    assert_eq!(own.len(), all.len(), "the same id twice");
    own
}

fn check(data: &[u8]) -> Held {
    let told = Held::new(data);
    let container = parsed(told.text("META-INF/container.xml"));
    let root = named(&container, "rootfile")
        .next()
        .and_then(|one| one.attribute("full-path"));
    assert_eq!(root, Some("EPUB/package.opf"));
    let package = parsed(told.text("EPUB/package.opf"));
    ids(&package);
    let items: BTreeMap<&str, Node> = named(&package, "item")
        .map(|one| (one.attribute("href").expect("a file"), one))
        .collect();
    let listed: BTreeSet<String> = items.keys().map(|name| format!("EPUB/{name}")).collect();
    let own = ["mimetype", "META-INF/container.xml", "EPUB/package.opf"];
    let held = told
        .files
        .keys()
        .filter(|name| !own.contains(&name.as_str()))
        .cloned();
    assert_eq!(held.collect::<BTreeSet<_>>(), listed);
    for name in ["identifier", "title", "language"] {
        let found = named(&package, name).next().and_then(|one| one.text());
        assert!(
            found.is_some_and(|text| !text.trim().is_empty()),
            "no {name}"
        );
    }
    let own_id = package.root_element().attribute("unique-identifier");
    let own_name = named(&package, "identifier").next().expect("a name");
    assert_eq!(own_name.attribute("id"), own_id);
    let changed = named(&package, "meta")
        .filter(|one| one.attribute("property") == Some("dcterms:modified"))
        .filter(|one| {
            one.text()
                .is_some_and(|text| text.len() == 20 && text.ends_with('Z'))
        });
    assert_eq!(changed.count(), 1);
    let navs = items
        .values()
        .filter(|one| one.attribute("properties") == Some("nav"));
    assert_eq!(navs.count(), 1);
    let known: BTreeSet<_> = items
        .values()
        .filter_map(|one| one.attribute("id"))
        .collect();
    let spine: Vec<_> = named(&package, "itemref")
        .filter_map(|one| one.attribute("idref"))
        .collect();
    assert!(!spine.is_empty());
    assert_eq!(spine.iter().collect::<BTreeSet<_>>().len(), spine.len());
    assert!(spine.iter().all(|id| known.contains(id)));
    let toc = named(&package, "spine")
        .next()
        .and_then(|one| one.attribute("toc"));
    assert!(toc.is_some_and(|id| known.contains(id)));
    let mut places = BTreeSet::new();
    let mut count = 0;
    for (name, item) in &items {
        let kind = item.attribute("media-type");
        if kind == Some(XHTML) {
            let page = parsed(told.text(&format!("EPUB/{name}")));
            count += 1;
            places.insert((*name).to_owned());
            places.extend(ids(&page).into_iter().map(|id| format!("{name}#{id}")));
            let title = named(&page, "title").next().and_then(|one| one.text());
            assert!(title.is_some_and(|text| !text.trim().is_empty()));
            assert!(page.root_element().attribute("lang").is_some());
        }
    }
    assert!(count < 300, "{count} pages");
    let contents = parsed(told.text("EPUB/contents.xhtml"));
    let links = || named(&contents, "a").filter_map(|one| one.attribute("href"));
    let read: BTreeSet<_> = items
        .iter()
        .filter(|(_, item)| spine.iter().any(|id| item.attribute("id") == Some(id)))
        .map(|(name, _)| *name)
        .collect();
    for link in links() {
        let file = link.split('#').next().unwrap_or(link);
        assert!(read.contains(file), "{file} is no page of the book");
    }
    let guide = named(&package, "reference").filter_map(|one| one.attribute("href"));
    let old = parsed(told.text("EPUB/toc.ncx"));
    ids(&old);
    let points: Vec<_> = named(&old, "content")
        .filter_map(|one| one.attribute("src"))
        .collect();
    assert!(!points.is_empty());
    for link in links().chain(guide).chain(points.iter().copied()) {
        assert!(places.contains(link), "{link} leads nowhere");
    }
    let uid = named(&old, "meta").find(|one| one.attribute("name") == Some("dtb:uid"));
    assert_eq!(
        uid.and_then(|one| one.attribute("content")),
        own_name.text()
    );
    told
}

fn chapters(told: &Held) -> Vec<Vec<Block>> {
    let pages = told
        .files
        .keys()
        .filter(|name| name.starts_with("EPUB/chapter-"));
    let mut chapters = Vec::new();
    for name in pages {
        let page = parsed(told.text(name));
        let sections = named(&page, "section").map(page_blocks);
        chapters.extend(sections);
    }
    chapters
}

fn sheets(count: u32) -> Manuscript {
    let sheet = |number| Sheet {
        number: Some(number),
        blocks: vec![paragraph(format!("Text {number}"))],
        ..Sheet::default()
    };
    Manuscript {
        chapters: (1..=count).map(sheet).collect(),
        ..Manuscript::default()
    }
}

proptest! {
    #[test]
    fn an_epub_is_valid_and_holds_the_text_exactly(book in books(), mut wish in wishes(), has_cover: bool) {
        wish.start = Start::Plain;
        let cover = Cover::new(DOT.to_vec()).filter(|_| has_cover);
        let told = check(&write(&book, &wish, cover.as_ref()).expect("a file"));
        let expected: Vec<_> = book.chapters.iter().map(|one| one.blocks.clone()).collect();
        prop_assert_eq!(chapters(&told), expected);
    }

    #[test]
    fn small_and_dropped_capitals_change_no_letter(book in books(), wish in wishes()) {
        let told = check(&write(&book, &wish, None).expect("a file"));
        let text = |all: &[Vec<Block>]| {
            let all = all.iter().map(|one| one.iter().map(Block::text).collect::<Vec<_>>());
            all.collect::<Vec<_>>()
        };
        let expected: Vec<_> = book.chapters.iter().map(|one| one.blocks.clone()).collect();
        prop_assert_eq!(text(&chapters(&told)), text(&expected));
    }
}

#[test]
fn a_book_with_many_chapters_stays_below_300_files() {
    for count in [0, 1, 250, 251, 900] {
        let book = sheets(count);
        let told = check(&write(&book, &Wish::new(Format::Epub), None).expect("a file"));
        let all = chapters(&told);
        assert_eq!(all.len(), count as usize);
        let last = all.last().and_then(|one| one.first()).map(Block::text);
        assert_eq!(last, (count != 0).then(|| format!("Text {count}")));
    }
}

#[test]
fn only_a_paragraph_of_some_lines_gets_a_drop_capital() {
    let long = "The tide went out & it did not come back. ".repeat(6);
    let long = long.trim();
    let wish = Wish {
        start: Start::DropCapital,
        ..Wish::new(Format::Epub)
    };
    for (text, count) in [(long, 1), ("The tide went out.", 0)] {
        let mut book = sheets(1);
        book.chapters[0].blocks = vec![paragraph(text)];
        let told = check(&write(&book, &wish, None).expect("a file"));
        let page = parsed(told.text("EPUB/chapter-001.xhtml"));
        let dropped = named(&page, "span").filter(|one| one.attribute("class") == Some("drop"));
        assert_eq!(dropped.count(), count);
        assert_eq!(chapters(&told)[0][0].text(), text);
    }
}

#[test]
fn the_contents_page_stands_before_the_first_chapter() {
    let mut book = sheets(2);
    book.front.title = "Salt".into();
    book.front.dedication = vec![paragraph("For Ada")];
    let mut wish = Wish::new(Format::Epub);
    let spine = |wish: &Wish| {
        let told = check(&write(&book, wish, None).expect("a file"));
        let package = parsed(told.text("EPUB/package.opf"));
        let all = named(&package, "itemref").filter_map(|one| one.attribute("idref"));
        all.map(str::to_owned).collect::<Vec<_>>()
    };
    assert_eq!(
        spine(&wish),
        [
            "page-title",
            "page-dedication",
            "contents",
            "page-chapter-001",
            "page-chapter-002"
        ]
    );
    wish.has_contents = false;
    assert_eq!(
        spine(&wish),
        [
            "page-title",
            "page-dedication",
            "page-chapter-001",
            "page-chapter-002"
        ]
    );
}
