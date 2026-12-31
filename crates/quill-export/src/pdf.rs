mod data;
mod fonts;
mod paper;
#[cfg(test)]
pub mod tests;
mod world;

use crate::book::{Manuscript, count_words};
use crate::cover::Cover;
use crate::wish::{Face, Mark, Paper, Script, Start, Trim, Wish};
use crate::words;
use crate::work::{Fault, Work};
use fonts::Fonts;
pub use paper::{FEWEST, MOST};
use paper::{Page, guess};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use typst::diag::SourceDiagnostic;
use typst::foundations::{Bytes, Smart};
use typst::text::Font;
use typst_layout::PagedDocument;
use typst_pdf::PdfOptions;
use world::{Files, Press, Span};

const PRINT: &str = include_str!("pdf/print.typ");
const SUBMISSION: &str = include_str!("pdf/submission.typ");
const STARS: &str = "*\u{2003}*\u{2003}*";
const ORNAMENT: &str = "\u{2766}";
const READY: f32 = 0.05;
const LAID: f32 = 0.85;
const WRITTEN: f32 = 0.95;

pub struct Pages {
    pub data: Vec<u8>,
    pub count: usize,
    pub missing: BTreeSet<char>,
}

pub struct Laid {
    pub document: PagedDocument,
    pub missing: BTreeSet<char>,
}

#[derive(Clone, Copy)]
struct Job<'a> {
    book: &'a Manuscript,
    wish: &'a Wish,
    work: &'a Work,
}

fn fault(found: &[SourceDiagnostic]) -> Fault {
    let first = found.first().map(|one| one.message.to_string());
    Fault::Layout(first.unwrap_or_default())
}

fn bytes(value: &Value) -> Bytes {
    Bytes::from_string(value.to_string())
}

fn clear() {
    comemo::evict(0);
}

pub fn running(title: &str, author: &str) -> String {
    let name = author.split_whitespace().next_back().unwrap_or_default();
    let mut short = String::new();
    for word in title.split_whitespace() {
        if !short.is_empty() && short.chars().count() + word.chars().count() > 24 {
            break;
        }
        if !short.is_empty() {
            short.push(' ');
        }
        short.push_str(word);
    }
    let parts = [name, short.as_str()]
        .into_iter()
        .filter(|part| !part.is_empty());
    parts.collect::<Vec<_>>().join(" / ")
}

pub fn byline(author: &str, language: &str) -> String {
    let by = words::of(language).by;
    match (author.is_empty(), by.is_empty()) {
        (true, _) => String::new(),
        (false, true) => author.to_owned(),
        (false, false) => format!("{by} {author}"),
    }
}

impl Job<'_> {
    fn lay(
        &self,
        main: &str,
        fonts: &Fonts,
        files: Files,
        to: f32,
    ) -> Result<PagedDocument, Fault> {
        let from = self.work.part().max(READY);
        let steps = count_words(self.book) * 3 / 4;
        let press = Press::new(fonts, main, files, self.work, Span { from, to, steps });
        let press = press.ok_or_else(|| Fault::Layout("the template is broken".to_owned()))?;
        let done = catch_unwind(AssertUnwindSafe(|| typst::compile::<PagedDocument>(&press)));
        self.work.reach(to)?;
        let done = done.unwrap_or_else(|broken| resume_unwind(broken));
        done.output.map_err(|found| fault(&found))
    }

    fn write(
        &self,
        document: &PagedDocument,
        fonts: Fonts,
        is_tagged: bool,
    ) -> Result<Pages, Fault> {
        let options = PdfOptions {
            creator: Smart::Custom(Some("zestquill".to_owned())),
            tagged: is_tagged,
            ..PdfOptions::default()
        };
        let data = typst_pdf::pdf(document, &options);
        self.work.reach(WRITTEN)?;
        Ok(Pages {
            data: data.map_err(|found| fault(&found))?,
            count: document.pages().len(),
            missing: fonts.missing,
        })
    }

    fn look(&self, page: &Page, fonts: &Fonts) -> Value {
        let front = &self.book.front;
        let own = words::of(&front.language);
        let tag = words::tag(&front.language);
        json!({
            "size": page.size,
            "line": page.line,
            "lines": page.lines,
            "page": [page.wide, page.high],
            "inside": page.inside,
            "outside": page.outside,
            "top": page.top,
            "bottom": page.bottom,
            "width": page.width(),
            "indent": page.size * 1.4,
            "is-mirrored": false,
            "is-right": false,
            "sink": page.sink(),
            "mark": if self.wish.mark == Mark::Stars { STARS } else { ORNAMENT },
            "mark-drop": if self.wish.mark == Mark::Stars { 0.24 } else { 0.0 },
            "fonts": fonts.families(),
            "lang": words::short(&tag),
            "region": words::region(&tag),
            "left-head": front.author,
            "right-head": front.title,
            "contents": self.wish.has_contents.then_some(own.contents),
            "about": own.about,
            "cover": Value::Null,
        })
    }

    fn fonts(&self, own: &[Font], more: &str) -> Fonts {
        let mark = if self.wish.mark == Mark::Stars {
            STARS
        } else {
            ORNAMENT
        };
        let letters = data::letters(self.book).chain(mark.chars());
        Fonts::of(own, letters.chain(more.chars()))
    }

    fn print(
        &self,
        trim: Trim,
        face: Face,
        is_right: bool,
    ) -> Result<(PagedDocument, Fonts), Fault> {
        let fonts = self.fonts(fonts::face(face), "");
        self.work.reach(READY)?;
        let told = bytes(&data::book(self.book, self.wish));
        let rough = Page::print(trim, face, 200);
        let mut page = Page::print(trim, face, guess(count_words(self.book), &rough));
        let lay = |page: &Page, to: f32| {
            let mut look = self.look(page, &fonts);
            look["is-mirrored"] = json!(true);
            look["is-right"] = json!(is_right);
            let files = vec![("book.json", told.clone()), ("look.json", bytes(&look))];
            self.lay(PRINT, &fonts, files, to)
        };
        let mut document = lay(&page, 0.6)?;
        let real = Page::print(trim, face, document.pages().len());
        if real != page {
            page = real;
            document = lay(&page, 0.75)?;
        }
        let real = Page::print(trim, face, document.pages().len());
        if real.inside > page.inside {
            document = lay(&real, LAID)?;
        }
        Ok((document, fonts))
    }

    fn screen(&self, face: Face, cover: Option<&Cover>) -> Result<(PagedDocument, Fonts), Fault> {
        let fonts = self.fonts(fonts::face(face), "");
        self.work.reach(READY)?;
        let mut look = self.look(&Page::screen(face), &fonts);
        let mut files = vec![("book.json", bytes(&data::book(self.book, self.wish)))];
        if let Some(cover) = cover {
            look["cover"] = json!(cover.kind.file());
            files.push((cover.kind.file(), Bytes::new(cover.data.clone())));
        }
        files.push(("look.json", bytes(&look)));
        let document = self.lay(PRINT, &fonts, files, LAID)?;
        Ok((document, fonts))
    }

    fn submission(&self, script: Script, paper: Paper) -> Result<(PagedDocument, Fonts), Fault> {
        let front = &self.book.front;
        let contact: Vec<&str> = self.wish.contact.lines().map(str::trim).collect();
        let running = running(&front.title, &front.author);
        let count = words::count(count_words(self.book), &front.language);
        let byline = byline(&front.author, &front.language);
        let more = [&count, &byline, &self.wish.contact, "#/"];
        let fonts = self.fonts(fonts::script(script), &more.concat());
        self.work.reach(READY)?;
        let tag = words::tag(&front.language);
        let (wide, high) = paper.inches();
        let look = json!({
            "size": 12,
            "line": 24,
            "page": [wide * paper::POINTS, high * paper::POINTS],
            "fonts": fonts.families(),
            "lang": words::short(&tag),
            "region": words::region(&tag),
            "contact": contact,
            "byline": byline,
            "count": count,
            "running": if running.is_empty() { running } else { format!("{running} / ") },
        });
        let wish = Wish {
            start: Start::Plain,
            ..self.wish.clone()
        };
        let told = data::book(self.book, &wish);
        let files = vec![("book.json", bytes(&told)), ("look.json", bytes(&look))];
        let document = self.lay(SUBMISSION, &fonts, files, LAID)?;
        Ok((document, fonts))
    }
}

pub fn print(
    book: &Manuscript,
    wish: &Wish,
    (trim, face, is_right): (Trim, Face, bool),
    work: &Work,
) -> Result<Pages, Fault> {
    let job = Job { book, wish, work };
    let done = job.print(trim, face, is_right);
    let done = done.and_then(|(document, fonts)| job.write(&document, fonts, false));
    clear();
    done
}

pub fn screen(
    book: &Manuscript,
    wish: &Wish,
    (face, cover): (Face, Option<&Cover>),
    work: &Work,
) -> Result<Pages, Fault> {
    let job = Job { book, wish, work };
    let done = job.screen(face, cover);
    let done = done.and_then(|(document, fonts)| job.write(&document, fonts, true));
    clear();
    done
}

pub fn submission(
    book: &Manuscript,
    wish: &Wish,
    (script, paper): (Script, Paper),
    work: &Work,
) -> Result<Pages, Fault> {
    let job = Job { book, wish, work };
    let done = job.submission(script, paper);
    let done = done.and_then(|(document, fonts)| job.write(&document, fonts, false));
    clear();
    done
}

fn laid(done: Result<(PagedDocument, Fonts), Fault>) -> Result<Laid, Fault> {
    clear();
    done.map(|(document, fonts)| Laid {
        document,
        missing: fonts.missing,
    })
}

pub fn lay_print(
    book: &Manuscript,
    wish: &Wish,
    (trim, face, is_right): (Trim, Face, bool),
    work: &Work,
) -> Result<Laid, Fault> {
    laid(Job { book, wish, work }.print(trim, face, is_right))
}

pub fn lay_screen(
    book: &Manuscript,
    wish: &Wish,
    (face, cover): (Face, Option<&Cover>),
    work: &Work,
) -> Result<Laid, Fault> {
    laid(Job { book, wish, work }.screen(face, cover))
}

pub fn lay_submission(
    book: &Manuscript,
    wish: &Wish,
    (script, paper): (Script, Paper),
    work: &Work,
) -> Result<Laid, Fault> {
    laid(Job { book, wish, work }.submission(script, paper))
}
