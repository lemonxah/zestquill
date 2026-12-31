mod parts;
mod styles;
#[cfg(test)]
mod tests;

use crate::book::{Block, Manuscript, Run, count_words, plain};
use crate::pack::Pack;
use crate::pdf::{byline, running};
use crate::text;
use crate::wish::{Mark, Paper, Script, Start, Wish};
use crate::words;
use crate::xml;
use parts::{LINKS, MAIN, START};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    Front,
    FirstChapter,
    Chapter,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    Plain,
    Submission(Script),
}

struct Page<'a> {
    out: String,
    wish: &'a Wish,
    form: Form,
    paper: Paper,
    marks: usize,
    end: usize,
}

fn letters(out: &mut String, text: &str) {
    let mut is_open = false;
    for c in text.chars() {
        let sign = match c {
            '\n' => "<w:br/>",
            '\t' => "<w:tab/>",
            '\u{ad}' => "<w:softHyphen/>",
            '\u{2011}' => "<w:noBreakHyphen/>",
            _ => "",
        };
        if sign.is_empty() != is_open {
            out.push_str(if is_open {
                "</w:t>"
            } else {
                "<w:t xml:space=\"preserve\">"
            });
            is_open = !is_open;
        }
        if sign.is_empty() {
            xml::put(out, c.encode_utf8(&mut [0; 4]));
        } else {
            out.push_str(sign);
        }
    }
    if is_open {
        out.push_str("</w:t>");
    }
}

fn runs(out: &mut String, runs: &[Run]) {
    for run in runs {
        out.push_str("<w:r>");
        let look = run.look;
        if look.is_bold || look.is_italic || look.is_small {
            out.push_str("<w:rPr>");
            for (is_on, mark) in [
                (look.is_bold, "<w:b/>"),
                (look.is_italic, "<w:i/>"),
                (look.is_small, "<w:smallCaps/>"),
            ] {
                out.push_str(if is_on { mark } else { "" });
            }
            out.push_str("</w:rPr>");
        }
        letters(out, &run.text);
        out.push_str("</w:r>");
    }
}

impl Page<'_> {
    fn open(&mut self, style: &str) {
        self.out
            .push_str(&format!("<w:p><w:pPr><w:pStyle w:val=\"{style}\"/>"));
        self.end = self.out.len();
        self.out.push_str("</w:pPr>");
    }

    fn put(&mut self, style: &str, all: &[Run]) {
        self.open(style);
        runs(&mut self.out, all);
        self.out.push_str("</w:p>\n");
    }

    fn line(&mut self, style: &str, text: &str) {
        if !text.is_empty() {
            self.put(style, &[plain(text)]);
        }
    }

    fn heading(&mut self, label: &str, title: &str) {
        let name = &format!("chapter{}", self.marks + 1);
        self.marks += 1;
        let id = self.marks;
        self.open("Heading1");
        self.out.push_str(&format!(
            "<w:bookmarkStart w:id=\"{id}\" w:name=\"{name}\"/>"
        ));
        let text = match (label.is_empty(), title.is_empty()) {
            (false, false) => format!("{label}\n{title}"),
            _ => format!("{label}{title}"),
        };
        if !text.is_empty() {
            runs(&mut self.out, &[plain(text)]);
        }
        self.out
            .push_str(&format!("<w:bookmarkEnd w:id=\"{id}\"/></w:p>\n"));
    }

    fn blocks(&mut self, blocks: &[Block], has_start: bool) {
        let mut is_first = true;
        for (at, block) in blocks.iter().enumerate() {
            match block {
                Block::Break => {
                    let mark = match (self.form, self.wish.mark) {
                        (Form::Submission(_), _) => "#",
                        (Form::Plain, Mark::Stars) => "* * *",
                        (Form::Plain, Mark::Ornament) => "\u{2766}",
                    };
                    self.line("SceneBreak", mark);
                }
                Block::Text(all) => {
                    let is_verse = text::is_verse(all);
                    let style = match (is_verse, is_first) {
                        (true, _) => "Verse",
                        (false, true) => "FirstParagraph",
                        (false, false) => "BodyText",
                    };
                    let is_plain = self.wish.start == Start::Plain || self.form != Form::Plain;
                    if at == 0 && has_start && !is_plain && !is_verse {
                        self.put(style, &text::opened(all));
                    } else {
                        self.put(style, all);
                    }
                }
            }
            is_first = match block {
                Block::Break => true,
                Block::Text(all) => text::is_verse(all),
            };
        }
    }

    fn front(&mut self, blocks: &[Block]) {
        for (at, block) in blocks.iter().enumerate() {
            let style = if at == 0 { "FrontStart" } else { "FrontMatter" };
            match block {
                Block::Break => self.line("SceneBreak", "* * *"),
                Block::Text(all) => self.put(style, all),
            }
        }
    }

    fn contents(&mut self, heading: &str, names: &[String]) {
        self.line("FrontHeading", heading);
        for (at, name) in names.iter().enumerate() {
            self.open("TOC1");
            if at == 0 {
                self.out.push_str(
                    "<w:r><w:fldChar w:fldCharType=\"begin\"/></w:r><w:r>\
                     <w:instrText xml:space=\"preserve\"> TOC \\n \\h \\z \\t \"heading 1,1\" \
                     </w:instrText></w:r><w:r><w:fldChar w:fldCharType=\"separate\"/></w:r>",
                );
            }
            self.out
                .push_str(&format!("<w:hyperlink w:anchor=\"chapter{}\">", at + 1));
            runs(&mut self.out, &[plain(name)]);
            self.out.push_str("</w:hyperlink>");
            if at + 1 == names.len() {
                self.out
                    .push_str("<w:r><w:fldChar w:fldCharType=\"end\"/></w:r>");
            }
            self.out.push_str("</w:p>\n");
        }
    }

    fn section(&self, place: Place) -> String {
        let (wide, high) = self.paper.inches();
        let twips = |inches: f32| (inches * 1440.0).round() as u32;
        let (wide, high) = (twips(wide), twips(high));
        let is_first = place == Place::FirstChapter;
        let refs = match self.form {
            _ if !is_first => "",
            Form::Plain => "<w:footerReference w:type=\"default\" r:id=\"rId4\"/>",
            Form::Submission(_) => "<w:headerReference w:type=\"default\" r:id=\"rId3\"/>",
        };
        let number = if is_first {
            "<w:pgNumType w:start=\"1\"/>"
        } else {
            ""
        };
        format!(
            "<w:sectPr>{refs}<w:type w:val=\"nextPage\"/><w:pgSz w:w=\"{wide}\" w:h=\"{high}\"/>\
             <w:pgMar w:top=\"1440\" w:right=\"1440\" w:bottom=\"1440\" w:left=\"1440\" \
             w:header=\"720\" w:footer=\"720\" w:gutter=\"0\"/>{number}</w:sectPr>"
        )
    }

    fn end_section(&mut self, place: Place) {
        if self.end == 0 {
            self.put("FrontMatter", &[]);
        }
        let section = self.section(place);
        self.out.insert_str(self.end, &section);
    }
}

pub fn write(book: &Manuscript, wish: &Wish, form: Form, paper: Paper) -> std::io::Result<Vec<u8>> {
    let front = &book.front;
    let own = words::of(&front.language);
    let mut page = Page {
        out: String::new(),
        wish,
        form,
        paper,
        marks: 0,
        end: 0,
    };
    let labels = book
        .chapters
        .iter()
        .map(|one| words::label(one.number, wish.numbers, &front.language));
    let labels: Vec<String> = labels.collect();
    let is_plain = form == Form::Plain;
    if !is_plain {
        for line in wish.contact.lines() {
            page.put("Contact", &[plain(line.trim())]);
        }
    }
    page.line("Title", &front.title);
    page.line("Subtitle", &front.subtitle);
    if is_plain {
        page.line("Author", &front.author);
        page.line("Author", &front.series);
        page.line("Author", &front.publisher);
        page.front(&front.copyright);
        page.front(&front.dedication);
        page.front(&front.epigraph);
        if wish.has_contents && !labels.is_empty() {
            let sheets = book.chapters.iter().zip(&labels);
            let names = sheets.map(|(sheet, label)| words::name(label, &sheet.title));
            page.contents(own.contents, &names.collect::<Vec<_>>());
        }
    } else {
        page.line("Author", &byline(&front.author, &front.language));
        page.line("Author", &words::count(count_words(book), &front.language));
    }
    page.end_section(Place::Front);
    let place = |at: usize| {
        if at == 0 {
            Place::FirstChapter
        } else {
            Place::Chapter
        }
    };
    let has_about = is_plain && !front.about.is_empty();
    for (at, (sheet, label)) in book.chapters.iter().zip(&labels).enumerate() {
        page.heading(label, &sheet.title);
        page.blocks(&sheet.blocks, true);
        if at + 1 != book.chapters.len() || has_about {
            page.end_section(place(at));
        }
    }
    if has_about {
        page.heading("", own.about);
        page.blocks(&front.about, false);
    }
    let count = book.chapters.len() + usize::from(has_about);
    let section = page.section(place(count.saturating_sub(1)));
    let body = page.out;
    let document = format!(
        "{START}<w:document xmlns:w=\"{MAIN}\" xmlns:r=\"{LINKS}\"><w:body>\n{body}{section}\
         </w:body></w:document>\n"
    );
    let head = running(&front.title, &front.author);
    let head = if head.is_empty() {
        head
    } else {
        format!("{head} / ")
    };
    let mut pack = Pack::new("")?;
    pack.add("[Content_Types].xml", &parts::types())?;
    pack.add("_rels/.rels", &parts::links())?;
    pack.add("docProps/core.xml", &parts::core(front))?;
    pack.add("word/_rels/document.xml.rels", &parts::document_links())?;
    pack.add("word/document.xml", &document)?;
    pack.add("word/styles.xml", &styles::write(form, &front.language))?;
    pack.add("word/settings.xml", &parts::settings())?;
    pack.add("word/header1.xml", &parts::head(&head))?;
    pack.add("word/footer1.xml", &parts::foot())?;
    pack.end()
}
