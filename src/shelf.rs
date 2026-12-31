use crate::settings::Dirs;
use quill_book::files::{Peek, peek, write_whole};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const MOST: usize = 400;
const DAY: i64 = 24 * 3600;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Shelf {
    known: BTreeSet<PathBuf>,
    pub books: Vec<Peek>,
}

fn list(dirs: &Dirs) -> PathBuf {
    dirs.data.join("books.json")
}

fn known(dirs: &Dirs) -> BTreeSet<PathBuf> {
    let bytes = std::fs::read(list(dirs)).unwrap_or_default();
    serde_json::from_slice(&bytes).unwrap_or_default()
}

fn whole(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_owned())
}

impl Shelf {
    pub fn read(dirs: &Dirs, home: &Path) -> Self {
        let mut shelf = Self {
            known: known(dirs),
            books: Vec::new(),
        };
        let entries = std::fs::read_dir(home).into_iter().flatten().flatten();
        let own = entries.map(|entry| whole(&entry.path()));
        let all: BTreeSet<PathBuf> = own.chain(shelf.known.iter().cloned()).collect();
        let books = all.iter().filter_map(|folder| peek(folder));
        shelf.books = books.take(MOST).collect();
        shelf
            .books
            .sort_by_key(|book| std::cmp::Reverse(book.changed));
        shelf
    }

    fn write(dirs: &Dirs, change: impl Fn(&mut BTreeSet<PathBuf>)) {
        let _lock = quill_book::files::lock(&dirs.data);
        let mut all = known(dirs);
        let before = all.clone();
        change(&mut all);
        if all != before
            && let Ok(bytes) = serde_json::to_vec_pretty(&all)
        {
            let _ = write_whole(&list(dirs), &bytes);
        }
    }

    pub fn note(dirs: &Dirs, folder: &Path) {
        let folder = whole(folder);
        Self::write(dirs, |all| {
            all.insert(folder.clone());
        });
    }

    pub fn forget(dirs: &Dirs, folder: &Path) {
        let folder = whole(folder);
        Self::write(dirs, |all| {
            all.remove(&folder);
        });
    }
}

pub fn when(changed: u64, now: i64, offset: i64) -> String {
    if changed == 0 {
        return String::new();
    }
    let day = |time: i64| (time + offset).div_euclid(DAY);
    let changed = changed as i64;
    match day(now) - day(changed) {
        ..=0 => clock(changed + offset),
        1 => "yesterday".into(),
        days @ 2..=6 => format!("{days} days ago"),
        _ => {
            let time = jiff::Timestamp::from_second(changed + offset).unwrap_or_default();
            time.strftime("%Y-%m-%d").to_string()
        }
    }
}

fn clock(time: i64) -> String {
    let minutes = time.rem_euclid(DAY) / 60;
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

pub fn offset() -> i64 {
    let now = jiff::ZonedDateTime::now();
    i64::from(now.offset().seconds())
}

pub fn now() -> u64 {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    now.map_or(0, |now| now.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;
    use quill_book::Book;
    use quill_book::files::Store;

    #[test]
    fn books_of_the_folder_and_from_elsewhere_are_listed_newest_first() {
        let home = tempfile::tempdir().unwrap();
        let dirs = Dirs::inside(home.path());
        let books = home.path().join("Documents/zestquill");
        for (place, folder) in ["one", "two"].into_iter().enumerate() {
            let mut book = Book::new(folder);
            (book.title, book.changed) = (format!("The {folder}"), 100 + place as u64);
            drop(Store::create(&books.join(folder), &book).unwrap());
        }
        let far = home.path().join("far/three");
        let mut book = Book::new("three");
        (book.title, book.changed) = ("The three".into(), 90);
        drop(Store::create(&far, &book).unwrap());
        std::fs::create_dir_all(books.join("empty")).unwrap();
        let titles = |shelf: &Shelf| -> Vec<String> {
            shelf.books.iter().map(|book| book.title.clone()).collect()
        };
        assert_eq!(titles(&Shelf::read(&dirs, &books)), ["The two", "The one"]);
        Shelf::note(&dirs, &far);
        Shelf::note(&dirs, &books.join("one"));
        let shelf = Shelf::read(&dirs, &books);
        assert_eq!(titles(&shelf), ["The two", "The one", "The three"]);
        Shelf::forget(&dirs, &far);
        assert_eq!(Shelf::read(&dirs, &books).books.len(), 2);
    }

    #[test]
    fn days_are_told_in_the_time_of_the_place() {
        let noon = 1_000 * DAY + 12 * 3600;
        assert_eq!(when(noon as u64, noon + 60, 0), "12:00");
        assert_eq!(when(noon as u64, noon + 13 * 3600, 0), "yesterday");
        assert_eq!(when(noon as u64, noon + 13 * 3600, -2 * 3600), "10:00");
        assert_eq!(when(noon as u64, noon + 4 * DAY, 0), "4 days ago");
        assert_eq!(when(noon as u64, noon + 40 * DAY, 0), "1972-09-27");
        assert_eq!(when(0, noon, 0), "");
    }
}
