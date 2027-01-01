use super::disk::{self, Stamp, is_as_known, make_folder, stamp, write_whole};
use super::lay::render;
use super::plan;
use super::read::{Damage, built, read_folder};
use super::zips::{self, Version, stamped};
use super::{ENDING, FOLDERS, Files, Trouble, slug};
use crate::book::Book;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

const EVERY: Duration = Duration::from_secs(600);
const DAY: &str = "%Y-%m-%d";
const SECOND: &str = "%Y-%m-%d %H-%M-%S";

#[derive(Debug)]
pub struct Store {
    pub folder: PathBuf,
    name: String,
    known: BTreeMap<String, Stamp>,
    broken: BTreeSet<String>,
    asked: BTreeSet<String>,
    kept: Option<(Instant, String)>,
    _lock: File,
}

#[derive(Debug)]
pub struct Opened {
    pub store: Store,
    pub book: Book,
    pub damages: Vec<Damage>,
    pub changed: Vec<(u32, String)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outside {
    pub path: String,
    pub bytes: Vec<u8>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Saved {
    pub count: usize,
    pub outside: Vec<Outside>,
}

pub fn folder_for(home: &Path, title: &str) -> PathBuf {
    let title: String = title
        .chars()
        .map(|letter| match letter {
            '/' | '\\' | '\0'..='\u{1f}' | ':' => ' ',
            letter => letter,
        })
        .collect();
    let title = crate::words::short(title.trim().trim_start_matches('.'), 80);
    let title = if title.is_empty() {
        "New book".to_owned()
    } else {
        title
    };
    let mut path = home.join(&title);
    let mut count = 2;
    while path.exists() {
        path = home.join(format!("{title} {count}"));
        count += 1;
    }
    path
}

impl Store {
    fn new(folder: &Path, name: &str, lock: File) -> Self {
        Self {
            folder: folder.to_owned(),
            name: name.to_owned(),
            known: BTreeMap::new(),
            broken: BTreeSet::new(),
            asked: BTreeSet::new(),
            kept: None,
            _lock: lock,
        }
    }

    pub fn create(folder: &Path, book: &Book) -> Result<Self, Trouble> {
        make_folder(folder)?;
        for own in FOLDERS {
            make_folder(&folder.join(own))?;
        }
        let title = folder.file_name().unwrap_or_default().to_string_lossy();
        let title = if title.is_empty() {
            slug(&book.title).into()
        } else {
            title
        };
        let lock = disk::lock(&folder.join("cache"))?;
        let mut store = Self::new(folder, &format!("{title}.{ENDING}"), lock);
        store.save(book)?;
        Ok(store)
    }

    pub fn open(path: &Path) -> Result<Opened, Trouble> {
        let folder = if path.is_dir() {
            path
        } else {
            path.parent().unwrap_or(path)
        };
        if !path.exists() || !folder.is_dir() {
            return Err(Trouble::Missing(path.to_owned()));
        }
        read_folder(folder)?;
        let lock = disk::lock(&folder.join("cache"))?;
        plan::finish(folder)?;
        let (files, built, name) = read_folder(folder)?;
        let title = folder.file_name().unwrap_or_default().to_string_lossy();
        let name = name.unwrap_or_else(|| format!("{title}.{ENDING}"));
        let mut store = Self::new(folder, &name, lock);
        let own = render(&built.book, &name);
        let hurt = built.damages.iter().filter(|damage| !damage.is_kept);
        let hurt = hurt.map(|damage| damage.path.clone());
        store.broken = hurt.filter(|path| folder.join(path).exists()).collect();
        let known = |path: &String| own.contains_key(path) || plan::is_own(path);
        for (path, bytes) in files.iter().filter(|(path, _)| known(path)) {
            let stamp = stamp(&folder.join(path), bytes);
            if let Some(stamp) = stamp.filter(|_| !store.broken.contains(path)) {
                store.known.insert(path.clone(), stamp);
            }
        }
        store.keep_last_day(&files);
        Ok(Opened {
            store,
            book: built.book,
            damages: built.damages,
            changed: built.changed,
        })
    }

    fn keep_last_day(&mut self, files: &Files) {
        let times = self.known.values().map(|stamp| stamp.time);
        let Some(last) = times.max() else {
            return;
        };
        let name = stamped(last, DAY);
        let newest = zips::versions(&self.folder)
            .into_iter()
            .find(|own| own.is_day);
        let known = newest.and_then(|own| std::fs::metadata(own.path).ok()?.modified().ok());
        if known.is_none_or(|known| known < last) {
            let _ = self.write_zip(&name, files);
        }
    }

    fn write_zip(&self, name: &str, files: &Files) -> Result<(), Trouble> {
        let rows = files
            .iter()
            .map(|(path, bytes)| (path.as_str(), bytes.as_slice()));
        let path = self.folder.join("versions").join(format!("{name}.zip"));
        write_whole(&path, &zips::zipped(rows)?)?;
        zips::prune(&self.folder);
        Ok(())
    }

    fn put(&mut self, path: &str, bytes: &[u8], saved: &mut Saved) -> Result<(), Trouble> {
        let known = self.known.get(path).copied();
        if known.is_some_and(|known| known.sum == disk::sum(bytes)) {
            return Ok(());
        }
        let whole = self.folder.join(path);
        if self.asked.contains(path) {
            return Ok(());
        }
        if self.broken.remove(path) {
            let time = stamped(SystemTime::now(), "%H%M%S");
            let _ = std::fs::rename(
                &whole,
                whole.with_added_extension(format!("damaged-{time}")),
            );
        }
        let is_ours = match known {
            Some(known) => is_as_known(&whole, &known) || !whole.exists(),
            None => !whole.exists(),
        };
        if !is_ours {
            let theirs = disk::read(&whole).unwrap_or_default();
            if theirs != bytes {
                self.asked.insert(path.to_owned());
                saved.outside.push(Outside {
                    path: path.to_owned(),
                    bytes: theirs,
                });
                return Ok(());
            }
        }
        write_whole(&whole, bytes)?;
        saved.count += 1;
        if let Some(stamp) = stamp(&whole, bytes) {
            self.known.insert(path.to_owned(), stamp);
        }
        Ok(())
    }

    fn is_wide(&self, files: &Files) -> bool {
        let is_new = |(path, bytes): &(&String, &Vec<u8>)| {
            let known = self.known.get(*path);
            plan::is_own(path) && known.is_none_or(|known| known.sum != disk::sum(bytes))
        };
        let pages = files.iter().filter(is_new);
        let pages = pages.filter(|(path, _)| !path.starts_with("chats/"));
        let gone = self.known.keys().any(|path| !files.contains_key(path));
        gone || pages.count() > 1
    }

    pub fn save(&mut self, book: &Book) -> Result<Saved, Trouble> {
        let files = render(book, &self.name);
        if !self.folder.join(&self.name).exists() {
            self.known.retain(|path, _| self.folder.join(path).exists());
        }
        let is_wide = self.is_wide(&files) || plan::is_open(&self.folder);
        if is_wide {
            plan::put(&self.folder, &files)?;
        }
        let saved = self.put_all(&files)?;
        if is_wide {
            plan::done(&self.folder);
        }
        let today = stamped(SystemTime::now(), DAY);
        let is_due = self
            .kept
            .as_ref()
            .is_none_or(|(since, day)| since.elapsed() > EVERY || *day != today);
        if is_due && saved.count > 0 {
            self.write_zip(&today, &files)?;
            self.kept = Some((Instant::now(), today));
        }
        Ok(saved)
    }

    fn put_all(&mut self, files: &Files) -> Result<Saved, Trouble> {
        let mut saved = Saved::default();
        let name = self.name.clone();
        for (path, bytes) in files.iter().filter(|(path, _)| **path != name) {
            self.put(path, bytes, &mut saved)?;
        }
        if let Some(bytes) = files.get(&name) {
            self.put(&name, bytes, &mut saved)?;
        }
        let gone = self.known.keys().filter(|path| !files.contains_key(*path));
        for path in gone.cloned().collect::<Vec<_>>() {
            let whole = self.folder.join(&path);
            if self
                .known
                .get(&path)
                .is_some_and(|known| is_as_known(&whole, known))
            {
                let _ = std::fs::remove_file(&whole);
            }
            self.known.remove(&path);
        }
        Ok(saved)
    }

    pub fn save_last(&mut self, book: &Book) -> Result<(), Trouble> {
        self.save(book)?;
        let files = render(book, &self.name);
        for path in std::mem::take(&mut self.asked) {
            let ours = files.get(&path);
            let is_other =
                |ours: &&Vec<u8>| disk::read(&self.folder.join(&path)).ok() != Some(ours.to_vec());
            if let Some(ours) = ours.filter(is_other) {
                self.put_aside(&path, ours)?;
            }
        }
        Ok(())
    }

    pub fn close(&mut self, book: &Book) -> Result<(), Trouble> {
        self.kept = None;
        self.save_last(book)
    }

    pub fn look(&mut self) -> Vec<Outside> {
        let mut outside = Vec::new();
        let mut gone = Vec::new();
        for (path, known) in &mut self.known {
            let whole = self.folder.join(path);
            if self.asked.contains(path) || is_as_known(&whole, known) {
                continue;
            }
            match disk::read(&whole) {
                Ok(bytes) => {
                    self.asked.insert(path.clone());
                    outside.push(Outside {
                        path: path.clone(),
                        bytes,
                    });
                }
                Err(_) => gone.push(path.clone()),
            }
        }
        for path in gone {
            self.known.remove(&path);
        }
        outside
    }

    fn put_aside(&self, path: &str, bytes: &[u8]) -> Result<(), Trouble> {
        let time = stamped(SystemTime::now(), SECOND);
        let name = format!("{time} {}", path.replace('/', " "));
        write_whole(
            &self.folder.join("versions").join("aside").join(name),
            bytes,
        )
    }

    fn answered(&mut self, outside: &Outside) {
        self.asked.remove(&outside.path);
        let stamp = stamp(&self.folder.join(&outside.path), &outside.bytes);
        if let Some(stamp) = stamp {
            self.known.insert(outside.path.clone(), stamp);
        }
    }

    pub fn take(&mut self, book: &Book, outside: &Outside) -> Result<Book, Trouble> {
        let mut files = render(book, &self.name);
        let ours = files.insert(outside.path.clone(), outside.bytes.clone());
        let built = built(&files, &self.name)?;
        let hurt = built
            .damages
            .iter()
            .find(|damage| damage.path == outside.path);
        if let Some(damage) = hurt {
            return Err(Trouble::Zip(format!("{}: {}", damage.path, damage.what)));
        }
        if let Some(ours) = ours {
            self.put_aside(&outside.path, &ours)?;
        }
        self.answered(outside);
        Ok(built.book)
    }

    pub fn keep(&mut self, outside: &Outside) -> Result<(), Trouble> {
        self.put_aside(&outside.path, &outside.bytes)?;
        self.answered(outside);
        Ok(())
    }

    pub fn version(&self, book: &Book, why: &str) -> Result<(), Trouble> {
        let name = format!("{} {}", stamped(SystemTime::now(), SECOND), slug(why));
        self.write_zip(&name, &render(book, &self.name))
    }

    pub fn versions(&self) -> Vec<Version> {
        zips::versions(&self.folder)
    }

    pub fn restore(&self, book: &Book, version: &Version) -> Result<Book, Trouble> {
        let files = zips::unzipped(&version.path)?;
        let name = super::read::head_name(&files, &self.folder);
        let built = built(&files, name.as_deref().unwrap_or(""))?;
        if built.book.chapters.is_empty() && !built.damages.is_empty() {
            return Err(Trouble::Zip(built.damages[0].what.clone()));
        }
        self.version(book, "before going back")?;
        Ok(book.with_older(&built.book))
    }
}
