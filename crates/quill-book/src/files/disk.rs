use super::Trouble;
use rustix::fs::{FlockOperation, flock};
use std::fs::{self, File, OpenOptions};
use std::hash::{DefaultHasher, Hasher};
use std::io::{Read, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::Path;
use std::time::SystemTime;

pub const LARGEST: u64 = 16 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stamp {
    pub sum: u64,
    pub long: u64,
    pub time: SystemTime,
}

pub fn trouble(path: &Path) -> impl Fn(std::io::Error) -> Trouble + '_ {
    move |error| Trouble::Disk(path.to_owned(), error)
}

pub fn sum(bytes: &[u8]) -> u64 {
    let mut hasher = DefaultHasher::new();
    hasher.write(bytes);
    hasher.finish()
}

pub fn make_folder(path: &Path) -> Result<(), Trouble> {
    let mut maker = fs::DirBuilder::new();
    maker.recursive(true).mode(0o700);
    maker.create(path).map_err(trouble(path))
}

pub fn read(path: &Path) -> Result<Vec<u8>, Trouble> {
    let known = fs::symlink_metadata(path).map_err(trouble(path))?;
    if !known.is_file() {
        let error = std::io::Error::other("not a file");
        return Err(Trouble::Disk(path.to_owned(), error));
    }
    if known.len() > LARGEST {
        return Err(Trouble::TooLarge(path.to_owned()));
    }
    let mut bytes = Vec::new();
    let file = File::open(path).map_err(trouble(path))?;
    file.take(LARGEST + 1)
        .read_to_end(&mut bytes)
        .map_err(trouble(path))?;
    Ok(bytes)
}

pub fn stamp(path: &Path, bytes: &[u8]) -> Option<Stamp> {
    let known = fs::symlink_metadata(path).ok()?;
    Some(Stamp {
        sum: sum(bytes),
        long: known.len(),
        time: known.modified().ok()?,
    })
}

pub fn is_as_known(path: &Path, stamp: &Stamp) -> bool {
    let Ok(known) = fs::symlink_metadata(path) else {
        return false;
    };
    let is_same =
        known.len() == stamp.long && known.modified().is_ok_and(|time| time == stamp.time);
    is_same || read(path).is_ok_and(|bytes| sum(&bytes) == stamp.sum)
}

pub fn write_whole(path: &Path, bytes: &[u8]) -> Result<(), Trouble> {
    let folder = path.parent().unwrap_or(Path::new("."));
    make_folder(folder)?;
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let new = folder.join(format!(".{name}.new"));
    let write = || {
        let _ = fs::remove_file(&new);
        let mut options = OpenOptions::new();
        options.write(true).create_new(true).mode(0o600);
        let mut file = options.open(&new)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        fs::rename(&new, path)?;
        File::open(folder)?.sync_all()
    };
    write().map_err(trouble(path))
}

pub fn lock(folder: &Path) -> Result<File, Trouble> {
    make_folder(folder)?;
    let path = folder.join("lock");
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(false).mode(0o600);
    let file = options.open(&path).map_err(trouble(&path))?;
    match flock(&file, FlockOperation::NonBlockingLockExclusive) {
        Ok(()) => Ok(file),
        Err(rustix::io::Errno::WOULDBLOCK) => Err(Trouble::InUse),
        Err(error) => Err(Trouble::Disk(path, error.into())),
    }
}
