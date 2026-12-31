use crate::pdf::{FEWEST, MOST};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Note {
    Missing(BTreeSet<char>),
    SmallCover(u32, u32),
    FewPages(usize),
    ManyPages(usize),
}

impl std::fmt::Display for Note {
    fn fmt(&self, form: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Missing(letters) => {
                form.write_str("No font on this computer has these characters:")?;
                for letter in letters.iter().take(12) {
                    write!(form, " {letter} (U+{:04X})", u32::from(*letter))?;
                }
                let more = letters.len().saturating_sub(12);
                if more != 0 {
                    write!(form, " and {more} more")?;
                }
                form.write_str(".")
            }
            Self::SmallCover(wide, high) => write!(
                form,
                "The cover has {wide} x {high} pixels. Amazon asks for at least 625 x 1000 and \
                 recommends 1600 x 2560."
            ),
            Self::FewPages(count) => write!(
                form,
                "The book has {count} pages. A paperback at Amazon needs at least {FEWEST}."
            ),
            Self::ManyPages(count) => write!(
                form,
                "The book has {count} pages. A paperback at Amazon has at most {MOST}."
            ),
        }
    }
}
