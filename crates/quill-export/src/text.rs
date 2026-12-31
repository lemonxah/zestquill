use crate::book::{Block, Front, Manuscript, Run, Sheet};
use std::borrow::Cow;

const LEAD_WORDS: usize = 4;
const LEAD_LETTERS: usize = 22;
const VERSE_LINE: usize = 64;

const LINES: [char; 6] = ['\r', '\x0b', '\x0c', '\u{85}', '\u{2028}', '\u{2029}'];

fn is_allowed(c: char) -> bool {
    let is_never_a_letter = matches!(c, '\u{fdd0}'..='\u{fdef}') || u32::from(c) & 0xfffe == 0xfffe;
    matches!(c, '\t' | '\n') || !(c.is_control() || LINES.contains(&c) || is_never_a_letter)
}

pub fn clean(text: &str) -> Cow<'_, str> {
    if text.chars().all(is_allowed) {
        return Cow::Borrowed(text);
    }
    let text = text.replace("\r\n", "\n").replace(LINES, "\n");
    Cow::Owned(text.chars().filter(|c| is_allowed(*c)).collect())
}

fn one_line(text: &str) -> String {
    let text = clean(text);
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn block(block: &Block) -> Option<Block> {
    let Block::Text(runs) = block else {
        return Some(Block::Break);
    };
    let mut all: Vec<Run> = Vec::with_capacity(runs.len());
    for run in runs {
        let text = clean(&run.text);
        match all.last_mut() {
            _ if text.is_empty() => {}
            Some(last) if last.look == run.look => last.text.push_str(&text),
            _ => all.push(Run {
                text: text.into_owned(),
                look: run.look,
            }),
        }
    }
    let is_blank = all.iter().all(|run| run.text.trim().is_empty());
    (!is_blank).then_some(Block::Text(all))
}

fn blocks(all: &[Block]) -> Vec<Block> {
    all.iter().filter_map(block).collect()
}

pub fn prepared(book: &Manuscript) -> Manuscript {
    let front = &book.front;
    let chapters = book.chapters.iter().map(|sheet| Sheet {
        id: sheet.id,
        title: one_line(&sheet.title),
        number: sheet.number,
        blocks: blocks(&sheet.blocks),
    });
    Manuscript {
        front: Front {
            title: one_line(&front.title),
            subtitle: one_line(&front.subtitle),
            author: one_line(&front.author),
            language: one_line(&front.language),
            series: one_line(&front.series),
            isbn: one_line(&front.isbn),
            publisher: one_line(&front.publisher),
            year: one_line(&front.year),
            copyright: blocks(&front.copyright),
            dedication: blocks(&front.dedication),
            epigraph: blocks(&front.epigraph),
            about: blocks(&front.about),
            cover: front.cover.clone(),
        },
        chapters: chapters.collect(),
    }
}

fn lead_length(text: &str) -> usize {
    let (mut words, mut letters, mut is_word) = (0, 0, false);
    for (at, c) in text.char_indices() {
        if !c.is_whitespace() {
            is_word = true;
            letters += 1;
            if letters > 2 * LEAD_LETTERS {
                return 0;
            }
            continue;
        }
        if is_word {
            words += 1;
        }
        let has_ended = words > 1 && text[..at].ends_with(['.', '!', '?', '…', ':', ';']);
        let is_enough = words >= LEAD_WORDS || letters >= LEAD_LETTERS;
        if is_word && (c == '\n' || is_enough || has_ended) {
            return at;
        }
        is_word = false;
    }
    text.len()
}

pub fn split(runs: &[Run], at: usize) -> (Vec<Run>, Vec<Run>) {
    let (mut before, mut after) = (Vec::new(), Vec::new());
    let mut left = at;
    for run in runs {
        let (one, other) = run.text.split_at(left.min(run.text.len()));
        left -= one.len();
        for (part, all) in [(one, &mut before), (other, &mut after)] {
            if !part.is_empty() {
                all.push(Run {
                    text: part.to_owned(),
                    look: run.look,
                });
            }
        }
    }
    (before, after)
}

pub fn opened(runs: &[Run]) -> Vec<Run> {
    let text: String = runs.iter().map(|run| run.text.as_str()).collect();
    let (mut all, rest) = split(runs, lead_length(&text));
    for run in &mut all {
        run.look.is_small = true;
    }
    all.extend(rest);
    all
}

pub fn is_verse(runs: &[Run]) -> bool {
    let text: String = runs.iter().map(|run| run.text.as_str()).collect();
    let is_short = |line: &str| line.chars().count() <= VERSE_LINE;
    text.trim().contains('\n') && text.lines().all(is_short)
}

pub fn first_letter(runs: &[Run]) -> Option<usize> {
    let text = &runs.first()?.text;
    let letter = text.chars().next().filter(|c| c.is_alphabetic())?;
    let is_joined = text[letter.len_utf8()..].starts_with(is_mark);
    (!is_joined).then_some(letter.len_utf8())
}

fn is_mark(c: char) -> bool {
    matches!(c, '\u{300}'..='\u{36f}' | '\u{200d}' | '\u{fe00}'..='\u{fe0f}')
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::book::{Look, paragraph, plain};

    fn led(text: &str) -> String {
        let runs = opened(&[plain(text)]);
        let all: String = runs.iter().map(|run| run.text.as_str()).collect();
        assert_eq!(all, text);
        let lead = runs.into_iter().take_while(|run| run.look.is_small);
        lead.map(|run| run.text).collect()
    }

    #[test]
    fn the_first_words_lead_into_a_chapter() {
        assert_eq!(
            led("The boat came in at dusk, and nobody saw it."),
            "The boat came in"
        );
        assert_eq!(led("“No!” said Mara."), "“No!” said Mara.");
        assert_eq!(led("It rained. It did."), "It rained.");
        assert_eq!(
            led("Mr. Bennet was among the earliest"),
            "Mr. Bennet was among"
        );
        assert_eq!(led(&"a".repeat(99)), "");
        assert_eq!(led(" \n The boat"), " \n The boat");
    }

    #[test]
    fn short_lines_are_a_verse() {
        let is_verse = |text: &str| is_verse(&[plain(text)]);
        assert!(is_verse("Leave the lantern,\nleave the oil"));
        assert!(!is_verse("Leave the lantern"));
        assert!(!is_verse("Leave the lantern\n"));
        assert!(!is_verse(&format!("{}\nshort", "long ".repeat(20))));
    }

    #[test]
    fn only_a_letter_can_be_dropped() {
        let first = |text: &str| first_letter(&[plain(text)]);
        assert_eq!(first("The boat"), Some(1));
        assert_eq!(first("Één boot"), Some(2));
        assert_eq!(first("E\u{301}e\u{301}n boot"), None);
        assert_eq!(first("“The boat”"), None);
        assert_eq!(first_letter(&[]), None);
    }

    #[test]
    fn a_split_keeps_the_looks() {
        let italic = Look {
            is_italic: true,
            ..Look::default()
        };
        let runs = [
            plain("One "),
            Run {
                text: "two three".into(),
                look: italic,
            },
        ];
        let (one, other) = split(&runs, 7);
        assert_eq!(one.len(), 2);
        assert_eq!(one[1].text, "two");
        assert_eq!(other[0].text, " three");
        assert_eq!(other[0].look, italic);
    }

    #[test]
    fn control_letters_go_and_everything_else_stays() {
        assert_eq!(
            clean("a\u{1}b\r\nc\u{b}d\te\u{2028}f\u{9f}\u{1ffff}"),
            "ab\nc\nd\te\nf"
        );
        let kept = "“Zoë” — naïve 😀 #*<&$\\@ \u{200d}\u{ad}\u{a0}";
        assert!(matches!(clean(kept), Cow::Borrowed(text) if text == kept));
    }

    #[test]
    fn paragraphs_without_text_are_left_out() {
        let blocks = blocks(&[
            paragraph(" \u{1}"),
            Block::Text(vec![]),
            Block::Break,
            Block::Text(vec![plain("a"), plain(""), plain("b")]),
        ]);
        assert_eq!(blocks, [Block::Break, paragraph("ab")]);
    }
}
