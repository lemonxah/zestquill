use crate::book::Manuscript;
use crate::note::Note;
use crate::out::cover;
use crate::pdf::{self, Laid};
use crate::text;
use crate::wish::{Face, Format, Wish};
use crate::work::{Fault, Work};
use crate::{markdown, plain};
use std::panic::{AssertUnwindSafe, catch_unwind};
use typst::utils::Scalar;
use typst_layout::PagedDocument;
use typst_render::{RenderOptions, render};

const MOST_WIDE: u32 = 4000;
const MOST_HIGH: u32 = 12_000;
const LEAST_WIDE: u32 = 40;
const MOST_TEXT: usize = 12_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    pub wide: u32,
    pub high: u32,
    pub data: Vec<u8>,
}

pub struct Pages {
    document: PagedDocument,
    pub notes: Vec<Note>,
    pub is_exact: bool,
}

#[derive(Debug)]
pub enum Sample {
    Pages(Pages),
    Text(String),
}

impl std::fmt::Debug for Pages {
    fn fmt(&self, form: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(form, "Pages({})", self.count())
    }
}

impl Pages {
    pub fn count(&self) -> usize {
        self.document.pages().len()
    }

    pub fn shape(&self) -> f32 {
        let size = self.document.pages().first().map(|page| page.frame.size());
        size.map_or(1.5, |size| (size.y.to_pt() / size.x.to_pt()) as f32)
    }

    pub fn picture(&self, page: usize, (wide, high): (u32, u32)) -> Option<Picture> {
        let page = self.document.pages().get(page)?;
        let (wide, high) = (wide.clamp(LEAST_WIDE, MOST_WIDE), high.clamp(1, MOST_HIGH));
        let options = RenderOptions {
            pixel_per_pt: Scalar::new(f64::from(wide) / page.frame.size().x.to_pt()),
            ..RenderOptions::default()
        };
        let made = catch_unwind(AssertUnwindSafe(|| render(page, &options))).ok()?;
        let wide = made.width();
        let mut data = made.take();
        data.resize(wide as usize * high as usize * 4, 255);
        Some(Picture { wide, high, data })
    }
}

fn first_lines(mut text: String) -> String {
    if text.len() > MOST_TEXT {
        let end = (0..=MOST_TEXT).rev().find(|at| text.is_char_boundary(*at));
        text.truncate(end.unwrap_or(0));
        text.push_str("\n\u{2026}");
    }
    text
}

fn sample(book: &Manuscript, wish: &Wish, work: &Work) -> Result<Sample, Fault> {
    let book = text::prepared(book);
    let mut notes = Vec::new();
    let mut screen = |face: Face| {
        let cover = cover(&book, &mut notes)?;
        pdf::lay_screen(&book, wish, (face, cover.as_ref()), work)
    };
    let laid: Laid = match wish.format {
        Format::Markdown => return Ok(Sample::Text(first_lines(markdown::write(&book, wish)))),
        Format::Text => return Ok(Sample::Text(first_lines(plain::write(&book, wish)))),
        Format::Print {
            trim,
            face,
            is_right,
        } => pdf::lay_print(&book, wish, (trim, face, is_right), work)?,
        Format::Submission { script, paper } | Format::WordSubmission { script, paper } => {
            pdf::lay_submission(&book, wish, (script, paper), work)?
        }
        Format::Screen { face } => screen(face)?,
        Format::Epub | Format::Html | Format::Word(_) | Format::OpenDocument(_) => {
            screen(Face::Libertinus)?
        }
    };
    if !laid.missing.is_empty() {
        notes.push(Note::Missing(laid.missing));
    }
    let is_exact = matches!(
        wish.format,
        Format::Print { .. } | Format::Screen { .. } | Format::Submission { .. }
    );
    Ok(Sample::Pages(Pages {
        document: laid.document,
        notes,
        is_exact,
    }))
}

pub fn preview(book: &Manuscript, wish: &Wish, work: &Work) -> Result<Sample, Fault> {
    let made = catch_unwind(AssertUnwindSafe(|| sample(book, wish, work)));
    made.unwrap_or_else(|_| Err(Fault::Layout("the program found an error in itself".into())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::book::{Sheet, paragraph};
    use crate::wish::{Paper, Script, Trim};

    fn book() -> Manuscript {
        let mut book = Manuscript::default();
        book.front.title = "The Post".into();
        book.chapters = vec![Sheet {
            title: "The Inn".into(),
            number: Some(1),
            blocks: vec![paragraph("The rain had not stopped. ".repeat(40)); 6],
            ..Sheet::default()
        }];
        book
    }

    fn pages(format: Format) -> Pages {
        match preview(&book(), &Wish::new(format), &Work::default()) {
            Ok(Sample::Pages(pages)) => pages,
            Ok(Sample::Text(text)) => panic!("{text}"),
            Err(fault) => panic!("{fault}"),
        }
    }

    #[test]
    fn pages_become_pictures_of_the_wanted_width() {
        let format = Format::Print {
            trim: Trim::Trade,
            face: Face::Garamond,
            is_right: true,
        };
        let pages = pages(format);
        assert!(pages.is_exact && pages.count() > 2);
        assert!((pages.shape() - 1.5).abs() < 0.01);
        let last = pages.count() - 1;
        let picture = pages.picture(last, (300, 452)).expect("a picture");
        assert_eq!((picture.wide, picture.high), (300, 452));
        assert_eq!(picture.data.len(), 300 * 452 * 4);
        let is_dark = |own: &[u8]| own[0] < 100 && own[3] == 255;
        let dark = picture.data.chunks(4).filter(|own| is_dark(own));
        assert!(dark.count() > 200);
        assert!(pages.picture(last + 1, (300, 450)).is_none());
    }

    #[test]
    fn every_format_has_a_preview() {
        let (script, paper) = (Script::Times, Paper::A4);
        assert!(!pages(Format::Epub).is_exact);
        assert!(!pages(Format::WordSubmission { script, paper }).is_exact);
        assert!(pages(Format::Submission { script, paper }).is_exact);
        for format in [Format::Markdown, Format::Text] {
            let made = preview(&book(), &Wish::new(format), &Work::default());
            let Ok(Sample::Text(text)) = made else {
                panic!("no text");
            };
            assert!(text.contains("The rain had not stopped."));
        }
        let work = Work::default();
        work.stop();
        let made = preview(&book(), &Wish::new(Format::Epub), &work);
        assert!(matches!(made, Err(Fault::Stopped)));
    }
}
