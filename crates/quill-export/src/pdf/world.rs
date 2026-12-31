use super::fonts::Fonts;
use crate::work::Work;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use typst::diag::{FileError, FileResult};
use typst::foundations::{Bytes, Datetime, Duration};
use typst::syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;
use typst::{Library, LibraryExt, World};

pub type Files<'a> = Vec<(&'a str, Bytes)>;

pub struct Press {
    library: LazyHash<Library>,
    book: LazyHash<FontBook>,
    fonts: Vec<Font>,
    main: Source,
    files: Vec<(FileId, Bytes)>,
    work: Work,
    asked: AtomicUsize,
    span: Span,
}

struct Stopped;

#[derive(Clone, Copy)]
pub struct Span {
    pub from: f32,
    pub to: f32,
    pub steps: usize,
}

fn named(name: &str) -> Option<FileId> {
    let path = VirtualPath::new(name).ok()?;
    Some(RootedPath::new(VirtualRoot::Project, path).intern())
}

fn leave() -> ! {
    std::panic::resume_unwind(Box::new(Stopped))
}

fn unknown(id: FileId) -> FileError {
    FileError::NotFound(PathBuf::from(id.get().vpath().get_without_slash()))
}

impl Press {
    pub fn new(fonts: &Fonts, main: &str, files: Files, work: &Work, span: Span) -> Option<Self> {
        let files = files
            .into_iter()
            .map(|(name, data)| Some((named(name)?, data)));
        Some(Self {
            library: LazyHash::new(Library::default()),
            book: LazyHash::new(FontBook::from_fonts(&fonts.all)),
            fonts: fonts.all.clone(),
            main: Source::new(named("main.typ")?, main.to_owned()),
            files: files.collect::<Option<_>>()?,
            work: work.clone(),
            asked: AtomicUsize::new(0),
            span,
        })
    }

    fn leave_if_stopped(&self) {
        if self.work.is_stopped() {
            leave();
        }
    }
}

impl World for Press {
    fn library(&self) -> &LazyHash<Library> {
        self.leave_if_stopped();
        &self.library
    }

    fn book(&self) -> &LazyHash<FontBook> {
        self.leave_if_stopped();
        &self.book
    }

    fn main(&self) -> FileId {
        self.main.id()
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.main.id() {
            Ok(self.main.clone())
        } else {
            Err(unknown(id))
        }
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        let found = self.files.iter().find(|(own, _)| *own == id);
        found
            .map(|(_, data)| data.clone())
            .ok_or_else(|| unknown(id))
    }

    fn font(&self, at: usize) -> Option<Font> {
        let Span { from, to, steps } = self.span;
        let asked = self.asked.fetch_add(1, Ordering::Relaxed) as f32;
        let part = (asked / steps.max(1) as f32).min(1.0);
        if self.work.reach(from + (to - from) * part).is_err() {
            leave();
        }
        self.fonts.get(at).cloned()
    }

    fn today(&self, _: Option<Duration>) -> Option<Datetime> {
        None
    }
}
