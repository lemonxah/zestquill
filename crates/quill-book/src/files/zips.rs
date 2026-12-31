use super::disk::{self, trouble, write_whole};
use super::{Files, Trouble};
use jiff::Timestamp;
use jiff::tz::TimeZone;
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

const LARGEST: u64 = 256 * 1024 * 1024;
const MOST: usize = 12_000;
const MOST_DAYS: usize = 90;
const MOST_OTHERS: usize = 60;
const PACKED: [&str; 10] = [
    "",
    "chapters",
    "characters",
    "world",
    "events",
    "lines",
    "notes",
    "chats",
    "genres",
    "pictures",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Version {
    pub path: PathBuf,
    pub name: String,
    pub is_day: bool,
}

pub fn stamped(time: SystemTime, form: &str) -> String {
    let time = Timestamp::try_from(time).unwrap_or_else(|_| Timestamp::now());
    time.to_zoned_datetime(TimeZone::system())
        .strftime(form)
        .to_string()
}

fn broken(error: impl std::fmt::Display) -> Trouble {
    Trouble::Zip(error.to_string())
}

pub fn zipped<'a>(files: impl Iterator<Item = (&'a str, &'a [u8])>) -> Result<Vec<u8>, Trouble> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .unix_permissions(0o600);
    for (path, bytes) in files {
        writer.start_file(path, options).map_err(broken)?;
        writer.write_all(bytes).map_err(broken)?;
    }
    Ok(writer.finish().map_err(broken)?.into_inner())
}

pub fn unzipped(path: &Path) -> Result<Files, Trouble> {
    let file = std::fs::File::open(path).map_err(trouble(path))?;
    let mut archive = ZipArchive::new(file).map_err(broken)?;
    if archive.len() > MOST {
        return Err(Trouble::TooLarge(path.to_owned()));
    }
    let mut files = Files::new();
    let mut whole = 0;
    for place in 0..archive.len() {
        let entry = archive.by_index(place).map_err(broken)?;
        let Some(name) = entry.enclosed_name().filter(|_| entry.is_file()) else {
            continue;
        };
        let name = name.to_string_lossy().into_owned();
        let mut bytes = Vec::new();
        entry
            .take(disk::LARGEST + 1)
            .read_to_end(&mut bytes)
            .map_err(broken)?;
        whole += bytes.len() as u64;
        if bytes.len() as u64 > disk::LARGEST || whole > LARGEST {
            return Err(Trouble::TooLarge(path.to_owned()));
        }
        files.insert(name, bytes);
    }
    Ok(files)
}

pub fn versions(folder: &Path) -> Vec<Version> {
    let entries = std::fs::read_dir(folder.join("versions"))
        .into_iter()
        .flatten();
    let paths = entries.flatten().map(|entry| entry.path());
    let mut versions: Vec<Version> = paths
        .filter(|path| path.extension().is_some_and(|ending| ending == "zip"))
        .filter_map(|path| {
            let name = path.file_stem()?.to_str()?.to_owned();
            let is_day = name.len() == 10;
            Some(Version { path, name, is_day })
        })
        .collect();
    versions.sort_by(|one, two| two.name.cmp(&one.name));
    versions
}

pub fn prune(folder: &Path) {
    let (days, others): (Vec<_>, Vec<_>) = versions(folder).into_iter().partition(|own| own.is_day);
    let old = days
        .iter()
        .skip(MOST_DAYS)
        .chain(others.iter().skip(MOST_OTHERS));
    for version in old {
        let _ = std::fs::remove_file(&version.path);
    }
}

pub fn pack(folder: &Path, target: &Path) -> Result<usize, Trouble> {
    let top = folder
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    for own in PACKED {
        for entry in std::fs::read_dir(folder.join(own))
            .into_iter()
            .flatten()
            .flatten()
        {
            let name = entry.file_name().to_string_lossy().into_owned();
            let is_file = entry.file_type().is_ok_and(|kind| kind.is_file());
            if !is_file || name.starts_with('.') {
                continue;
            }
            let inside = if own.is_empty() {
                name
            } else {
                format!("{own}/{name}")
            };
            files.push((format!("{top}/{inside}"), disk::read(&entry.path())?));
        }
    }
    files.sort();
    let rows = files
        .iter()
        .map(|(path, bytes)| (path.as_str(), bytes.as_slice()));
    write_whole(target, &zipped(rows)?)?;
    Ok(files.len())
}
