use crate::book::Book;
use crate::mark::{Run, Shown, is_break};
use crate::pages::GAP;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Matter {
    pub series: String,
    pub isbn: String,
    pub publisher: String,
    pub year: String,
    pub cover: String,
    pub copyright: String,
    pub dedication: String,
    pub epigraph: String,
    pub about: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Block {
    Text(Vec<Run>),
    Break,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sheet {
    pub id: u32,
    pub title: String,
    pub number: Option<u32>,
    pub blocks: Vec<Block>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Front {
    pub title: String,
    pub subtitle: String,
    pub author: String,
    pub language: String,
    pub series: String,
    pub isbn: String,
    pub publisher: String,
    pub year: String,
    pub copyright: Vec<Block>,
    pub dedication: Vec<Block>,
    pub epigraph: Vec<Block>,
    pub about: Vec<Block>,
    pub cover: Option<PathBuf>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Manuscript {
    pub front: Front,
    pub chapters: Vec<Sheet>,
}

pub fn blocks(text: &str) -> Vec<Block> {
    let paragraphs = text.split(GAP).map(str::trim).filter(|own| !own.is_empty());
    let blocks = paragraphs.map(|own| {
        if is_break(own) {
            Block::Break
        } else {
            Block::Text(Shown::of(own).pieces())
        }
    });
    blocks.collect()
}

impl Book {
    pub fn numbers(&self) -> Vec<Option<u32>> {
        let mut count = 0;
        let chapters = self.chapters.iter().map(|chapter| {
            let is_counted = !chapter.is_plain && !chapter.is_out;
            count += u32::from(is_counted);
            is_counted.then_some(count)
        });
        chapters.collect()
    }

    pub fn number(&self, id: u32) -> Option<u32> {
        self.numbers().get(self.order(id)).copied().flatten()
    }

    pub fn manuscript(&self, folder: Option<&Path>) -> Manuscript {
        let matter = &self.matter;
        let cover = folder.filter(|_| !matter.cover.is_empty());
        let chapters = self.chapters.iter().filter(|chapter| !chapter.is_out);
        Manuscript {
            front: Front {
                title: self.title.clone(),
                subtitle: self.subtitle.clone(),
                author: self.author.clone(),
                language: self.language.clone(),
                series: matter.series.clone(),
                isbn: matter.isbn.clone(),
                publisher: matter.publisher.clone(),
                year: matter.year.clone(),
                copyright: blocks(&matter.copyright),
                dedication: blocks(&matter.dedication),
                epigraph: blocks(&matter.epigraph),
                about: blocks(&matter.about),
                cover: cover.map(|folder| folder.join("pictures").join(&matter.cover)),
            },
            chapters: chapters
                .map(|chapter| Sheet {
                    id: chapter.id,
                    title: chapter.title.trim().to_owned(),
                    number: self.number(chapter.id),
                    blocks: blocks(&self.text(chapter.id)),
                })
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mark::Look;

    #[test]
    fn a_manuscript_has_blocks_and_numbers_and_leaves_out_what_is_out() {
        let mut book = Book::new("a");
        let first = book.new_chapter("Before");
        book.chapter_mut(first).unwrap().is_plain = true;
        book.rewrite(first, "It *rains*.\nStill.\n\n***\n\n\n\nLater.");
        let second = book.new_chapter("The Inn");
        let third = book.new_chapter("Scraps");
        book.chapter_mut(third).unwrap().is_out = true;
        let fourth = book.new_chapter("The Ford");
        assert_eq!(book.numbers(), [None, Some(1), None, Some(2)]);
        book.remove_chapter(fourth);
        book.matter.cover = "cover.png".into();
        book.matter.dedication = "For *you*".into();
        let made = book.manuscript(Some(Path::new("/x")));
        assert_eq!(made.chapters.len(), 2);
        assert_eq!(
            (made.chapters[0].number, made.chapters[1].number),
            (None, Some(1))
        );
        assert_eq!(made.chapters[1].id, second);
        let [Block::Text(runs), Block::Break, Block::Text(_)] = &made.chapters[0].blocks[..] else {
            panic!("{:?}", made.chapters[0].blocks);
        };
        let italic = Look {
            is_italic: true,
            ..Look::default()
        };
        assert_eq!((runs[1].text.as_str(), runs[1].look), ("rains", italic));
        assert_eq!(runs[2].text, ".\nStill.");
        assert_eq!(
            made.front.cover.unwrap(),
            Path::new("/x/pictures/cover.png")
        );
        assert_eq!(made.front.dedication.len(), 1);
    }
}
