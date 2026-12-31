use crate::book::Manuscript;
use crate::cover::Cover;
use crate::docx::Form;
use crate::note::Note;
use crate::pdf::{self, Pages};
use crate::text;
use crate::wish::{Format, Wish};
use crate::work::{Fault, Work};
use crate::{docx, epub, html, markdown, odt, plain};
use std::ffi::OsString;
use std::fs::File;
use std::io::Write;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

const STACK: usize = 32 << 20;
const MADE: f32 = 0.95;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Done {
    pub path: PathBuf,
    pub pages: Option<usize>,
    pub notes: Vec<Note>,
}

struct Made {
    data: Vec<u8>,
    pages: Option<usize>,
    notes: Vec<Note>,
}

pub fn cover(book: &Manuscript, notes: &mut Vec<Note>) -> Result<Option<Cover>, Fault> {
    let cover = book.front.cover.as_deref().map(Cover::read).transpose()?;
    if let Some(cover) = cover.as_ref().filter(|cover| cover.is_small()) {
        notes.push(Note::SmallCover(cover.wide, cover.high));
    }
    Ok(cover)
}

fn paged(pages: Pages, notes: &mut Vec<Note>) -> (Vec<u8>, Option<usize>) {
    if !pages.missing.is_empty() {
        notes.push(Note::Missing(pages.missing));
    }
    (pages.data, Some(pages.count))
}

fn made(book: &Manuscript, wish: &Wish, path: &Path, work: &Work) -> Result<Made, Fault> {
    let mut notes = Vec::new();
    let simple =
        |data: std::io::Result<Vec<u8>>| data.map(|data| (data, None)).map_err(Fault::file(path));
    let (data, pages) = match wish.format {
        Format::Epub => {
            let cover = cover(book, &mut notes)?;
            simple(epub::write(book, wish, cover.as_ref()))?
        }
        Format::Html => {
            let cover = cover(book, &mut notes)?;
            (html::write(book, wish, cover.as_ref()).into_bytes(), None)
        }
        Format::Markdown => (markdown::write(book, wish).into_bytes(), None),
        Format::Text => (plain::write(book, wish).into_bytes(), None),
        Format::Word(paper) => simple(docx::write(book, wish, Form::Plain, paper))?,
        Format::WordSubmission { script, paper } => {
            simple(docx::write(book, wish, Form::Submission(script), paper))?
        }
        Format::OpenDocument(paper) => simple(odt::write(book, wish, paper))?,
        Format::Print {
            trim,
            face,
            is_right,
        } => {
            let pages = pdf::print(book, wish, (trim, face, is_right), work)?;
            match pages.count {
                count @ ..pdf::FEWEST => notes.push(Note::FewPages(count)),
                count if count > pdf::MOST => notes.push(Note::ManyPages(count)),
                _ => {}
            }
            paged(pages, &mut notes)
        }
        Format::Screen { face } => {
            let cover = cover(book, &mut notes)?;
            paged(
                pdf::screen(book, wish, (face, cover.as_ref()), work)?,
                &mut notes,
            )
        }
        Format::Submission { script, paper } => paged(
            pdf::submission(book, wish, (script, paper), work)?,
            &mut notes,
        ),
    };
    Ok(Made { data, pages, notes })
}

fn beside(path: &Path) -> PathBuf {
    let mut name = OsString::from(".");
    name.push(path.file_name().unwrap_or_default());
    name.push(format!(".{}.part", std::process::id()));
    path.with_file_name(name)
}

fn save(path: &Path, data: &[u8]) -> std::io::Result<()> {
    let part = beside(path);
    let written = File::create(&part).and_then(|mut file| {
        file.write_all(data)?;
        file.sync_all()?;
        std::fs::rename(&part, path)
    });
    if written.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    written
}

pub fn export(book: &Manuscript, wish: &Wish, path: &Path, work: &Work) -> Result<Done, Fault> {
    let book = text::prepared(book);
    work.reach(0.01)?;
    let Made { data, pages, notes } = made(&book, wish, path, work)?;
    work.reach(MADE)?;
    save(path, &data).map_err(Fault::file(path))?;
    let _ = work.reach(1.0);
    Ok(Done {
        path: path.to_owned(),
        pages,
        notes,
    })
}

pub fn start(
    book: Manuscript,
    wish: Wish,
    path: PathBuf,
    on_end: impl FnOnce(Result<Done, Fault>) + Send + 'static,
) -> Work {
    let work = Work::default();
    let on_end = Arc::new(Mutex::new(Some(on_end)));
    let end = {
        let on_end = Arc::clone(&on_end);
        move |done| {
            let on_end = on_end.lock().unwrap_or_else(PoisonError::into_inner).take();
            if let Some(on_end) = on_end {
                on_end(done);
            }
        }
    };
    let own = work.clone();
    let place = path.clone();
    let job = std::thread::Builder::new()
        .name("export".to_owned())
        .stack_size(STACK);
    let job = job.spawn({
        let end = end.clone();
        move || {
            let done = catch_unwind(AssertUnwindSafe(|| export(&book, &wish, &path, &own)));
            let broken = || {
                Err(Fault::Layout(
                    "the program found an error in itself".to_owned(),
                ))
            };
            end(done.unwrap_or_else(|_| broken()));
        }
    });
    if let Err(fault) = job {
        end(Err(Fault::File(place, fault)));
    }
    work
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::book::{Sheet, paragraph};
    use crate::wish::{Face, Paper, Script, Trim};
    use std::sync::mpsc;
    use std::time::Duration;

    fn novel(count: usize) -> Manuscript {
        let text = "The tide went out over the flats, and Mara counted the boats. ";
        let sheet = |at: usize| Sheet {
            title: format!("Part {at}"),
            blocks: vec![paragraph(text.repeat(6)); 20],
            ..Sheet::default()
        };
        Manuscript {
            chapters: (0..count).map(sheet).collect(),
            ..Manuscript::default()
        }
    }

    fn formats() -> [Format; 10] {
        let (script, paper) = (Script::Times, Paper::A4);
        [
            Format::Epub,
            Format::Print {
                trim: Trim::Digest,
                face: Face::Garamond,
                is_right: true,
            },
            Format::Screen { face: Face::Source },
            Format::Submission { script, paper },
            Format::Word(paper),
            Format::WordSubmission { script, paper },
            Format::OpenDocument(paper),
            Format::Html,
            Format::Markdown,
            Format::Text,
        ]
    }

    fn files(folder: &Path) -> Vec<String> {
        let all = std::fs::read_dir(folder).expect("a folder");
        let names = all.filter_map(|one| one.ok()?.file_name().into_string().ok());
        let mut names: Vec<_> = names.collect();
        names.sort();
        names
    }

    #[test]
    fn every_format_becomes_one_file_and_nothing_else() {
        let folder = tempfile::tempdir().expect("a folder");
        for (at, format) in formats().into_iter().enumerate() {
            let path = folder.path().join(format!("{at}.{}", format.ending()));
            let (send, receive) = mpsc::channel();
            let on_end = move |done| send.send(done).expect("a listener");
            let work = start(novel(3), Wish::new(format), path.clone(), on_end);
            let done = receive
                .recv_timeout(Duration::from_secs(60))
                .expect("an end");
            let done = done.expect("a file");
            assert_eq!(done.path, path);
            assert_eq!(done.pages.is_some(), format.ending() == "pdf");
            assert_eq!(work.part(), 1.0);
        }
        assert_eq!(files(folder.path()).len(), 10);
        assert!(
            files(folder.path())
                .iter()
                .all(|name| !name.contains("part"))
        );
    }

    #[test]
    fn a_stopped_export_leaves_the_old_file() {
        let folder = tempfile::tempdir().expect("a folder");
        let path = folder.path().join("book.pdf");
        std::fs::write(&path, "old").expect("a file");
        let (send, receive) = mpsc::channel();
        let on_end = move |done| send.send(done).expect("a listener");
        let work = start(novel(120), Wish::new(formats()[1]), path.clone(), on_end);
        work.stop();
        let done = receive
            .recv_timeout(Duration::from_secs(60))
            .expect("an end");
        assert!(matches!(done, Err(Fault::Stopped)));
        assert_eq!(files(folder.path()), ["book.pdf"]);
        assert_eq!(std::fs::read(&path).expect("the file"), b"old");
    }

    #[test]
    fn a_missing_folder_and_a_broken_cover_are_told() {
        let folder = tempfile::tempdir().expect("a folder");
        let work = Work::default();
        let wish = Wish::new(Format::Epub);
        let nowhere = folder.path().join("no/book.epub");
        let done = export(&novel(1), &wish, &nowhere, &work);
        assert!(matches!(done, Err(Fault::File(..))));
        let cover = folder.path().join("cover.png");
        std::fs::write(&cover, "no picture").expect("a file");
        let mut book = novel(1);
        book.front.cover = Some(cover.clone());
        let done = export(&book, &wish, &folder.path().join("book.epub"), &work);
        assert!(matches!(done, Err(Fault::Cover(path)) if path == cover));
        std::fs::write(&cover, crate::cover::tests::DOT).expect("a file");
        let done = export(&book, &wish, &folder.path().join("book.epub"), &work);
        let done = done.expect("a file");
        assert_eq!(done.notes, [Note::SmallCover(1, 1)]);
    }

    #[test]
    fn a_thin_paperback_is_told() {
        let folder = tempfile::tempdir().expect("a folder");
        let path = folder.path().join("book.pdf");
        let done = export(&novel(1), &Wish::new(formats()[1]), &path, &Work::default());
        let notes = done.expect("a file").notes;
        assert!(
            matches!(notes[..], [Note::FewPages(count)] if count < 24),
            "{notes:?}"
        );
    }
}
