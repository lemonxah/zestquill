use crate::book::{Block, Front, Manuscript, Run, Sheet};
use crate::text;
use crate::wish::{Mark, Start, Wish};
use crate::words;
use crate::xml;

const MOST_FILES: usize = 250;
const DROP_LETTERS: usize = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Title,
    Copyright,
    Dedication,
    Epigraph,
    Chapter,
    About,
}

pub struct Place {
    pub name: String,
    pub file: String,
    pub id: String,
}

pub struct Leaf {
    pub kind: Kind,
    pub file: String,
    pub text: String,
}

pub struct Leaves {
    pub all: Vec<Leaf>,
    pub places: Vec<Place>,
}

pub fn mark(mark: Mark) -> &'static str {
    match mark {
        Mark::Stars => "* * *",
        Mark::Ornament => "\u{2766}",
    }
}

fn opening(out: &mut String, runs: &[Run], start: Start) {
    let runs = match start {
        Start::Plain => runs.to_vec(),
        Start::SmallCapitals | Start::DropCapital => text::opened(runs),
    };
    let letters: usize = runs.iter().map(|run| run.text.chars().count()).sum();
    let is_dropped = start == Start::DropCapital && letters >= DROP_LETTERS;
    let first = text::first_letter(&runs).filter(|_| is_dropped);
    let Some(first) = first else {
        return xml::runs(out, &runs);
    };
    let (cap, rest) = text::split(&runs, first);
    out.push_str("<span class=\"drop\">");
    for run in &cap {
        xml::put(out, &run.text);
    }
    out.push_str("</span>");
    xml::runs(out, &rest);
}

pub fn blocks(out: &mut String, blocks: &[Block], wish: &Wish, has_start: bool) {
    let mut is_first = true;
    for (at, block) in blocks.iter().enumerate() {
        let Block::Text(runs) = block else {
            out.push_str("<p class=\"break\">");
            out.push_str(mark(wish.mark));
            out.push_str("</p>\n");
            is_first = true;
            continue;
        };
        let is_verse = text::is_verse(runs);
        out.push_str(match (is_verse, is_first) {
            (true, _) => "<p class=\"verse\">",
            (false, true) => "<p class=\"first\">",
            (false, false) => "<p>",
        });
        if at == 0 && has_start && !is_verse {
            opening(out, runs, wish.start);
        } else {
            xml::runs(out, runs);
        }
        out.push_str("</p>\n");
        is_first = is_verse;
    }
}

pub fn heading(label: &str, title: &str) -> String {
    let label = xml::safe(label);
    let title = xml::safe(title);
    match (label.is_empty(), title.is_empty()) {
        (true, true) => String::new(),
        (true, false) => format!("<h1>{title}</h1>\n"),
        (false, true) => format!("<h1><span class=\"label\">{label}</span></h1>\n"),
        (false, false) => {
            format!("<h1><span class=\"label\">{label}</span><br/>{title}</h1>\n")
        }
    }
}

pub fn page(front: &Front, name: &str, body: &str) -> String {
    let tag = words::tag(&front.language);
    let name = xml::safe(if name.is_empty() { "* * *" } else { name });
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE html>\n\
         <html xmlns=\"http://www.w3.org/1999/xhtml\" \
         xmlns:epub=\"http://www.idpf.org/2007/ops\" lang=\"{tag}\" xml:lang=\"{tag}\">\n\
         <head>\n<meta charset=\"utf-8\"/>\n<title>{name}</title>\n\
         <link rel=\"stylesheet\" type=\"text/css\" href=\"style.css\"/>\n</head>\n\
         <body>\n{body}</body>\n</html>\n"
    )
}

pub fn title(front: &Front) -> String {
    let lines = [
        ("subtitle", &front.subtitle),
        ("author", &front.author),
        ("house", &front.series),
        ("house", &front.publisher),
    ];
    let mut out = heading("", &front.title);
    for (class, line) in lines.iter().filter(|(_, line)| !line.is_empty()) {
        out.push_str(&format!("<p class=\"{class}\">{}</p>\n", xml::safe(line)));
    }
    out
}

fn chapter(sheet: &Sheet, at: usize, wish: &Wish, front: &Front) -> (String, String) {
    let label = words::label(sheet.number, wish.numbers, &front.language);
    let name = words::name(&label, &sheet.title);
    let class = if at == 0 { "" } else { " class=\"next\"" };
    let mut out = format!(
        "<section epub:type=\"chapter\" role=\"doc-chapter\" aria-label=\"{}\" \
         id=\"chapter-{}\"{class}>\n{}",
        xml::safe(&name),
        at + 1,
        heading(&label, &sheet.title),
    );
    blocks(&mut out, &sheet.blocks, wish, true);
    out.push_str("</section>\n");
    (name, out)
}

impl Leaves {
    pub fn new(book: &Manuscript, wish: &Wish) -> Self {
        let front = &book.front;
        let own = words::of(&front.language);
        let mut leaves = Self {
            all: Vec::new(),
            places: Vec::new(),
        };
        let body = format!(
            "<section epub:type=\"titlepage\" class=\"title\">\n{}</section>\n",
            title(front)
        );
        leaves.add(Kind::Title, "title.xhtml", page(front, &front.title, &body));
        let parts = [
            (
                Kind::Copyright,
                "copyright-page",
                "copyright",
                &front.copyright,
            ),
            (
                Kind::Dedication,
                "dedication",
                "dedication",
                &front.dedication,
            ),
            (Kind::Epigraph, "epigraph", "epigraph", &front.epigraph),
        ];
        for (kind, epub, name, all) in parts {
            if all.is_empty() {
                continue;
            }
            let mut body = format!("<section epub:type=\"{epub}\" class=\"{name}\">\n");
            blocks(&mut body, all, wish, false);
            body.push_str("</section>\n");
            leaves.add(
                kind,
                &format!("{name}.xhtml"),
                page(front, &front.title, &body),
            );
        }
        leaves.add_chapters(book, wish);
        if !front.about.is_empty() {
            let mut body = format!(
                "<section class=\"about\" id=\"about\">\n<h1>{}</h1>\n",
                xml::safe(own.about)
            );
            blocks(&mut body, &front.about, wish, false);
            body.push_str("</section>\n");
            leaves.add(Kind::About, "about.xhtml", page(front, own.about, &body));
            leaves.places.push(Place {
                name: own.about.to_owned(),
                file: "about.xhtml".to_owned(),
                id: "about".to_owned(),
            });
        }
        leaves
    }

    fn add(&mut self, kind: Kind, file: &str, text: String) {
        self.all.push(Leaf {
            kind,
            file: file.to_owned(),
            text,
        });
    }

    fn add_chapters(&mut self, book: &Manuscript, wish: &Wish) {
        let in_file = book.chapters.len().div_ceil(MOST_FILES).max(1);
        for (group, sheets) in book.chapters.chunks(in_file).enumerate() {
            let file = format!("chapter-{:03}.xhtml", group + 1);
            let (mut body, mut names) = (String::new(), Vec::new());
            for (at, sheet) in sheets.iter().enumerate() {
                let at = group * in_file + at;
                let (name, text) = chapter(sheet, at, wish, &book.front);
                body.push_str(&text);
                self.places.push(Place {
                    name: name.clone(),
                    file: file.clone(),
                    id: format!("chapter-{}", at + 1),
                });
                names.push(name);
            }
            let name = names.first().map_or("", String::as_str);
            self.add(Kind::Chapter, &file, page(&book.front, name, &body));
        }
    }
}
