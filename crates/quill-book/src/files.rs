mod disk;
mod form;
mod lay;
mod peek;
mod pictures;
mod plan;
mod read;
mod store;
#[cfg(test)]
mod tests;
mod tree;
mod zips;

pub use disk::{lock, write_whole};
pub use form::{Loose, More, slug};
pub use peek::{Peek, peek};
pub use pictures::{keep_picture, picture};
pub use read::Damage;
pub use store::{Opened, Outside, Saved, Store, folder_for};
pub use zips::{Version, pack};

use std::fmt;
use std::path::PathBuf;

pub const ENDING: &str = "quill";
pub const FORMAT: u32 = 1;
pub const FOLDERS: [&str; 11] = [
    "chapters",
    "characters",
    "world",
    "events",
    "lines",
    "notes",
    "chats",
    "pictures",
    "versions",
    "export",
    "cache",
];

#[derive(Debug)]
pub enum Trouble {
    Missing(PathBuf),
    NotOurs(PathBuf),
    Newer,
    InUse,
    TooLarge(PathBuf),
    Disk(PathBuf, std::io::Error),
    Zip(String),
}

pub type Files = std::collections::BTreeMap<String, Vec<u8>>;

impl fmt::Display for Trouble {
    fn fmt(&self, text: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing(path) => write!(text, "There is no project in {}", path.display()),
            Self::NotOurs(path) => write!(text, "{} is not a project folder", path.display()),
            Self::Newer => write!(
                text,
                "This project was made by a newer version of the program"
            ),
            Self::InUse => write!(text, "This project is open in another window"),
            Self::TooLarge(path) => write!(text, "{} is too large", path.display()),
            Self::Disk(path, error) => write!(text, "{}: {error}", path.display()),
            Self::Zip(error) => write!(text, "The archive cannot be used: {error}"),
        }
    }
}

impl std::error::Error for Trouble {}
