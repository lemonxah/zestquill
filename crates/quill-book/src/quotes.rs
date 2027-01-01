use crate::book::Book;
use serde::{Deserialize, Serialize};

const LATEST: usize = 200;
const SHORTENED: [&str; 7] = ["tis", "twas", "twere", "em", "til", "cause", "bout"];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Quotes {
    #[default]
    Book,
    Curly,
    Straight,
}

impl Quotes {
    pub const ALL: [Self; 3] = [Self::Book, Self::Curly, Self::Straight];

    pub fn name(self) -> &'static str {
        match self {
            Self::Book => "As in the book",
            Self::Curly => "Curly",
            Self::Straight => "Straight",
        }
    }

    pub fn is_curly(self, book: &Book) -> bool {
        match self {
            Self::Curly => true,
            Self::Straight => false,
            Self::Book => {
                let (mut curly, mut straight) = (0, 0);
                let latest = book.pieces.iter().rev().take(LATEST);
                for letter in latest.flat_map(|piece| piece.text.chars()) {
                    curly += usize::from(is_curly(letter));
                    straight += usize::from(is_straight(letter));
                }
                curly >= straight
            }
        }
    }
}

pub fn is_straight(letter: char) -> bool {
    matches!(letter, '"' | '\'')
}

fn is_curly(letter: char) -> bool {
    plain(letter) != letter
}

pub fn plain(letter: char) -> char {
    match letter {
        '\u{201c}' | '\u{201d}' => '"',
        '\u{2018}' | '\u{2019}' => '\'',
        other => other,
    }
}

pub fn straight(text: &str) -> String {
    text.chars().map(plain).collect()
}

fn has_open(before: &str, open: char, close: char) -> bool {
    let line = before.rsplit('\n').next().unwrap_or_default();
    line.rfind(open) > line.rfind(close)
}

fn curl(before: &str, mark: char) -> char {
    let (open, close) = if mark == '"' {
        ('\u{201c}', '\u{201d}')
    } else {
        ('\u{2018}', '\u{2019}')
    };
    let last = before.chars().rev().find(|letter| *letter != '*');
    let is_open = match last {
        None => true,
        Some('\u{2013}' | '\u{2014}') => !has_open(before, open, close),
        Some('(' | '[' | '{' | '\u{201c}' | '\u{2018}') => true,
        Some(letter) => letter.is_whitespace(),
    };
    if is_open { open } else { close }
}

fn is_shortened(after: &str) -> bool {
    let word = after.split(|letter: char| !letter.is_alphabetic()).next();
    word.is_some_and(|word| SHORTENED.contains(&word.to_lowercase().as_str()))
}

pub fn curled(before: &str, text: &str) -> String {
    if !text.contains(is_straight) {
        return text.to_owned();
    }
    let line = before.rsplit('\n').next().unwrap_or_default();
    let mut whole = line.to_owned();
    for (at, letter) in text.char_indices() {
        whole.push(match letter {
            '\'' if is_shortened(&text[at + 1..]) => '\u{2019}',
            '\'' | '"' => curl(&whole, letter),
            letter => letter,
        });
    }
    whole.split_off(line.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::book::By;
    use std::sync::Arc;

    fn curled_whole(text: &str) -> String {
        curled("", text)
    }

    #[test]
    fn quotes_open_before_words_and_close_after_them() {
        let text = "\"It's late,\" she said. \"Isn't it?\"\n\n\"Yes.\"";
        let wanted = "\u{201c}It\u{2019}s late,\u{201d} she said. \
                      \u{201c}Isn\u{2019}t it?\u{201d}\n\n\u{201c}Yes.\u{201d}";
        assert_eq!(curled_whole(text), wanted);
        assert_eq!(straight(wanted), text);
    }

    #[test]
    fn quotes_look_through_the_marks_of_bold_and_italic() {
        let text = "*\"No,\"* he said. \"*No!*\" (\"No.\")";
        let wanted = "*\u{201c}No,\u{201d}* he said. \u{201c}*No!*\u{201d} (\u{201c}No.\u{201d})";
        assert_eq!(curled_whole(text), wanted);
    }

    #[test]
    fn a_sentence_that_breaks_off_is_closed() {
        let text = "\"I thought\u{2014}\" She stopped. He waited\u{2014}\"Well?\"";
        let wanted = "\u{201c}I thought\u{2014}\u{201d} She stopped. \
                      He waited\u{2014}\u{201c}Well?\u{201d}";
        assert_eq!(curled_whole(text), wanted);
    }

    #[test]
    fn quotes_inside_quotes_stand_the_right_way() {
        let text = "\"He said 'no.'\" \"'Never' is a word.\"";
        let wanted = "\u{201c}He said \u{2018}no.\u{2019}\u{201d} \
                      \u{201c}\u{2018}Never\u{2019} is a word.\u{201d}";
        assert_eq!(curled_whole(text), wanted);
    }

    #[test]
    fn a_single_letter_follows_what_stands_before_it() {
        assert_eq!(curled("She said ", "\""), "\u{201c}");
        assert_eq!(curled("\u{201c}She said", "\""), "\u{201d}");
        assert_eq!(curled("Don", "'"), "\u{2019}");
        assert_eq!(curled("No.\n", "\""), "\u{201c}");
        assert_eq!(curled("Don", "t"), "t");
        assert_eq!(curled("", "'Twas 'em"), "\u{2019}Twas \u{2019}em");
    }

    fn set(book: &mut Book, at: usize, text: &str) {
        Arc::make_mut(&mut book.pieces[at]).text = text.to_owned();
    }

    #[test]
    fn the_book_decides_when_nothing_else_is_chosen() {
        let mut book = Book::default();
        book.add(By::Writer, "He waits.", Vec::new());
        book.add(By::Writer, "She waits.", Vec::new());
        assert!(Quotes::Book.is_curly(&book));
        set(&mut book, 1, "\"Who is there?\"");
        assert!(!Quotes::Book.is_curly(&book));
        assert!(Quotes::Curly.is_curly(&book));
        set(
            &mut book,
            0,
            "\u{201c}Jem,\u{201d} he said. \u{201c}It\u{2019}s me.\u{201d}",
        );
        assert!(Quotes::Book.is_curly(&book));
        assert!(!Quotes::Straight.is_curly(&book));
    }
}
