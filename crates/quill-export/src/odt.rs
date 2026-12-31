#[cfg(test)]
mod tests;

use crate::book::{Block, Look, Manuscript, Run, plain};
use crate::day;
use crate::pack::Pack;
use crate::text;
use crate::wish::{Mark, Paper, Start, Wish};
use crate::words;
use crate::xml;

const MIME: &str = "application/vnd.oasis.opendocument.text";
const START: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n";
const SPACES: &str = "xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\" \
    xmlns:style=\"urn:oasis:names:tc:opendocument:xmlns:style:1.0\" \
    xmlns:text=\"urn:oasis:names:tc:opendocument:xmlns:text:1.0\" \
    xmlns:fo=\"urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0\" \
    xmlns:svg=\"urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0\" \
    xmlns:xlink=\"http://www.w3.org/1999/xlink\" \
    xmlns:dc=\"http://purl.org/dc/elements/1.1/\" \
    xmlns:meta=\"urn:oasis:names:tc:opendocument:xmlns:meta:1.0\"";

fn letters(out: &mut String, text: &str) {
    let mut before = ' ';
    for c in text.chars() {
        match c {
            '\n' => out.push_str("<text:line-break/>"),
            '\t' => out.push_str("<text:tab/>"),
            ' ' if before == ' ' => out.push_str("<text:s/>"),
            _ => xml::put(out, c.encode_utf8(&mut [0; 4])),
        }
        before = if matches!(c, '\n' | '\t') { ' ' } else { c };
    }
}

fn look_name(look: Look) -> String {
    let bits =
        u8::from(look.is_italic) | u8::from(look.is_bold) << 1 | u8::from(look.is_small) << 2;
    format!("T{bits}")
}

fn runs(out: &mut String, runs: &[Run]) {
    for run in runs {
        if run.look == Look::default() {
            letters(out, &run.text);
        } else {
            let name = look_name(run.look);
            out.push_str(&format!("<text:span text:style-name=\"{name}\">"));
            letters(out, &run.text);
            out.push_str("</text:span>");
        }
    }
}

fn put(out: &mut String, style: &str, all: &[Run]) {
    out.push_str(&format!("<text:p text:style-name=\"{style}\">"));
    runs(out, all);
    out.push_str("</text:p>\n");
}

fn line(out: &mut String, style: &str, text: &str) {
    if !text.is_empty() {
        put(out, style, &[plain(text)]);
    }
}

fn blocks(out: &mut String, blocks: &[Block], wish: &Wish, has_start: bool) {
    let mut is_first = true;
    for (at, block) in blocks.iter().enumerate() {
        match block {
            Block::Break if wish.mark == Mark::Stars => line(out, "Scene_20_break", "* * *"),
            Block::Break => line(out, "Scene_20_break", "\u{2766}"),
            Block::Text(all) => {
                let is_verse = text::is_verse(all);
                let style = match (is_verse, is_first) {
                    (true, _) => "Verse",
                    (false, true) => "First_20_paragraph",
                    (false, false) => "Text_20_body",
                };
                if at == 0 && has_start && wish.start != Start::Plain && !is_verse {
                    put(out, style, &text::opened(all));
                } else {
                    put(out, style, all);
                }
            }
        }
        is_first = match block {
            Block::Break => true,
            Block::Text(all) => text::is_verse(all),
        };
    }
}

fn heading(out: &mut String, at: usize, label: &str, title: &str) {
    let style = if at == 1 { "H1" } else { "Heading_20_1" };
    out.push_str(&format!(
        "<text:h text:style-name=\"{style}\" text:outline-level=\"1\">\
         <text:bookmark text:name=\"chapter{at}\"/>"
    ));
    letters(out, label);
    if !label.is_empty() && !title.is_empty() {
        out.push_str("<text:line-break/>");
    }
    letters(out, title);
    out.push_str("</text:h>\n");
}

fn contents(out: &mut String, title: &str, names: &[String]) {
    out.push_str(&format!(
        "<text:table-of-content text:name=\"contents\" text:protected=\"false\">\
         <text:table-of-content-source text:outline-level=\"1\">\
         <text:table-of-content-entry-template text:outline-level=\"1\" \
         text:style-name=\"Contents_20_1\"><text:index-entry-link-start/>\
         <text:index-entry-text/><text:index-entry-link-end/>\
         </text:table-of-content-entry-template></text:table-of-content-source>\n\
         <text:index-body><text:p text:style-name=\"Front_20_heading\">{title}</text:p>\n"
    ));
    for (at, name) in names.iter().enumerate() {
        out.push_str(&format!(
            "<text:p text:style-name=\"Contents_20_1\">\
             <text:a xlink:type=\"simple\" text:style-name=\"Index_20_Link\" \
             text:visited-style-name=\"Index_20_Link\" xlink:href=\"#chapter{}\">",
            at + 1
        ));
        letters(out, name);
        out.push_str("</text:a></text:p>\n");
    }
    out.push_str("</text:index-body></text:table-of-content>\n");
}

fn body(book: &Manuscript, wish: &Wish) -> String {
    let front = &book.front;
    let own = words::of(&front.language);
    let mut out = String::new();
    line(&mut out, "Title", &front.title);
    line(&mut out, "Subtitle", &front.subtitle);
    line(&mut out, "Author", &front.author);
    line(&mut out, "Author", &front.series);
    line(&mut out, "Author", &front.publisher);
    for part in [&front.copyright, &front.dedication, &front.epigraph] {
        for (at, block) in part.iter().enumerate() {
            let style = if at == 0 {
                "Front_20_start"
            } else {
                "Front_20_matter"
            };
            match block {
                Block::Break => line(&mut out, "Scene_20_break", "* * *"),
                Block::Text(all) => put(&mut out, style, all),
            }
        }
    }
    let labels = book
        .chapters
        .iter()
        .map(|sheet| words::label(sheet.number, wish.numbers, &front.language));
    let labels: Vec<String> = labels.collect();
    let sheets = || book.chapters.iter().zip(&labels);
    if wish.has_contents && !labels.is_empty() {
        let names = sheets().map(|(sheet, label)| words::name(label, &sheet.title));
        contents(&mut out, own.contents, &names.collect::<Vec<_>>());
    }
    for (at, (sheet, label)) in sheets().enumerate() {
        heading(&mut out, at + 1, label, &sheet.title);
        blocks(&mut out, &sheet.blocks, wish, true);
    }
    if !front.about.is_empty() {
        heading(&mut out, book.chapters.len() + 1, "", own.about);
        blocks(&mut out, &front.about, wish, false);
    }
    out
}

fn content(book: &Manuscript, wish: &Wish) -> String {
    let mut looks = String::new();
    for bits in 1..8u8 {
        let mut kind = String::new();
        for (bit, text) in [
            (1, "fo:font-style=\"italic\" "),
            (2, "fo:font-weight=\"bold\" "),
            (4, "fo:font-variant=\"small-caps\" "),
        ] {
            kind.push_str(if bits & bit != 0 { text } else { "" });
        }
        looks.push_str(&format!(
            "<style:style style:name=\"T{bits}\" style:family=\"text\">\
             <style:text-properties {kind}/></style:style>\n"
        ));
    }
    let mut body = body(book, wish);
    let first = body.split('"').nth(1).unwrap_or_default().to_owned();
    if first != "H1" {
        body = body.replacen(&format!("\"{first}\""), "\"P1\"", 1);
    }
    format!(
        "{START}<office:document-content {SPACES} office:version=\"1.3\">\n\
         <office:automatic-styles>\n{looks}\
         <style:style style:name=\"P1\" style:family=\"paragraph\" \
         style:parent-style-name=\"{first}\" style:master-page-name=\"Front\"/>\n\
         <style:style style:name=\"H1\" style:family=\"paragraph\" \
         style:parent-style-name=\"Heading_20_1\" style:master-page-name=\"Standard\">\
         <style:paragraph-properties style:page-number=\"1\"/></style:style>\n\
         </office:automatic-styles>\n\
         <office:body><office:text>\n{body}</office:text></office:body>\n\
         </office:document-content>\n"
    )
}

fn styles(language: &str, paper: Paper) -> String {
    let (wide, high) = paper.inches();
    let language = words::tag(language);
    let short = words::short(&language);
    let region = words::region(&language).unwrap_or_else(|| "none".to_owned());
    let next = "fo:break-before=\"page\"";
    let centre = "fo:text-align=\"center\"";
    let gap = "fo:margin-top=\"0in\" fo:margin-bottom=\"0.11in\"";
    let all = [
        (
            "Text_20_body",
            "Standard",
            "fo:line-height=\"130%\" fo:text-indent=\"0.25in\"".to_owned(),
            "",
        ),
        (
            "First_20_paragraph",
            "Text_20_body",
            "fo:text-indent=\"0in\"".to_owned(),
            "",
        ),
        (
            "Verse",
            "Standard",
            "fo:line-height=\"130%\" fo:margin-left=\"0.5in\" fo:margin-top=\"0.12in\" fo:margin-bottom=\"0.12in\"".to_owned(),
            "",
        ),
        (
            "Scene_20_break",
            "Standard",
            format!(
                "{centre} fo:margin-top=\"0.17in\" fo:margin-bottom=\"0.17in\" fo:keep-with-next=\"always\""
            ),
            "",
        ),
        (
            "Title",
            "Standard",
            format!("{centre} fo:margin-top=\"2in\" fo:margin-bottom=\"0.17in\""),
            "26pt",
        ),
        (
            "Subtitle",
            "Standard",
            format!("{centre} fo:margin-top=\"0in\" fo:margin-bottom=\"0.17in\""),
            "14pt",
        ),
        (
            "Author",
            "Standard",
            format!("{centre} fo:margin-top=\"0in\" fo:margin-bottom=\"0.33in\""),
            "13pt",
        ),
        (
            "Heading_20_1",
            "Standard",
            format!(
                "{next} {centre} fo:margin-top=\"1in\" fo:margin-bottom=\"0.33in\" fo:keep-with-next=\"always\""
            ),
            "16pt",
        ),
        (
            "Front_20_heading",
            "Standard",
            format!("{next} {centre} fo:margin-top=\"1in\" fo:margin-bottom=\"0.33in\""),
            "14pt",
        ),
        ("Front_20_matter", "Standard", gap.to_owned(), ""),
        (
            "Front_20_start",
            "Front_20_matter",
            format!("{next} {gap}"),
            "",
        ),
        (
            "Contents_20_1",
            "Standard",
            "fo:margin-top=\"0in\" fo:margin-bottom=\"0.06in\"".to_owned(),
            "",
        ),
        ("Footer", "Standard", centre.to_owned(), ""),
    ];
    let mut out = String::new();
    for (name, base, paragraph, size) in all {
        let shown = name.replace("_20_", " ");
        let level = if name == "Heading_20_1" {
            " style:default-outline-level=\"1\""
        } else {
            ""
        };
        let size = if size.is_empty() {
            String::new()
        } else {
            format!("<style:text-properties fo:font-size=\"{size}\"/>")
        };
        out.push_str(&format!(
            "<style:style style:name=\"{name}\" style:display-name=\"{shown}\" \
             style:family=\"paragraph\" style:parent-style-name=\"{base}\"{level}>\
             <style:paragraph-properties {paragraph}/>{size}</style:style>\n"
        ));
    }
    format!(
        "{START}<office:document-styles {SPACES} office:version=\"1.3\">\n\
         <office:font-face-decls><style:font-face style:name=\"Georgia\" \
         svg:font-family=\"Georgia\" style:font-family-generic=\"roman\"/>\
         </office:font-face-decls>\n<office:styles>\n\
         <style:default-style style:family=\"paragraph\">\
         <style:paragraph-properties fo:orphans=\"2\" fo:widows=\"2\"/>\
         <style:text-properties style:font-name=\"Georgia\" fo:font-size=\"11pt\" \
         fo:language=\"{short}\" fo:country=\"{region}\"/></style:default-style>\n\
         <style:style style:name=\"Standard\" style:family=\"paragraph\"/>\n{out}\
         <style:style style:name=\"Index_20_Link\" style:display-name=\"Index Link\" \
         style:family=\"text\"/>\n\
         </office:styles>\n<office:automatic-styles>\
         <style:page-layout style:name=\"pages\"><style:page-layout-properties \
         fo:page-width=\"{wide:.4}in\" fo:page-height=\"{high:.4}in\" fo:margin=\"1in\"/>\
         <style:footer-style><style:header-footer-properties fo:margin-top=\"0.2in\"/>\
         </style:footer-style></style:page-layout>\
         <style:page-layout style:name=\"plain\"><style:page-layout-properties \
         fo:page-width=\"{wide:.4}in\" fo:page-height=\"{high:.4}in\" fo:margin=\"1in\"/>\
         </style:page-layout></office:automatic-styles>\n\
         <office:master-styles><style:master-page style:name=\"Standard\" \
         style:page-layout-name=\"pages\"><style:footer><text:p text:style-name=\"Footer\">\
         <text:page-number>1</text:page-number></text:p></style:footer></style:master-page>\
         <style:master-page style:name=\"Front\" style:page-layout-name=\"plain\"/>\
         </office:master-styles>\n</office:document-styles>\n"
    )
}

pub fn write(book: &Manuscript, wish: &Wish, paper: Paper) -> std::io::Result<Vec<u8>> {
    let front = &book.front;
    let mut files = String::new();
    for (name, kind) in [
        ("/", MIME),
        ("content.xml", "text/xml"),
        ("styles.xml", "text/xml"),
        ("meta.xml", "text/xml"),
    ] {
        files.push_str(&format!(
            "<manifest:file-entry manifest:full-path=\"{name}\" manifest:media-type=\"{kind}\"/>\n"
        ));
    }
    let manifest = format!(
        "{START}<manifest:manifest xmlns:manifest=\"urn:oasis:names:tc:opendocument:xmlns:manifest:1.0\" \
         manifest:version=\"1.3\">\n{files}</manifest:manifest>\n"
    );
    let (title, author, now) = (
        xml::safe(&front.title),
        xml::safe(&front.author),
        day::now(),
    );
    let tag = words::tag(&front.language);
    let meta = format!(
        "{START}<office:document-meta {SPACES} office:version=\"1.3\"><office:meta>\
         <meta:generator>zestquill</meta:generator><dc:title>{title}</dc:title>\
         <meta:initial-creator>{author}</meta:initial-creator><dc:creator>{author}</dc:creator>\
         <dc:language>{tag}</dc:language><meta:creation-date>{now}</meta:creation-date>\
         </office:meta></office:document-meta>\n"
    );
    let mut pack = Pack::new(MIME)?;
    pack.add("content.xml", &content(book, wish))?;
    pack.add("styles.xml", &styles(&front.language, paper))?;
    pack.add("meta.xml", &meta)?;
    pack.add("META-INF/manifest.xml", &manifest)?;
    pack.end()
}
