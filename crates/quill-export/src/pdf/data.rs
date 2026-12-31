use crate::book::{Block, Look, Manuscript, Run, Told};
use crate::text;
use crate::wish::{Start, Wish};
use crate::words;
use serde_json::{Value, json};

const DROP_WORDS: usize = 70;

fn bits(look: Look) -> u8 {
    u8::from(look.is_italic) | u8::from(look.is_bold) << 1 | u8::from(look.is_small) << 2
}

fn shown(text: &str) -> String {
    text.replace('\t', "\u{2003}")
}

fn pieces(runs: &[Run]) -> Vec<Value> {
    let mut all = Vec::new();
    for run in runs {
        for (at, line) in run.text.split('\n').enumerate() {
            if at != 0 {
                all.push(Value::Null);
            }
            match bits(run.look) {
                _ if line.is_empty() => {}
                0 => all.push(json!(shown(line))),
                bits => all.push(json!([shown(line), bits])),
            }
        }
    }
    all
}

pub fn paragraphs(blocks: &[Block]) -> Value {
    let all = blocks.iter().map(|block| match block {
        Block::Text(runs) if text::is_verse(runs) => json!({ "verse": pieces(runs) }),
        Block::Text(runs) => json!(pieces(runs)),
        Block::Break => Value::Null,
    });
    all.collect()
}

fn into_words(runs: &[Run]) -> (Vec<Vec<Run>>, Vec<Run>) {
    let mut words = Vec::new();
    let mut rest = runs.to_vec();
    while words.len() < DROP_WORDS && !rest.is_empty() {
        let all: String = rest.iter().map(|run| run.text.as_str()).collect();
        let is_end = |(at, c): (usize, char)| (c == ' ' && at != 0).then_some(at + 1);
        let end = all.char_indices().find_map(is_end).unwrap_or(all.len());
        let (word, after) = text::split(&rest, end);
        words.push(word);
        rest = after;
    }
    (words, rest)
}

fn drop(runs: &[Run]) -> Option<Value> {
    let first = text::first_letter(runs)?;
    if runs.iter().any(|run| run.text.contains('\n')) {
        return None;
    }
    let (cap, after) = text::split(runs, first);
    let (words, rest) = into_words(&after);
    let words: Vec<_> = words.iter().map(|word| pieces(word)).collect();
    Some(json!({
        "cap": pieces(&cap),
        "words": words,
        "rest": pieces(&rest),
    }))
}

fn chapters(book: &Manuscript, wish: &Wish) -> Vec<Value> {
    let language = &book.front.language;
    let all = book.chapters.iter().map(|sheet| {
        let label = words::label(sheet.number, wish.numbers, language);
        let mut blocks = paragraphs(&sheet.blocks);
        let mut cap = Value::Null;
        if let Some(Block::Text(runs)) = sheet.blocks.first()
            && wish.start != Start::Plain
            && !text::is_verse(runs)
        {
            let runs = text::opened(runs);
            blocks[0] = json!(pieces(&runs));
            if wish.start == Start::DropCapital {
                cap = drop(&runs).unwrap_or_default();
            }
        }
        json!({
            "label": label,
            "title": sheet.title,
            "name": words::name(&label, &sheet.title),
            "drop": cap,
            "blocks": blocks,
        })
    });
    all.collect()
}

pub fn book(book: &Manuscript, wish: &Wish) -> Value {
    let front = &book.front;
    json!({
        "title": front.title,
        "subtitle": front.subtitle,
        "author": front.author,
        "series": front.series,
        "publisher": front.publisher,
        "copyright": paragraphs(&front.copyright),
        "dedication": paragraphs(&front.dedication),
        "epigraph": paragraphs(&front.epigraph),
        "about": paragraphs(&front.about),
        "chapters": chapters(book, wish),
    })
}

pub fn letters(book: &Manuscript) -> impl Iterator<Item = char> {
    let front = &book.front;
    let lines = [
        &front.title,
        &front.subtitle,
        &front.author,
        &front.series,
        &front.publisher,
    ];
    let titles = book.chapters.iter().map(|sheet| &sheet.title);
    let own = [
        &front.copyright,
        &front.dedication,
        &front.epigraph,
        &front.about,
    ];
    let blocks = own
        .into_iter()
        .chain(book.chapters.iter().map(|sheet| &sheet.blocks));
    let runs = blocks.flatten().flat_map(Block::runs).map(|run| &run.text);
    let lines = lines.into_iter().chain(titles);
    lines.chain(runs).flat_map(|text| text.chars())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::book::plain;

    #[test]
    fn a_run_becomes_text_with_its_look_and_line_breaks() {
        let look = Look {
            is_italic: true,
            is_small: true,
            ..Look::default()
        };
        let runs = [
            plain("#let x = $1$ \\ \"a\"\nb"),
            Run {
                text: "c".into(),
                look,
            },
        ];
        let expected = json!(["#let x = $1$ \\ \"a\"", null, "b", ["c", 5]]);
        assert_eq!(json!(pieces(&runs)), expected);
    }

    #[test]
    fn a_drop_capital_takes_the_first_letter_and_leaves_the_rest() {
        let runs = [plain("The boat came in at dusk. Nobody saw it.")];
        let told = drop(&text::opened(&runs));
        let told = told.unwrap_or_default();
        assert_eq!(told["cap"], json!([["T", 4]]));
        assert_eq!(told["words"][0], json!([["he ", 4]]));
        assert_eq!(told["words"][3], json!([["in", 4], " "]));
        assert_eq!(told["words"][4], json!(["at "]));
        assert_eq!(told["rest"], json!([]));
        assert!(drop(&[plain("“The boat”")]).is_none());
        assert!(drop(&[plain("A\nB")]).is_none());
        assert!(drop(&[]).is_none());
    }
}
