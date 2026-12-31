use quill_book::front::blocks;
use quill_export::{
    Face, Format, Front, Manuscript, Mark, Numbers, Paper, Script, Sheet, Start, Trim, Wish, Work,
    export,
};
use std::path::PathBuf;

const TEXT: &str = include_str!("lamp.txt");

fn book(cover: Option<PathBuf>) -> Manuscript {
    let mut book = Manuscript::default();
    let mut number = 0;
    for part in TEXT.split("\n@") {
        let (head, text) = part.split_once('\n').unwrap_or((part, ""));
        let (kind, name) = head
            .trim_start_matches('@')
            .split_once(' ')
            .unwrap_or((head, ""));
        let front: &mut Front = &mut book.front;
        match kind {
            "title" => front.title = name.into(),
            "subtitle" => front.subtitle = name.into(),
            "author" => front.author = name.into(),
            "language" => front.language = name.into(),
            "series" => front.series = name.into(),
            "publisher" => front.publisher = name.into(),
            "year" => front.year = name.into(),
            "copyright" => front.copyright = blocks(text),
            "dedication" => front.dedication = blocks(text),
            "epigraph" => front.epigraph = blocks(text),
            "about" => front.about = blocks(text),
            _ => {
                let is_plain = kind == "plain";
                number += u32::from(!is_plain);
                book.chapters.push(Sheet {
                    id: book.chapters.len() as u32 + 1,
                    title: name.into(),
                    number: (!is_plain).then_some(number),
                    blocks: blocks(text),
                });
            }
        }
    }
    book.front.cover = cover;
    book
}

fn wishes() -> Vec<(&'static str, Wish)> {
    let (script, paper) = (Script::Times, Paper::A4);
    let print = |trim, face, is_right| Format::Print {
        trim,
        face,
        is_right,
    };
    let own = |format, start, mark| Wish {
        numbers: Numbers::ChapterWord,
        start,
        mark,
        contact: "Renée Marlowe-Quist\n1 Example Street\nExample Town\nrenee@example.org".into(),
        ..Wish::new(format)
    };
    let (small, drop) = (Start::SmallCapitals, Start::DropCapital);
    let (stars, ornament) = (Mark::Stars, Mark::Ornament);
    vec![
        ("ebook", own(Format::Epub, small, stars)),
        (
            "print-5.5x8.5-garamond",
            own(print(Trim::Digest, Face::Garamond, true), drop, stars),
        ),
        (
            "print-5x8-libertinus",
            own(print(Trim::Small, Face::Libertinus, true), small, ornament),
        ),
        (
            "print-6x9-source",
            own(print(Trim::Trade, Face::Source, false), small, stars),
        ),
        (
            "screen",
            own(
                Format::Screen {
                    face: Face::Garamond,
                },
                drop,
                stars,
            ),
        ),
        (
            "submission",
            own(Format::Submission { script, paper }, small, stars),
        ),
        (
            "submission-word",
            own(Format::WordSubmission { script, paper }, small, stars),
        ),
        ("word", own(Format::Word(paper), small, stars)),
        (
            "opendocument",
            own(Format::OpenDocument(paper), small, stars),
        ),
        ("page", own(Format::Html, drop, stars)),
        ("text", own(Format::Markdown, small, stars)),
        ("plain", own(Format::Text, small, stars)),
    ]
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut words = std::env::args_os().skip(1).map(PathBuf::from);
    let folder = words.next().ok_or("samples FOLDER [COVER]")?;
    let book = book(words.next());
    std::fs::create_dir_all(&folder)?;
    for (name, wish) in wishes() {
        let path = folder.join(format!("{name}.{}", wish.format.ending()));
        let done = export(&book, &wish, &path, &Work::default())?;
        println!("{} {:?}", done.path.display(), done.pages);
        for note in done.notes {
            println!("  {note}");
        }
    }
    Ok(())
}
