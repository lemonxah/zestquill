use super::disk::{self, write_whole};
use super::read::gather;
use super::zips::{self, stamped};
use super::{Files, Trouble};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

fn plan(folder: &Path) -> PathBuf {
    folder.join("cache").join("saving.zip")
}

pub fn is_own(path: &str) -> bool {
    match path.split_once('/') {
        Some(("chats", name)) => name.ends_with(".md") || name.ends_with(".json"),
        Some((_, name)) => name.ends_with(".md"),
        None => false,
    }
}

pub fn put(folder: &Path, files: &Files) -> Result<(), Trouble> {
    let rows = files
        .iter()
        .map(|(path, bytes)| (path.as_str(), bytes.as_slice()));
    write_whole(&plan(folder), &zips::zipped(rows)?)
}

pub fn is_open(folder: &Path) -> bool {
    plan(folder).exists()
}

pub fn done(folder: &Path) {
    let _ = std::fs::remove_file(plan(folder));
}

pub fn finish(folder: &Path) -> Result<bool, Trouble> {
    let path = plan(folder);
    if !path.exists() {
        return Ok(false);
    }
    let Ok(files) = zips::unzipped(&path) else {
        done(folder);
        return Ok(false);
    };
    let (there, _) = gather(folder)?;
    let time = stamped(SystemTime::now(), "%Y-%m-%d %H-%M-%S");
    let aside = |path: &str, bytes: &[u8]| {
        let name = format!("{time} {}", path.replace('/', " "));
        write_whole(&folder.join("versions").join("aside").join(name), bytes)
    };
    for (path, bytes) in &files {
        let old = there.get(path);
        if old == Some(bytes) {
            continue;
        }
        if let Some(old) = old {
            aside(path, old)?;
        }
        write_whole(&folder.join(path), bytes)?;
    }
    for (path, bytes) in &there {
        if is_own(path) && !files.contains_key(path) {
            aside(path, bytes)?;
            std::fs::remove_file(folder.join(path)).map_err(disk::trouble(folder))?;
        }
    }
    done(folder);
    Ok(true)
}
