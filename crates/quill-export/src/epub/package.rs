use super::pages::{Kind, Leaves};
use crate::book::{Front, Manuscript};
use crate::cover::Cover;
use crate::wish::Wish;
use crate::words;
use crate::xml::safe;

pub struct Package<'a> {
    pub book: &'a Manuscript,
    pub wish: &'a Wish,
    pub leaves: &'a Leaves,
    pub cover: Option<&'a Cover>,
    pub changed: &'a str,
}

fn is_isbn(digits: &str) -> bool {
    let values: Option<Vec<u32>> = digits.chars().map(|c| c.to_digit(10)).collect();
    let Some(values) = values.filter(|all| all.len() == 13) else {
        return false;
    };
    let sum: u32 = values
        .iter()
        .enumerate()
        .map(|(at, one)| one * (1 + 2 * (at as u32 % 2)))
        .sum();
    sum.is_multiple_of(10)
}

fn mixed(text: &str, salt: u64) -> u64 {
    let start = 0xcbf2_9ce4_8422_2325 ^ salt;
    let mix = |sum: u64, byte: u8| (sum ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
    let sum = text.bytes().fold(start, mix);
    let sum = (sum ^ sum >> 30).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    sum ^ sum >> 31
}

fn isbn(front: &Front) -> Option<String> {
    let digits: String = front
        .isbn
        .chars()
        .filter(|c| !matches!(c, '-' | ' '))
        .collect();
    is_isbn(&digits).then_some(digits)
}

fn name(book: &Manuscript) -> String {
    if let Some(isbn) = isbn(&book.front) {
        return format!("urn:isbn:{isbn}");
    }
    let front = &book.front;
    let first = book.chapters.first().map_or(0, |one| one.id).to_string();
    let own = format!(
        "{}\n{}\n{}\n{first}",
        front.title, front.author, front.language
    );
    let (one, two) = (mixed(&own, 1), mixed(&own, 2));
    format!(
        "urn:uuid:{:08x}-{:04x}-4{:03x}-{:04x}-{:012x}",
        one >> 32,
        one >> 16 & 0xffff,
        one & 0xfff,
        two >> 48 & 0x3fff | 0x8000,
        two & 0xffff_ffff_ffff
    )
}

impl Package<'_> {
    fn is_linear(&self) -> bool {
        self.wish.has_contents
    }

    fn metadata(&self) -> String {
        let front = &self.book.front;
        let mut out = format!(
            "<dc:identifier id=\"book-id\">{}</dc:identifier>\n\
             <dc:title id=\"title\">{}</dc:title>\n\
             <meta refines=\"#title\" property=\"title-type\">main</meta>\n",
            safe(&name(self.book)),
            safe(if front.title.is_empty() {
                "Untitled"
            } else {
                &front.title
            }),
        );
        let mut add = |text: String| {
            out.push_str(&text);
            out.push('\n');
        };
        if !front.subtitle.is_empty() {
            let subtitle = safe(&front.subtitle);
            add(format!("<dc:title id=\"subtitle\">{subtitle}</dc:title>"));
            add("<meta refines=\"#subtitle\" property=\"title-type\">subtitle</meta>".to_owned());
        }
        add(format!(
            "<dc:language>{}</dc:language>",
            words::tag(&front.language)
        ));
        if !front.author.is_empty() {
            add(format!(
                "<dc:creator id=\"author\">{}</dc:creator>",
                safe(&front.author)
            ));
            add(
                "<meta refines=\"#author\" property=\"role\" scheme=\"marc:relators\">aut</meta>"
                    .to_owned(),
            );
        }
        if !front.publisher.is_empty() {
            add(format!(
                "<dc:publisher>{}</dc:publisher>",
                safe(&front.publisher)
            ));
        }
        let is_year = front.year.len() == 4 && !front.year.starts_with('0');
        if is_year && front.year.chars().all(|c| c.is_ascii_digit()) {
            add(format!("<dc:date>{}</dc:date>", front.year));
        }
        if !front.series.is_empty() {
            let series = safe(&front.series);
            add(format!(
                "<meta property=\"belongs-to-collection\" id=\"series\">{series}</meta>"
            ));
            add("<meta refines=\"#series\" property=\"collection-type\">series</meta>".to_owned());
        }
        add(format!(
            "<meta property=\"dcterms:modified\">{}</meta>",
            self.changed
        ));
        for (name, value) in [
            ("accessMode", "textual"),
            ("accessModeSufficient", "textual"),
            ("accessibilityFeature", "structuralNavigation"),
            ("accessibilityFeature", "tableOfContents"),
            ("accessibilityFeature", "readingOrder"),
            ("accessibilityHazard", "none"),
        ] {
            add(format!("<meta property=\"schema:{name}\">{value}</meta>"));
        }
        if self.cover.is_some() {
            add("<meta name=\"cover\" content=\"cover\"/>".to_owned());
        }
        out
    }

    pub fn package(&self) -> String {
        let (mut items, mut spine) = (String::new(), String::new());
        for (at, leaf) in self.leaves.all.iter().enumerate() {
            let id = leaf.file.trim_end_matches(".xhtml");
            let kind = "application/xhtml+xml";
            let file = &leaf.file;
            items.push_str(&format!(
                "<item id=\"page-{id}\" href=\"{file}\" media-type=\"{kind}\"/>\n"
            ));
            let is_text = |kind| matches!(kind, Kind::Chapter | Kind::About);
            let has_begun = self.leaves.all[..at].iter().any(|leaf| is_text(leaf.kind));
            if self.is_linear() && is_text(leaf.kind) && !has_begun {
                spine.push_str("<itemref idref=\"contents\"/>\n");
            }
            spine.push_str(&format!("<itemref idref=\"page-{id}\"/>\n"));
        }
        let is_missing = self.is_linear() && !spine.contains("\"contents\"");
        if is_missing {
            spine.push_str("<itemref idref=\"contents\"/>\n");
        }
        if let Some(cover) = self.cover {
            items.push_str(&format!(
                "<item id=\"cover\" href=\"{}\" media-type=\"{}\" properties=\"cover-image\"/>\n",
                cover.kind.file(),
                cover.kind.mime()
            ));
        }
        let own = words::of(&self.book.front.language);
        let mut guide = String::new();
        if self.is_linear() {
            guide.push_str(&format!(
                "<reference type=\"toc\" title=\"{}\" href=\"contents.xhtml\"/>\n",
                own.contents
            ));
        }
        if let Some(place) = self.leaves.places.first() {
            let title = safe(&place.name);
            let file = &place.file;
            guide.push_str(&format!(
                "<reference type=\"text\" title=\"{title}\" href=\"{file}\"/>\n"
            ));
        }
        if !guide.is_empty() {
            guide = format!("<guide>\n{guide}</guide>\n");
        }
        let tag = words::tag(&self.book.front.language);
        let metadata = self.metadata();
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
             <package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" \
             unique-identifier=\"book-id\" xml:lang=\"{tag}\">\n\
             <metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\">\n{metadata}</metadata>\n\
             <manifest>\n{items}\
             <item id=\"contents\" href=\"contents.xhtml\" \
             media-type=\"application/xhtml+xml\" properties=\"nav\"/>\n\
             <item id=\"ncx\" href=\"toc.ncx\" media-type=\"application/x-dtbncx+xml\"/>\n\
             <item id=\"style\" href=\"style.css\" media-type=\"text/css\"/>\n</manifest>\n\
             <spine toc=\"ncx\">\n{spine}</spine>\n{guide}</package>\n"
        )
    }

    pub fn contents(&self) -> String {
        let front = &self.book.front;
        let own = words::of(&front.language);
        let mut list = String::new();
        let mut add = |name: &str, file: &str, id: &str| {
            let name = safe(name);
            let id = if id.is_empty() {
                String::new()
            } else {
                format!("#{id}")
            };
            list.push_str(&format!("<li><a href=\"{file}{id}\">{name}</a></li>\n"));
        };
        for place in &self.leaves.places {
            add(&place.name, &place.file, &place.id);
        }
        if self.leaves.places.is_empty() {
            let title = if front.title.is_empty() {
                "* * *"
            } else {
                &front.title
            };
            add(title, "title.xhtml", "");
        }
        let mut marks = String::new();
        let mut add = |kind: &str, file: &str, name: &str| {
            let name = safe(name);
            marks.push_str(&format!(
                "<li><a epub:type=\"{kind}\" href=\"{file}\">{name}</a></li>\n"
            ));
        };
        let title = if front.title.is_empty() {
            "* * *"
        } else {
            &front.title
        };
        add("titlepage", "title.xhtml", title);
        if self.is_linear() {
            add("toc", "contents.xhtml", own.contents);
        }
        if let Some(first) = self.leaves.places.first() {
            add("bodymatter", &first.file, &first.name);
        }
        let heading = own.contents;
        super::pages::page(
            front,
            heading,
            &format!(
                "<nav epub:type=\"toc\" role=\"doc-toc\" id=\"toc\">\n<h1>{heading}</h1>\n\
                 <ol>\n{list}</ol>\n</nav>\n\
                 <nav epub:type=\"landmarks\" hidden=\"hidden\">\n<ol>\n{marks}</ol>\n</nav>\n"
            ),
        )
    }

    pub fn old_contents(&self) -> String {
        let front = &self.book.front;
        let mut points = String::new();
        let mut add = |at: usize, name: &str, file: &str| {
            let name = safe(name);
            points.push_str(&format!(
                "<navPoint id=\"point-{at}\" playOrder=\"{at}\">\
                 <navLabel><text>{name}</text></navLabel><content src=\"{file}\"/></navPoint>\n"
            ));
        };
        for (at, place) in self.leaves.places.iter().enumerate() {
            add(at + 1, &place.name, &format!("{}#{}", place.file, place.id));
        }
        if self.leaves.places.is_empty() {
            add(1, &front.title, "title.xhtml");
        }
        let tag = words::tag(&front.language);
        let title = safe(&front.title);
        let name = safe(&name(self.book));
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
             <ncx xmlns=\"http://www.daisy.org/z3986/2005/ncx/\" version=\"2005-1\" \
             xml:lang=\"{tag}\">\n<head>\n<meta name=\"dtb:uid\" content=\"{name}\"/>\n\
             <meta name=\"dtb:depth\" content=\"1\"/>\n\
             <meta name=\"dtb:totalPageCount\" content=\"0\"/>\n\
             <meta name=\"dtb:maxPageNumber\" content=\"0\"/>\n</head>\n\
             <docTitle><text>{title}</text></docTitle>\n<navMap>\n{points}</navMap>\n</ncx>\n"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_isbn_is_checked_before_it_is_used() {
        let named = |isbn: &str| {
            let front = Front {
                isbn: isbn.into(),
                ..Front::default()
            };
            name(&Manuscript {
                front,
                chapters: vec![],
            })
        };
        assert_eq!(named("978-0-306-40615-7"), "urn:isbn:9780306406157");
        assert!(named("978-0-306-40615-8").starts_with("urn:uuid:"));
        assert!(named("later").starts_with("urn:uuid:"));
        assert_eq!(named(""), named("soon"));
        assert_eq!(named("").len(), "urn:uuid:".len() + 36);
    }
}
