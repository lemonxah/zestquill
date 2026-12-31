use super::*;
use crate::book::{Block, Sheet, Told, paragraph, plain};
use crate::samples;
use crate::wish::{Format, Numbers};
use proptest::prelude::*;
use typst::layout::{Frame, FrameItem};

fn letters(frame: &Frame, (from, to): (f64, f64), at: f64, out: &mut String) {
    for (place, item) in frame.items() {
        let at = at + place.y.to_pt();
        match item {
            FrameItem::Group(group) => letters(&group.frame, (from, to), at, out),
            FrameItem::Text(text) if (from..to).contains(&at) => out.push_str(&text.text),
            _ => {}
        }
    }
}

fn told(document: &PagedDocument, page: &Page) -> String {
    let mut out = String::new();
    let range = (
        f64::from(page.top) - 1.0,
        f64::from(page.high - page.bottom) + 1.0,
    );
    for one in document.pages() {
        letters(&one.frame, range, 0.0, &mut out);
    }
    out
}

fn bare(text: &str) -> String {
    let is_kept = |c: &char| {
        !c.is_whitespace() && !matches!(c, '-' | '\u{2010}' | '\u{ad}' | '\u{200b}' | '\u{200d}')
    };
    text.chars().filter(is_kept).collect()
}

fn expected(book: &Manuscript) -> String {
    let blocks = book.chapters.iter().flat_map(|sheet| &sheet.blocks);
    let all = blocks.map(|block| match block {
        Block::Text(_) => block.text(),
        Block::Break => STARS.to_owned(),
    });
    bare(&all.collect::<String>())
}

fn has_other_direction(text: &str) -> bool {
    text.chars().any(|c| matches!(c, '\u{590}'..='\u{8ff}'))
}

fn sorted(text: &str) -> Vec<char> {
    let mut all: Vec<char> = text.chars().collect();
    all.sort_unstable();
    all
}

fn plain_wish(start: Start) -> Wish {
    Wish {
        numbers: Numbers::None,
        start,
        has_contents: false,
        ..Wish::new(Format::Text)
    }
}

fn chapters(all: Vec<Vec<Block>>) -> Manuscript {
    let sheets = all.into_iter().map(|blocks| Sheet {
        blocks,
        ..Sheet::default()
    });
    let book = Manuscript {
        chapters: sheets.collect(),
        ..Manuscript::default()
    };
    crate::text::prepared(&book)
}

fn check(book: &Manuscript, start: Start) {
    let wish = plain_wish(start);
    let work = Work::default();
    let job = Job {
        book,
        wish: &wish,
        work: &work,
    };
    let page = Page::print(Trim::Digest, Face::Garamond, 30);
    let (document, _) = job
        .print(Trim::Digest, Face::Garamond, false)
        .expect("pages");
    let (told, expected) = (bare(&told(&document, &page)), expected(book));
    if has_other_direction(&expected) {
        assert_eq!(sorted(&told), sorted(&expected));
    } else {
        assert_eq!(told, expected);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]
    #[test]
    fn pages_hold_the_text_exactly(
        all in prop::collection::vec(samples::signed_blocks(), 1..4),
        start in prop::sample::select(vec![Start::Plain, Start::SmallCapitals, Start::DropCapital]),
    ) {
        check(&chapters(all), start);
    }
}

#[test]
fn a_very_long_paragraph_and_an_empty_chapter_are_laid_out() {
    let long = "The tide went out and it did not come back. ".repeat(4000);
    let word = "a".repeat(5000);
    let all = vec![vec![paragraph(long)], vec![], vec![paragraph(word)], vec![]];
    for start in [Start::SmallCapitals, Start::DropCapital] {
        check(&chapters(all.clone()), start);
    }
}

#[test]
fn a_verse_keeps_every_line() {
    let many = "a line of a song\n".repeat(90);
    let all = [
        "one\ntwo\n\n\nthree",
        "\none\ntwo",
        "one\ntwo\n",
        "# one\n\n* two\n$ three",
        many.as_str(),
    ];
    let blocks = all.iter().map(|text| paragraph(*text)).collect();
    check(&chapters(vec![blocks]), Start::DropCapital);
}

#[test]
fn a_text_with_many_signs_and_an_emoji_is_laid_out() {
    let mut first = plain("bhttp://a.b/c?d=e&f=g#$#########d#");
    first.look.is_bold = true;
    let more = "“\\ ](x)é GiI@word<br>WNTOYo   &#32;Ł~Łyt❤\u{fe0f}* --—$worde\u{301}--y_ *=’    \
                &#let x %A/* lq1.1.ß  }TbTgM\\n KKb-<!--`\u{200d}// wluiKPLn==#é@book  $😀 \
                e\u{301}_  eezxaml ";
    let all = vec![vec![Block::Text(vec![first, plain(more)])]];
    check(&chapters(all), Start::DropCapital);
}

#[test]
fn a_book_without_anything_still_becomes_a_file() {
    let (book, work) = (Manuscript::default(), Work::default());
    let wish = Wish::new(Format::Text);
    let pages = print(&book, &wish, (Trim::A5, Face::Source, true), &work).expect("pages");
    assert!(pages.data.starts_with(b"%PDF"));
    let pages = screen(&book, &wish, (Face::Libertinus, None), &work).expect("pages");
    assert!(pages.data.starts_with(b"%PDF"));
    let own = (Script::Courier, Paper::Letter);
    let pages = submission(&book, &wish, own, &work).expect("pages");
    assert!(pages.data.starts_with(b"%PDF"));
}

fn novel(count: usize) -> Manuscript {
    let text = "The tide went out over the flats, and Mara counted the boats that were left. ";
    let blocks = |at: usize| vec![paragraph(text.repeat(5)); 18 + 4 * (at % 3)];
    let mut book = chapters((0..count).map(blocks).collect());
    for (at, sheet) in book.chapters.iter_mut().enumerate() {
        sheet.number = Some(at as u32 + 1);
        sheet.title = "The Flats".into();
    }
    book.front.title = "Salt".into();
    book.front.author = "Mara Venn".into();
    book
}

#[test]
fn chapters_begin_on_right_pages_when_wished() {
    let book = novel(5);
    let wish = Wish::new(Format::Text);
    let work = Work::default();
    let job = Job {
        book: &book,
        wish: &wish,
        work: &work,
    };
    let opens = |is_right: bool| {
        let (document, _) = job
            .print(Trim::Small, Face::Garamond, is_right)
            .expect("pages");
        let page = Page::print(Trim::Small, Face::Garamond, 40);
        let range = (f64::from(page.top), f64::from(page.high));
        let texts = document.pages().iter().map(|one| {
            let mut out = String::new();
            letters(&one.frame, range, 0.0, &mut out);
            out
        });
        let all: Vec<String> = texts.collect();
        let found = all
            .iter()
            .enumerate()
            .skip(5)
            .filter(|(_, text)| text.contains("The Flats"));
        found.map(|(at, _)| at + 1).collect::<Vec<_>>()
    };
    let right = opens(true);
    assert_eq!(right.len(), 5);
    assert!(right.iter().all(|page| page % 2 == 1), "{right:?}");
    let any = opens(false);
    assert_eq!(any.len(), 5);
    assert_eq!(any[0] % 2, 1);
    assert!(any.iter().any(|page| page % 2 == 0), "{any:?}");
}

#[test]
fn the_inner_margin_fits_the_number_of_pages() {
    for count in [3, 26, 60] {
        let (book, work) = (novel(count), Work::default());
        let wish = Wish::new(Format::Text);
        let job = Job {
            book: &book,
            wish: &wish,
            work: &work,
        };
        let (document, _) = job
            .print(Trim::Small, Face::Garamond, false)
            .expect("pages");
        let pages = document.pages().len();
        let needed = f64::from(paper::least_inside(pages) * paper::POINTS);
        let first = document.pages().iter().skip(8).step_by(2);
        for page in first.take(6) {
            let mut left = f64::MAX;
            edge(&page.frame, 0.0, &mut left);
            assert!(left >= needed, "{pages} pages: {left} < {needed}");
        }
    }
}

fn edge(frame: &Frame, at: f64, left: &mut f64) {
    for (place, item) in frame.items() {
        let at = at + place.x.to_pt();
        match item {
            FrameItem::Group(group) => edge(&group.frame, at, left),
            FrameItem::Text(_) => *left = left.min(at),
            _ => {}
        }
    }
}

#[test]
fn a_stop_ends_the_layout() {
    let (book, work) = (novel(60), Work::default());
    let wish = Wish::new(Format::Text);
    let stopper = work.clone();
    let waiting = std::thread::spawn(move || {
        while stopper.part() < 0.1 {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        stopper.stop();
        std::time::Instant::now()
    });
    let done = print(&book, &wish, (Trim::Digest, Face::Garamond, false), &work);
    let since = waiting.join().expect("the time").elapsed();
    assert!(matches!(done, Err(Fault::Stopped)));
    assert!(since.as_secs() < 5, "{since:?}");
}

#[test]
fn the_running_head_of_a_submission_is_short() {
    assert_eq!(running("Salt", "Mara Venn"), "Venn / Salt");
    let long = "The Long and Winding History of a Very Small Harbour";
    assert_eq!(running(long, "Mara Venn"), "Venn / The Long and Winding");
    assert_eq!(running("", ""), "");
    assert_eq!(byline("Mara Venn", "af"), "deur Mara Venn");
    assert_eq!(byline("", "af"), "");
}

#[test]
fn a_run_with_a_missing_letter_is_told() {
    let mut book = chapters(vec![vec![Block::Text(vec![plain("a\u{f8123}")])]]);
    book.front.title = "Salt".into();
    let wish = Wish::new(Format::Text);
    let done = print(
        &book,
        &wish,
        (Trim::A5, Face::Garamond, false),
        &Work::default(),
    );
    assert!(done.is_ok_and(|pages| pages.missing.contains(&'\u{f8123}')));
}

pub fn all_pages(book: &Manuscript, cover: Option<&Cover>) -> Vec<(&'static str, String)> {
    let (wish, work) = (Wish::new(Format::Text), Work::default());
    let job = Job {
        book,
        wish: &wish,
        work: &work,
    };
    let all = [
        ("print", job.print(Trim::Digest, Face::Garamond, true)),
        ("screen", job.screen(Face::Garamond, cover)),
        ("submission", job.submission(Script::Times, Paper::A4)),
    ];
    let told = |(name, done): (_, Result<(PagedDocument, Fonts), Fault>)| {
        let (mut document, _) = done.expect("pages");
        let mut text = format!("{:?}", document.info_mut());
        for page in document.pages() {
            letters(&page.frame, (f64::MIN, f64::MAX), 0.0, &mut text);
            text.push('\n');
        }
        (name, text)
    };
    all.into_iter().map(told).collect()
}
