use quill_book::mark::Shown;
use quill_book::words::{closers, plain, root, sentences};
use std::collections::BTreeSet;
use std::ops::Range;

const GAP: &str = "\n\n";
const LEAST: usize = 3;
const MOST: usize = 60;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Word {
    pub text: String,
    pub at: Range<usize>,
}

#[derive(Clone, Debug, Default)]
pub struct Plainly {
    pub text: String,
    parts: Vec<(usize, usize, Shown)>,
}

impl Plainly {
    pub fn of(source: &str) -> Self {
        let mut own = Self::default();
        let mut from = 0;
        for part in source.split(GAP) {
            if from > 0 {
                own.text.push_str(GAP);
            }
            let shown = Shown::of(part);
            let start = own.text.len();
            own.text.push_str(&shown.text);
            own.parts.push((start, from, shown));
            from += part.len() + GAP.len();
        }
        own
    }

    fn place(&self, at: usize) -> usize {
        let part = self.parts.iter().rfind(|(start, ..)| *start <= at);
        part.map_or(at, |(start, from, shown)| from + shown.source(at - start))
    }

    pub fn source(&self, at: &Range<usize>) -> Range<usize> {
        let from = self.place(at.start);
        from..self.place(at.end).max(from)
    }
}

pub fn words(text: &str) -> Vec<Word> {
    let is_inside =
        |letter: char| letter.is_alphanumeric() || letter == '\'' || letter == '\u{2019}';
    let mut all = Vec::new();
    let mut from = None;
    let ends = text.char_indices().chain([(text.len(), ' ')]);
    for (at, letter) in ends {
        match (from, is_inside(letter)) {
            (None, true) => from = Some(at),
            (Some(start), false) => {
                let own = &text[start..at];
                let bare = own.trim_matches(['\'', '\u{2019}']);
                let start = start + own.find(bare).unwrap_or(0);
                if !bare.is_empty() {
                    all.push(Word {
                        text: bare.replace('\u{2019}', "'").to_lowercase(),
                        at: start..start + bare.len(),
                    });
                }
                from = None;
            }
            _ => {}
        }
    }
    all
}

fn longest(words: &[Word], wanted: &[String]) -> (usize, usize) {
    let mut best = (0, 0);
    let mut row = vec![0; wanted.len() + 1];
    for (at, word) in words.iter().enumerate() {
        for place in (0..wanted.len()).rev() {
            row[place + 1] = if word.text == wanted[place] {
                row[place] + 1
            } else {
                0
            };
            if row[place + 1] > best.1 {
                best = (at + 1 - row[place + 1], row[place + 1]);
            }
        }
    }
    best
}

pub fn find(text: &str, quote: &str) -> Option<Range<usize>> {
    let wanted = plain(quote);
    let words = words(text);
    let (from, many) = longest(&words, &wanted);
    let is_most = many >= LEAST && many * 10 >= wanted.len() * 6;
    let is_fine = many > 0 && many <= MOST && (many == wanted.len() || is_most);
    is_fine.then(|| words[from].at.start..words[from + many - 1].at.end)
}

pub fn spans(text: &str) -> Vec<Range<usize>> {
    let mut from = 0;
    let own = sentences(text).into_iter().filter_map(|own| {
        let at = from + text[from..].find(&own)?;
        from = at + own.len();
        Some(at..from)
    });
    own.collect()
}

pub fn speech(text: &str) -> Vec<Range<usize>> {
    let mut all = Vec::new();
    let mut open: Option<(usize, &[char])> = None;
    for (at, letter) in text.char_indices() {
        match open {
            Some((from, closes)) if closes.contains(&letter) || letter == '\n' => {
                all.push(from..at);
                open = None;
            }
            None if !closers(letter).is_empty() => open = Some((at, closers(letter))),
            _ => {}
        }
    }
    all.extend(open.map(|(from, _)| from..text.len()));
    all
}

pub fn is_in(all: &[Range<usize>], at: usize) -> bool {
    all.iter().any(|own| own.contains(&at))
}

pub fn roots(text: &str) -> BTreeSet<String> {
    let words = plain(text).into_iter();
    words.map(|word| root(&word).to_owned()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str =
        "She *looked* up.\n\n\u{201c}Mara\u{2019}s *green* eyes,\u{201d} said Jem. It was late.";

    #[test]
    fn a_quote_is_found_under_the_marks_of_the_text() {
        let own = Plainly::of(TEXT);
        let cut = |quote: &str| {
            let at = find(&own.text, quote)?;
            Some(TEXT[own.source(&at)].to_owned())
        };
        assert_eq!(
            cut("mara's green eyes").unwrap(),
            "Mara\u{2019}s *green* eyes"
        );
        assert_eq!(cut("She looked up.").unwrap(), "She *looked* up");
        assert_eq!(cut("\"It was late\"").unwrap(), "It was late");
        assert_eq!(cut("Then it was late").unwrap(), "It was late");
        for wrong in ["", "blue eyes", "Jem and Mara went home", "said the lamp"] {
            assert_eq!(cut(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn sentences_and_speech_have_their_places() {
        let own = Plainly::of(TEXT);
        let spans = spans(&own.text);
        let last = spans.last().unwrap().clone();
        assert_eq!(&own.text[last], "It was late.");
        let speech = speech(&own.text);
        assert_eq!(speech.len(), 1);
        assert!(is_in(&speech, own.text.find("green").unwrap()));
        assert!(!is_in(&speech, own.text.find("said").unwrap()));
        let words = words("Jem's 'coat'\u{2014}'tis red");
        let words: Vec<&str> = words.iter().map(|own| own.text.as_str()).collect();
        assert_eq!(words, ["jem's", "coat", "tis", "red"]);
    }
}
