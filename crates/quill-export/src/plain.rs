use crate::book::{Block, Manuscript, Told};
use crate::pdf::byline;
use crate::wish::Wish;
use crate::words;

pub fn write(book: &Manuscript, wish: &Wish) -> String {
    let front = &book.front;
    let own = words::of(&front.language);
    let mut parts: Vec<String> = Vec::new();
    let mut add = |text: &str| {
        if !text.is_empty() {
            parts.push(text.to_owned());
        }
    };
    let told = |block: &Block| match block {
        Block::Text(_) => block.text(),
        Block::Break => "* * *".to_owned(),
    };
    add(&front.title);
    add(&front.subtitle);
    add(&byline(&front.author, &front.language));
    add(&front.series);
    add(&front.publisher);
    for block in front
        .copyright
        .iter()
        .chain(&front.dedication)
        .chain(&front.epigraph)
    {
        add(&told(block));
    }
    for sheet in &book.chapters {
        let label = words::label(sheet.number, wish.numbers, &front.language);
        add(&format!("\n{}", words::name(&label, &sheet.title)));
        for block in &sheet.blocks {
            add(&told(block));
        }
    }
    if !front.about.is_empty() {
        add(&format!("\n{}", own.about));
        for block in &front.about {
            add(&told(block));
        }
    }
    let mut out = parts.join("\n\n");
    out.push('\n');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::samples::{books, wishes};
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn plain_text_keeps_every_paragraph_in_order(book in books(), wish in wishes()) {
            let text = write(&book, &wish);
            let mut rest = text.as_str();
            for block in book.chapters.iter().flat_map(|sheet| &sheet.blocks) {
                let part = if *block == Block::Break { "* * *".to_owned() } else { block.text() };
                let part = format!("\n\n{part}\n");
                let found = rest.find(&part);
                prop_assert!(found.is_some(), "{part:?} in {text:?}");
                rest = &rest[found.unwrap_or(0) + part.len() - 1..];
            }
        }
    }
}
