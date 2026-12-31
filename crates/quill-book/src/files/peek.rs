use super::ENDING;
use super::disk;
use super::lay::Head;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Peek {
    pub folder: PathBuf,
    pub title: String,
    pub last: String,
    pub changed: u64,
    pub words: usize,
    pub is_archived: bool,
}

fn head_in(folder: &Path) -> Option<PathBuf> {
    let name = folder.file_name()?.to_string_lossy();
    let own = folder.join(format!("{name}.{ENDING}"));
    if own.is_file() {
        return Some(own);
    }
    let mut entries = std::fs::read_dir(folder).ok()?.flatten();
    let found = entries.find(|entry| {
        let path = entry.path();
        path.extension().is_some_and(|ending| ending == ENDING) && path.is_file()
    });
    found.map(|entry| entry.path())
}

pub fn peek(folder: &Path) -> Option<Peek> {
    let path = head_in(folder)?;
    let head: Option<Head> = disk::read(&path)
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .and_then(|text| toml::from_str(&text).ok());
    let head = head.unwrap_or_default();
    let title = if head.title.is_empty() {
        path.file_stem()?.to_string_lossy().into_owned()
    } else {
        head.title
    };
    Some(Peek {
        folder: folder.to_owned(),
        title,
        last: head.last,
        changed: head.changed,
        words: head.words,
        is_archived: head.is_archived,
    })
}
