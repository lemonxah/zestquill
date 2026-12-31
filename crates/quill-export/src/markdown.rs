use crate::book::{Block, Look, Manuscript, Run};
use crate::pdf::byline;
use crate::wish::Wish;
use crate::words;

const SMALL: &str = "<span style=\"font-variant: small-caps\">";

struct Page {
    out: String,
    start: usize,
}

fn is_free(c: Option<char>) -> bool {
    c.is_none_or(|c| c.is_whitespace() || c.is_ascii_punctuation() || "“”‘’„‚«»—–…".contains(c))
}

fn can_star(before: Option<char>, text: &str, after: Option<char>) -> bool {
    let (Some(first), Some(last)) = (text.chars().next(), text.chars().next_back()) else {
        return false;
    };
    let is_filled = !first.is_whitespace() && !last.is_whitespace();
    let opens = first.is_alphanumeric() || is_free(before);
    let closes = last.is_alphanumeric() || is_free(after);
    is_filled && opens && closes && before != Some('*') && after != Some('*')
}

impl Page {
    fn new() -> Self {
        Self {
            out: String::new(),
            start: 0,
        }
    }

    fn open(&mut self) {
        if !self.out.is_empty() {
            self.out.push_str("\n\n");
        }
        self.start = self.out.len();
    }

    fn line(&mut self, before: &str, text: &str) {
        if text.is_empty() {
            return;
        }
        self.open();
        self.out.push_str(before);
        self.text(text, true);
    }

    fn is_line_start(&self) -> bool {
        let line = &self.out[self.start..];
        let line = line.rsplit('\n').next().unwrap_or_default();
        line.chars().all(|c| c.is_ascii_digit())
    }

    fn text(&mut self, text: &str, is_end: bool) {
        let mut all = text.chars().peekable();
        while let Some(c) = all.next() {
            let next = all.peek().copied();
            let is_blank_start = self.out.len() == self.start || self.out.ends_with('\n');
            let is_last = next.map_or(is_end, |c| c == '\n');
            match c {
                '\n' if next.is_none() && is_end => self.out.push_str("<br>"),
                '\n' => self.out.push_str("\\\n"),
                '\\' | '`' | '*' | '_' | '[' | ']' | '<' | '>' | '~' | '$' | '|' | '^' => {
                    self.out.push('\\');
                    self.out.push(c);
                }
                '&' if next.is_some_and(|c| c == '#' || c.is_alphanumeric()) || next.is_none() => {
                    self.out.push_str("\\&");
                }
                '#' | '+' | '-' | '=' | ':' | '.' | ')' if self.is_line_start() => {
                    self.out.push('\\');
                    self.out.push(c);
                }
                ' ' | '\t' if is_blank_start || is_last => {
                    self.out.push_str(if c == ' ' { "&#32;" } else { "&#9;" });
                }
                _ => self.out.push(c),
            }
        }
    }

    fn runs(&mut self, runs: &[Run]) {
        for (at, run) in runs.iter().enumerate() {
            let is_end = at + 1 == runs.len();
            let look = run.look;
            let before = self.out[self.start..].chars().next_back();
            let after = runs.get(at + 1).and_then(|run| {
                let is_plain = run.look == Look::default();
                if is_plain {
                    run.text.chars().next()
                } else {
                    Some('*')
                }
            });
            let is_simple = look.is_italic != look.is_bold && !look.is_small;
            let has_line = run.text.contains('\n');
            let is_starred = is_simple && !has_line && can_star(before, &run.text, after);
            let mut marks = vec![
                (look.is_small, SMALL, "</span>"),
                (look.is_bold, "<strong>", "</strong>"),
                (look.is_italic, "<em>", "</em>"),
            ];
            if is_starred {
                let star = if look.is_bold { "**" } else { "*" };
                marks = vec![(true, star, star)];
            }
            marks.retain(|(is_on, ..)| *is_on);
            for (_, open, _) in &marks {
                self.out.push_str(open);
            }
            self.text(&run.text, is_end);
            for (_, _, close) in marks.iter().rev() {
                self.out.push_str(close);
            }
        }
    }

    fn blocks(&mut self, blocks: &[Block]) {
        for block in blocks {
            self.open();
            match block {
                Block::Text(runs) => self.runs(runs),
                Block::Break => self.out.push_str("* * *"),
            }
        }
    }
}

pub fn write(book: &Manuscript, wish: &Wish) -> String {
    let front = &book.front;
    let own = words::of(&front.language);
    let mut page = Page::new();
    page.line("# ", &front.title);
    page.line("", &front.subtitle);
    page.line("", &byline(&front.author, &front.language));
    page.line("", &front.series);
    page.line("", &front.publisher);
    page.blocks(&front.copyright);
    page.blocks(&front.dedication);
    page.blocks(&front.epigraph);
    for sheet in &book.chapters {
        let label = words::label(sheet.number, wish.numbers, &front.language);
        page.line("## ", &words::name(&label, &sheet.title));
        page.blocks(&sheet.blocks);
    }
    if !front.about.is_empty() {
        page.line("## ", own.about);
        page.blocks(&front.about);
    }
    page.out.push('\n');
    page.out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::book::{Look, Sheet, paragraph, plain};
    use proptest::prelude::*;
    use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

    fn told(blocks: Vec<Block>) -> String {
        let mut page = Page::new();
        page.blocks(&blocks);
        page.out
    }

    fn run(text: &str, is_italic: bool, is_bold: bool) -> Run {
        let look = Look {
            is_italic,
            is_bold,
            is_small: false,
        };
        Run {
            text: text.into(),
            look,
        }
    }

    fn read(text: &str) -> Vec<Block> {
        let mut blocks = Vec::new();
        let mut look = Look::default();
        let mut runs: Vec<Run> = Vec::new();
        let put = crate::samples::add;
        let options = Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TABLES | Options::ENABLE_MATH;
        for event in Parser::new_ext(text, options) {
            match event {
                Event::Start(Tag::Paragraph) => {}
                Event::End(TagEnd::Paragraph) => {
                    blocks.push(Block::Text(std::mem::take(&mut runs)));
                }
                Event::Text(text) => put(&mut runs, &text, look),
                Event::HardBreak => put(&mut runs, "\n", look),
                Event::Start(Tag::Emphasis) => look.is_italic = true,
                Event::End(TagEnd::Emphasis) => look.is_italic = false,
                Event::Start(Tag::Strong) => look.is_bold = true,
                Event::End(TagEnd::Strong) => look.is_bold = false,
                Event::InlineHtml(tag) => match &*tag {
                    "<br>" => put(&mut runs, "\n", look),
                    "<em>" => look.is_italic = true,
                    "</em>" => look.is_italic = false,
                    "<strong>" => look.is_bold = true,
                    "</strong>" => look.is_bold = false,
                    SMALL => look.is_small = true,
                    "</span>" => look.is_small = false,
                    other => panic!("{other}"),
                },
                Event::Rule => blocks.push(Block::Break),
                other => panic!("{other:?} in {text:?}"),
            }
        }
        blocks
    }

    #[test]
    fn simple_text_stays_readable() {
        let blocks = vec![
            Block::Text(vec![
                plain("She said “"),
                run("no", true, false),
                plain("” - and "),
                run("left", false, true),
                plain("."),
            ]),
            Block::Break,
            paragraph("1984. A year & more (again)."),
        ];
        let expected = "She said “*no*” - and **left**.\n\n* * *\n\n1984\\. A year & more (again).";
        assert_eq!(told(blocks), expected);
    }

    #[test]
    fn chapters_have_headings() {
        let sheet = |number, title: &str| Sheet {
            number,
            title: title.into(),
            ..Sheet::default()
        };
        let mut book = Manuscript {
            chapters: vec![sheet(Some(1), "#1 *star*"), sheet(None, "Coda")],
            ..Manuscript::default()
        };
        book.front.title = "Salt".into();
        book.front.author = "Mara Venn".into();
        let wish = Wish::new(crate::Format::Markdown);
        let expected = "# Salt\n\nby Mara Venn\n\n## Chapter 1: #1 \\*star\\*\n\n## Coda\n";
        assert_eq!(write(&book, &wish), expected);
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(4000))]
        #[test]
        fn markdown_gives_the_same_text_back(blocks in crate::samples::blocks()) {
            let blocks = crate::samples::prepared(blocks);
            let text = told(blocks.clone());
            prop_assert_eq!(read(&text), blocks, "{}", text);
        }
    }
}
