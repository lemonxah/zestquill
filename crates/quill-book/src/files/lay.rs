use super::form::{Loose, full, page, slug, table, whole};
use super::{FORMAT, Files, tree};
use crate::book::{Book, Piece, Voices, Writers};
use crate::cast::Stage;
use crate::chapters::Sum;
use crate::chats::Chat;
use crate::front::Matter;
use crate::genre::Genre;
use crate::mark::Shown;
use crate::notes::Kind;
use crate::way::Way;
use crate::words::short;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use toml::{Table, Value};

const LAST: usize = 160;

pub const EXPORT: &str = "export.json";
pub const TIMELINE: &str = "timeline.json";
pub const SPELLING: &str = "spelling.json";
pub const CLEARED: &str = "checked.json";
pub const ASKED: &str = "asked.json";
pub const TAKEN: &str = "taken.json";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Row {
    pub id: u32,
    pub title: String,
    pub file: String,
    pub is_plain: bool,
    pub is_out: bool,
    pub is_proposed: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Head {
    pub format: u32,
    pub key: String,
    pub title: String,
    pub subtitle: String,
    pub author: String,
    pub language: String,
    pub made: u64,
    pub changed: u64,
    pub words: usize,
    pub last: String,
    pub is_archived: bool,
    pub is_adult: bool,
    pub is_private: bool,
    pub has_open_secrets: bool,
    pub dress: String,
    pub goal: u32,
    pub now: u32,
    pub sections: Vec<String>,
    pub uses: Vec<String>,
    pub way: Way,
    pub writers: Writers,
    pub voices: Voices,
    pub genre: Genre,
    pub matter: Matter,
    pub chapters: Vec<Row>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Told {
    pub pieces: Vec<Arc<Piece>>,
    pub sums: Vec<Sum>,
    pub tail: String,
    #[serde(flatten)]
    pub more: Loose,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rest {
    pub next: u32,
    pub place: String,
    pub cast: Vec<String>,
    pub notes: Vec<u32>,
    pub draft: String,
    pub refused: Vec<String>,
    pub used: Vec<usize>,
    pub kept: Vec<(u32, Stage)>,
    #[serde(flatten)]
    pub more: Loose,
}

pub fn folder(kind: Kind) -> &'static str {
    match kind {
        Kind::Event | Kind::Minor => "events",
        Kind::Main | Kind::Side | Kind::Promise => "lines",
        Kind::Style | Kind::Research | Kind::Own => "notes",
        _ => "world",
    }
}

fn free(files: &Files, folder: &str, name: &str, other: &str) -> String {
    let slug = slug(name);
    let slug = if slug.is_empty() {
        other.to_owned()
    } else {
        slug
    };
    let mut path = format!("{folder}/{slug}.md");
    let mut count = 2;
    while files.contains_key(&path) || path == "notes/ideas.md" {
        path = format!("{folder}/{slug}-{count}.md");
        count += 1;
    }
    path
}

fn json<T: Serialize>(value: &T) -> Vec<u8> {
    let mut bytes = serde_json::to_vec_pretty(value).unwrap_or_default();
    bytes.push(b'\n');
    bytes
}

pub fn chat(chat: &Chat) -> String {
    let mut head = Table::new();
    head.insert("id".into(), Value::from(i64::from(chat.id)));
    head.insert("title".into(), Value::from(chat.title.as_str()));
    head.insert("is_named".into(), Value::from(chat.is_named));
    head.insert("changed".into(), Value::from(chat.changed as i64));
    if !chat.draft.is_empty() {
        head.insert("draft".into(), Value::from(chat.draft.as_str()));
    }
    let mut extra = Vec::new();
    let mut body = String::new();
    for piece in &chat.pieces {
        let who = match piece.by {
            crate::By::Writer => "Writer",
            crate::By::Mate => "Partner",
        };
        body.push_str(&format!("### {who} {}\n\n", piece.id));
        for line in piece.text.lines() {
            let is_mark = line.trim_start_matches('\\').starts_with("### ");
            body.push_str(if is_mark { "\\" } else { "" });
            body.push_str(line);
            body.push('\n');
        }
        body.push('\n');
        let mut own = table(&Piece {
            text: String::new(),
            by: crate::By::Writer,
            is_read: false,
            ..Piece::clone(piece)
        });
        if own.len() > 1 {
            own.insert("id".into(), Value::from(i64::from(piece.id)));
            extra.push(Value::Table(own));
        }
    }
    if !extra.is_empty() {
        head.insert("pieces".into(), Value::Array(extra));
    }
    whole(&chat.more.join(head, &Table::new()), body.trim_end())
}

pub fn head(book: &Book) -> Head {
    let last = book.pieces.last().map_or("", |piece| &piece.text);
    let last = last.trim().rsplit('\n').next().unwrap_or("");
    Head {
        format: FORMAT,
        key: book.key.clone(),
        title: book.title.clone(),
        subtitle: book.subtitle.clone(),
        author: book.author.clone(),
        language: book.language.clone(),
        made: book.made,
        changed: book.changed,
        words: book.words(),
        last: short(&Shown::of(last).text, LAST),
        is_archived: book.is_archived,
        is_adult: book.is_adult,
        is_private: book.is_private,
        has_open_secrets: book.has_open_secrets,
        dress: book.dress.clone(),
        goal: book.goal,
        now: book.now,
        sections: book.sections.clone(),
        uses: book.uses.clone(),
        way: book.way,
        writers: book.writers.clone(),
        voices: book.voices.clone(),
        genre: book.genre.clone(),
        matter: book.matter.clone(),
        chapters: Vec::new(),
    }
}

fn chapters(book: &Book, files: &mut Files) -> Vec<Row> {
    let mut rows = Vec::new();
    for (place, chapter) in book.chapters.iter().enumerate() {
        let slug = slug(&chapter.title);
        let slug = if slug.is_empty() {
            "chapter".to_owned()
        } else {
            slug
        };
        let file = format!("{:02}-{slug}.md", place + 1);
        let mut own = Table::new();
        own.insert("id".into(), Value::from(i64::from(chapter.id)));
        own.insert("title".into(), Value::from(chapter.title.as_str()));
        let text = whole(
            &chapter.more.join(own, &Table::new()),
            &book.text(chapter.id),
        );
        files.insert(format!("chapters/{file}"), text.into_bytes());
        let told = Told {
            pieces: book.pieces[book.range(chapter.id)].to_vec(),
            sums: chapter.sums.clone(),
            tail: chapter.tail.clone(),
            more: chapter.told.clone(),
        };
        files.insert(format!("chats/chapter-{}.json", chapter.id), json(&told));
        rows.push(Row {
            id: chapter.id,
            title: chapter.title.clone(),
            file,
            is_plain: chapter.is_plain,
            is_out: chapter.is_out,
            is_proposed: chapter.is_proposed,
        });
    }
    rows
}

fn head_text(book: &Book, head: &Head) -> String {
    let is_plain = book.more.is_empty() && book.chapters.iter().all(|own| own.listed.is_empty());
    let text = if is_plain {
        toml::to_string_pretty(head)
    } else {
        toml::to_string_pretty(&listed(book, head))
    };
    text.unwrap_or_default()
}

fn listed(book: &Book, head: &Head) -> Table {
    let mut whole = book.more.join(full(head), &full(&Head::default()));
    if let Some(Value::Array(rows)) = whole.get_mut("chapters") {
        let first = full(&Row::default());
        for (row, chapter) in rows.iter_mut().zip(&book.chapters) {
            if let Value::Table(own) = row {
                *own = chapter.listed.join(std::mem::take(own), &first);
            }
        }
    }
    whole
}

pub fn render(book: &Book, name: &str) -> Files {
    let mut files = Files::new();
    let head = Head {
        chapters: chapters(book, &mut files),
        ..head(book)
    };
    let text = head_text(book, &head);
    files.insert(name.to_owned(), text.into_bytes());
    if !book.idea.is_empty() {
        files.insert(
            "idea.md".into(),
            page(&book.idea, &book.idea.more, "").into_bytes(),
        );
    }
    if !book.export.is_empty() {
        files.insert(EXPORT.into(), json(&book.export));
    }
    if !book.branches.is_empty() {
        files.insert(TIMELINE.into(), json(&book.branches));
    }
    if !book.spelling.is_empty() {
        files.insert(SPELLING.into(), json(&book.spelling));
    }
    if !book.cleared.is_empty() {
        files.insert(CLEARED.into(), json(&book.cleared));
    }
    let asked = book.all_asked();
    if !asked.is_empty() {
        files.insert(ASKED.into(), json(&asked));
    }
    let taken = book.all_taken();
    if !taken.is_empty() {
        files.insert(TAKEN.into(), json(&taken));
    }
    if !book.points.is_empty() {
        files.insert(
            "outline.md".into(),
            tree::written(&book.points).into_bytes(),
        );
    }
    if !book.thoughts.is_empty() {
        let thoughts = book.thoughts.iter();
        let lines = thoughts.map(|own| {
            let more: String = own.more.iter().map(|word| format!(" {word}")).collect();
            format!("- {} {{#{}{more}}}\n", own.text.trim(), own.id)
        });
        files.insert(
            "notes/ideas.md".into(),
            lines.collect::<String>().into_bytes(),
        );
    }
    for (genre, text) in &book.genre.guides {
        files.insert(
            format!("genres/{}.md", slug(genre)),
            text.clone().into_bytes(),
        );
    }
    if !book.origins.is_empty() {
        files.insert("notes/sources.json".into(), json(&book.origins));
    }
    if !book.remarks.is_empty() {
        files.insert("notes/remarks.json".into(), json(&book.remarks));
    }
    for card in &book.stage.cast {
        let path = free(&files, "characters", &card.name, "nobody");
        files.insert(path, page(card, &card.more, &card.page).into_bytes());
    }
    for note in &book.notes {
        let name = if note.name.is_empty() {
            short(&note.text, 40)
        } else {
            note.name.clone()
        };
        let path = free(
            &files,
            folder(note.kind),
            &name,
            &format!("note-{}", note.id),
        );
        files.insert(path, page(note, &note.more, &note.page).into_bytes());
    }
    for pad in &book.pads {
        let path = free(&files, "pads", &pad.name, &format!("pad-{}", pad.id));
        files.insert(path, page(pad, &pad.more, &pad.text).into_bytes());
    }
    for own in &book.chats {
        let path = format!("chats/{:03}-{}.md", own.id, slug(&own.title));
        files.insert(path, chat(own).into_bytes());
    }
    let rest = Rest {
        next: book.next,
        place: book.stage.place.clone(),
        cast: book
            .stage
            .cast
            .iter()
            .map(|card| card.name.clone())
            .collect(),
        notes: book.notes.iter().map(|note| note.id).collect(),
        draft: book.draft.clone(),
        refused: book.refused.clone(),
        used: book.used.clone(),
        kept: book.kept.clone(),
        more: book.state.clone(),
    };
    files.insert("chats/state.json".into(), json(&rest));
    files
}
