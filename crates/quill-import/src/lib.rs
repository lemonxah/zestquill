mod letters;
mod marks;
mod packed;
mod paper;
mod plain;
mod web;

pub use paper::{Block, Paper};

use std::fs::File;
use std::io::Read;
use std::path::Path;

const LARGEST: u64 = 64 * 1024 * 1024;
const MOST_TEXT: usize = 2_000_000;

pub const ENDINGS: [&str; 9] = [
    "txt", "text", "md", "markdown", "html", "htm", "xhtml", "docx", "odt",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    Unreadable,
    Unknown,
    Large,
    Broken,
    Locked,
    Empty,
}

impl Trouble {
    pub fn words(self, name: &str) -> String {
        let reason = match self {
            Self::Unreadable => "cannot be opened.",
            Self::Unknown => {
                "is of a kind that cannot be read. Text, Markdown, HTML, DOCX and ODT can."
            }
            Self::Large => "is too long. Split it into several files.",
            Self::Broken => "is damaged and cannot be read.",
            Self::Locked => "is locked with a password. Save it without one first.",
            Self::Empty => "has no text in it.",
        };
        format!("\u{201c}{name}\u{201d} {reason}")
    }
}

fn ending(name: &str) -> String {
    let ending = Path::new(name).extension();
    ending.map_or_else(String::new, |ending| {
        ending.to_string_lossy().to_lowercase()
    })
}

pub fn read(name: &str, bytes: &[u8]) -> Result<Paper, Trouble> {
    if bytes.len() as u64 > LARGEST {
        return Err(Trouble::Large);
    }
    let paper = match ending(name).as_str() {
        "docx" => packed::docx(bytes)?,
        "odt" => packed::odt(bytes)?,
        "html" | "htm" | "xhtml" => web::read(&letters::decoded(bytes)?),
        "md" | "markdown" => plain::marked(&letters::decoded(bytes)?),
        "txt" | "text" | "" => plain::read(&letters::decoded(bytes)?),
        _ => return Err(Trouble::Unknown),
    };
    if paper.blocks.is_empty() {
        return Err(Trouble::Empty);
    }
    if paper.length() > MOST_TEXT {
        return Err(Trouble::Large);
    }
    Ok(paper)
}

pub fn open(path: &Path) -> Result<Paper, Trouble> {
    let file = File::open(path).map_err(|_| Trouble::Unreadable)?;
    let is_file = file.metadata().is_ok_and(|own| own.is_file());
    if !is_file {
        return Err(Trouble::Unreadable);
    }
    let mut bytes = Vec::new();
    let mut part = file.take(LARGEST + 1);
    part.read_to_end(&mut bytes)
        .map_err(|_| Trouble::Unreadable)?;
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    read(&name, &bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn the_ending_says_how_a_file_is_read() {
        assert_eq!(read("a.txt", b"One.\n\nTwo.").unwrap().blocks.len(), 2);
        assert_eq!(read("a.MD", b"# One\nTwo.").unwrap().blocks[0].level, 1);
        assert_eq!(read("notes", b"One.").unwrap().page(), "One.");
        assert_eq!(read("a.pdf", b"%PDF"), Err(Trouble::Unknown));
        assert_eq!(read("a.txt", b" \n "), Err(Trouble::Empty));
        assert_eq!(read("a.docx", b"PK no"), Err(Trouble::Broken));
        let long = "word ".repeat(500_000);
        assert_eq!(read("a.txt", long.as_bytes()), Err(Trouble::Large));
    }

    #[test]
    fn a_file_is_opened_and_a_folder_is_not() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("lore.txt");
        std::fs::write(&path, "The marsh is wet.").unwrap();
        assert_eq!(open(&path).unwrap().page(), "The marsh is wet.");
        assert_eq!(open(folder.path()), Err(Trouble::Unreadable));
        assert_eq!(
            open(&folder.path().join("no.txt")),
            Err(Trouble::Unreadable)
        );
        let words = Trouble::Broken.words("lore.docx");
        assert_eq!(
            words,
            "\u{201c}lore.docx\u{201d} is damaged and cannot be read."
        );
    }

    proptest! {
        #[test]
        fn no_input_breaks_the_reading(text in "[<>&;#/a-z\"'=\\-\\[\\]!| \n*_]{0,300}") {
            for name in ["a.txt", "a.md", "a.html"] {
                let _ = read(name, text.as_bytes());
            }
        }

        #[test]
        fn no_bytes_break_the_reading(bytes in proptest::collection::vec(any::<u8>(), 0..400)) {
            for ending in ENDINGS {
                let _ = read(&format!("a.{ending}"), &bytes);
            }
        }
    }
}
