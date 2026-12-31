use crate::book::Manuscript;
use crate::cover::Cover;
use crate::epub::pages::{blocks, heading, title};
use crate::wish::Wish;
use crate::words;
use crate::xml;

const STYLE: &str = include_str!("html.css");
const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn put_picture(out: &mut String, data: &[u8]) {
    for part in data.chunks(3) {
        let byte = |at: usize| u32::from(part.get(at).copied().unwrap_or(0));
        let all = byte(0) << 16 | byte(1) << 8 | byte(2);
        for at in 0..4 {
            let letter = LETTERS[(all >> (18 - 6 * at) & 63) as usize];
            out.push(if at > part.len() {
                '='
            } else {
                char::from(letter)
            });
        }
    }
}

pub fn write(book: &Manuscript, wish: &Wish, cover: Option<&Cover>) -> String {
    let front = &book.front;
    let own = words::of(&front.language);
    let tag = words::tag(&front.language);
    let name = if front.title.is_empty() {
        "* * *"
    } else {
        &front.title
    };
    let mut out = format!(
        "<!DOCTYPE html>\n<html lang=\"{tag}\">\n<head>\n<meta charset=\"utf-8\"/>\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"/>\n\
         <meta name=\"author\" content=\"{}\"/>\n<title>{}</title>\n\
         <style>\n{STYLE}</style>\n</head>\n<body>\n",
        xml::safe(&front.author),
        xml::safe(name),
    );
    if let Some(cover) = cover {
        out.push_str("<div class=\"cover\"><img alt=\"\" src=\"data:");
        out.push_str(cover.kind.mime());
        out.push_str(";base64,");
        put_picture(&mut out, &cover.data);
        out.push_str("\"/></div>\n");
    }
    out.push_str(&format!(
        "<header class=\"title\">\n{}</header>\n",
        title(front)
    ));
    let parts = [
        ("copyright", &front.copyright),
        ("dedication", &front.dedication),
        ("epigraph", &front.epigraph),
    ];
    for (class, all) in parts.iter().filter(|(_, all)| !all.is_empty()) {
        out.push_str(&format!("<section class=\"{class}\">\n"));
        blocks(&mut out, all, wish, false);
        out.push_str("</section>\n");
    }
    let labels = book.chapters.iter().map(|sheet| {
        let label = words::label(sheet.number, wish.numbers, &front.language);
        let name = words::name(&label, &sheet.title);
        (label, name)
    });
    let labels: Vec<(String, String)> = labels.collect();
    if wish.has_contents && !labels.is_empty() {
        out.push_str(&format!("<nav>\n<h2>{}</h2>\n<ol>\n", own.contents));
        for (at, (_, name)) in labels.iter().enumerate() {
            let name = xml::safe(name);
            out.push_str(&format!(
                "<li><a href=\"#chapter-{}\">{name}</a></li>\n",
                at + 1
            ));
        }
        out.push_str("</ol>\n</nav>\n");
    }
    for (at, (sheet, (label, _))) in book.chapters.iter().zip(&labels).enumerate() {
        out.push_str(&format!("<section id=\"chapter-{}\">\n", at + 1));
        out.push_str(&heading(label, &sheet.title));
        blocks(&mut out, &sheet.blocks, wish, true);
        out.push_str("</section>\n");
    }
    if !front.about.is_empty() {
        out.push_str(&format!(
            "<section class=\"about\">\n<h1>{}</h1>\n",
            own.about
        ));
        blocks(&mut out, &front.about, wish, false);
        out.push_str("</section>\n");
    }
    out.push_str("</body>\n</html>\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::book::Block;
    use crate::samples::{books, page_blocks, wishes};
    use crate::wish::Start;
    use proptest::prelude::*;
    use roxmltree::{Document, ParsingOptions};

    proptest! {
        #[test]
        fn a_page_holds_the_text_exactly(book in books(), mut wish in wishes()) {
            wish.start = Start::Plain;
            let text = write(&book, &wish, None);
            let options = ParsingOptions { allow_dtd: true, ..ParsingOptions::default() };
            let page = Document::parse_with_options(&text, options).expect("a page");
            let is_chapter = |id: &str| id.starts_with("chapter-");
            let sections = page.descendants().filter(|one| one.attribute("id").is_some_and(is_chapter));
            let told: Vec<Vec<Block>> = sections.map(page_blocks).collect();
            let expected: Vec<_> = book.chapters.iter().map(|one| one.blocks.clone()).collect();
            prop_assert_eq!(told, expected);
        }
    }

    #[test]
    fn a_picture_is_written_in_base_64() {
        let told = |data: &[u8]| {
            let mut out = String::new();
            put_picture(&mut out, data);
            out
        };
        assert_eq!(told(b"Man"), "TWFu");
        assert_eq!(told(b"Ma"), "TWE=");
        assert_eq!(told(b"M"), "TQ==");
        assert_eq!(told(b"Many"), "TWFueQ==");
        assert_eq!(told(&[]), "");
    }
}
