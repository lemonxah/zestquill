pub use quill_book::front::{Block, Front, Manuscript, Sheet};
pub use quill_book::mark::{Look, Run};

pub trait Told {
    fn runs(&self) -> &[Run];

    fn text(&self) -> String {
        self.runs().iter().map(|run| run.text.as_str()).collect()
    }
}

impl Told for Block {
    fn runs(&self) -> &[Run] {
        match self {
            Self::Text(runs) => runs,
            Self::Break => &[],
        }
    }
}

pub fn plain(text: impl Into<String>) -> Run {
    Run {
        text: text.into(),
        look: Look::default(),
    }
}

#[cfg(test)]
pub fn paragraph(text: impl Into<String>) -> Block {
    Block::Text(vec![plain(text)])
}

pub fn count_words(book: &Manuscript) -> usize {
    let blocks = book.chapters.iter().flat_map(|sheet| &sheet.blocks);
    blocks
        .map(|block| block.text().split_whitespace().count())
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_of_the_chapters_are_counted() {
        let sheet = Sheet {
            blocks: vec![paragraph("One two."), Block::Break, paragraph("three")],
            ..Sheet::default()
        };
        let book = Manuscript {
            chapters: vec![sheet.clone(), sheet],
            ..Manuscript::default()
        };
        assert_eq!(count_words(&book), 6);
    }
}
