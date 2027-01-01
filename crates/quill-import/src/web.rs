use crate::marks::{Mark, Marks};
use crate::paper::{Paper, Writer};

const SKIPPED: [&str; 12] = [
    "script", "style", "head", "noscript", "template", "svg", "math", "iframe", "object", "select",
    "textarea", "nav",
];
const BLOCKS: [&str; 24] = [
    "p",
    "div",
    "section",
    "article",
    "main",
    "header",
    "footer",
    "aside",
    "blockquote",
    "pre",
    "ul",
    "ol",
    "dl",
    "dt",
    "dd",
    "figure",
    "figcaption",
    "hr",
    "address",
    "body",
    "form",
    "fieldset",
    "details",
    "summary",
];

fn level(name: &str) -> Option<u8> {
    let number = name.strip_prefix('h')?.parse().ok()?;
    (1..=6).contains(&number).then_some(number)
}

fn flat(text: &str) -> String {
    text.replace('\n', " ")
}

pub fn read(text: &str) -> Paper {
    let mut writer = Writer::default();
    let mut marks = Marks::new(text);
    let mut is_kept = false;
    while let Some(mark) = marks.next() {
        match mark {
            Mark::Text(text) if is_kept => writer.text(&text),
            Mark::Text(text) => writer.text(&flat(&text)),
            Mark::Open { name, is_empty, .. } => {
                let name = name.to_ascii_lowercase();
                match name.as_str() {
                    name if SKIPPED.contains(&name) && !is_empty => marks.leave(name),
                    "br" => writer.text("\n"),
                    "li" => writer.item(),
                    "table" => writer.table(),
                    name => {
                        if let Some(level) = level(name) {
                            writer.head(level);
                        } else if BLOCKS.contains(&name) {
                            writer.end();
                            is_kept = name == "pre" || is_kept;
                        }
                    }
                }
            }
            Mark::Close(name) => {
                let name = name.to_ascii_lowercase();
                match name.as_str() {
                    "td" | "th" => writer.cell(),
                    "tr" => writer.row(),
                    "table" => writer.end_table(),
                    name => {
                        is_kept &= name != "pre";
                        if level(name).is_some() || name == "li" || BLOCKS.contains(&name) {
                            writer.end();
                        }
                    }
                }
            }
        }
    }
    writer.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_web_page_is_read_without_its_programs() {
        let text = "<!DOCTYPE html><html><head><title>x</title><style>p{}</style></head><body><nav>menu</nav>\
            <h1>The\n Marsh</h1><p>It is <b>wet</b> &amp; cold.<br>Always.</p><script>if (a<b) {}</script>\
            <ul><li>Ilse</li><li><p>Corin</p></li></ul><img src=\"https://a.example/x.png\">\
            <table><tr><th>Name</th><th>Job</th></tr><tr><td>Ilse</td><td><p>maps</p></td></tr></table>end";
        assert_eq!(
            read(text).page(),
            "# The Marsh\n\nIt is wet & cold.\n\nAlways.\n\n- Ilse\n- Corin\n\nName: Ilse; Job: maps\n\nend"
        );
    }

    #[test]
    fn a_broken_page_gives_what_is_there() {
        assert_eq!(
            read("<p>One<p>Two</div></td><h2>Three").page(),
            "One\n\nTwo\n\n## Three"
        );
        assert_eq!(read("<script>never ends").page(), "");
        assert_eq!(read("<table><tr><td>a").page(), "a");
    }
}
