use super::disk::{self, trouble};
use super::form::{More, loosely, parts, value};
use super::lay::{
    ASKED, CLEARED, EXPORT, Head, Rest, Row, SPELLING, TAKEN, TIMELINE, Told, folder,
};
use super::{ENDING, FORMAT, Files, Trouble, tree};
use crate::book::{Book, By, Piece};
use crate::cast::Card;
use crate::chapters::Chapter;
use crate::chats::Chat;
use crate::idea::Thought;
use crate::notes::{Kind, Note};
use crate::pads::Pad;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;
use toml::Table;

const MOST_FILES: usize = 12_000;
const READ: [&str; 10] = [
    "",
    "chapters",
    "characters",
    "world",
    "events",
    "lines",
    "notes",
    "chats",
    "genres",
    "pads",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Damage {
    pub path: String,
    pub what: String,
    pub is_kept: bool,
}

struct Leaf<T> {
    head: T,
    more: More,
    body: String,
    has_head: bool,
}

#[derive(Debug, Default)]
pub struct Built {
    pub book: Book,
    pub damages: Vec<Damage>,
    pub changed: Vec<(u32, String)>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Own {
    id: u32,
    title: String,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct ChatHead {
    id: u32,
    title: String,
    is_named: bool,
    changed: u64,
    draft: String,
    pieces: Vec<Table>,
}

fn is_ours(folder: &str, name: &str) -> bool {
    let is_kind = name.ends_with(".md") || name.ends_with(".json");
    let is_head = folder.is_empty() && name.ends_with(&format!(".{ENDING}"));
    !name.starts_with('.') && (is_kind || is_head)
}

pub fn gather(root: &Path) -> Result<(Files, Vec<Damage>), Trouble> {
    let mut files = Files::new();
    let mut damages = Vec::new();
    for folder in READ {
        let path = root.join(folder);
        let Ok(entries) = std::fs::read_dir(&path) else {
            if folder.is_empty() {
                return Err(Trouble::Missing(root.to_owned()));
            }
            continue;
        };
        for entry in entries {
            let entry = entry.map_err(trouble(&path))?;
            let Ok(name) = entry.file_name().into_string() else {
                continue;
            };
            let is_file = entry.file_type().is_ok_and(|kind| kind.is_file());
            if !is_file || !is_ours(folder, &name) {
                continue;
            }
            if files.len() >= MOST_FILES {
                return Err(Trouble::TooLarge(root.to_owned()));
            }
            let own = if folder.is_empty() {
                name
            } else {
                format!("{folder}/{name}")
            };
            match disk::read(&entry.path()) {
                Ok(bytes) => {
                    files.insert(own, bytes);
                }
                Err(error) => damages.push(Damage {
                    path: own,
                    what: error.to_string(),
                    is_kept: false,
                }),
            }
        }
    }
    Ok((files, damages))
}

pub fn head_name(files: &Files, root: &Path) -> Option<String> {
    let ending = format!(".{ENDING}");
    let heads: Vec<&String> = files
        .keys()
        .filter(|path| path.ends_with(&ending))
        .collect();
    let folder = root.file_name().unwrap_or_default().to_string_lossy();
    let own = heads
        .iter()
        .find(|name| name.strip_suffix(&ending) == Some(&folder));
    own.or(heads.first()).map(|name| (**name).clone())
}

struct Reader<'a> {
    files: &'a Files,
    damages: Vec<Damage>,
}

impl Reader<'_> {
    fn hurt(&mut self, path: &str, what: impl Into<String>) {
        self.damages.push(Damage {
            path: path.to_owned(),
            what: what.into(),
            is_kept: false,
        });
    }

    fn strange(&mut self, path: &str, more: &More) {
        let names = more.names();
        if names.is_empty() {
            return;
        }
        let names = names.join(", ");
        self.damages.push(Damage {
            path: path.to_owned(),
            what: format!("this version does not know what is in {names}, it stays as it is"),
            is_kept: true,
        });
    }

    fn text(&mut self, path: &str) -> Option<String> {
        let bytes = self.files.get(path)?;
        if !bytes.is_empty() && bytes.iter().all(|byte| *byte == 0) {
            self.hurt(path, "the file is empty");
            return None;
        }
        match std::str::from_utf8(bytes) {
            Ok(text) => Some(text.to_owned()),
            Err(_) => {
                self.hurt(path, "not a text in UTF-8");
                None
            }
        }
    }

    fn json<T: DeserializeOwned>(&mut self, path: &str) -> Option<T> {
        let bytes = self.files.get(path)?;
        match serde_json::from_slice(bytes) {
            Ok(value) => Some(value),
            Err(error) => {
                self.hurt(path, error.to_string());
                None
            }
        }
    }

    fn page<T>(&mut self, path: &str) -> Option<Leaf<T>>
    where
        T: Serialize + DeserializeOwned + Default,
    {
        let text = self.text(path)?;
        let (head, body) = parts(&text);
        let leaf = |head: T, more: More, has_head: bool| {
            Some(Leaf {
                head,
                more,
                body,
                has_head,
            })
        };
        let Some(head) = head else {
            return leaf(T::default(), More::default(), false);
        };
        match head.and_then(|all| loosely::<T>(&all)) {
            Ok((head, more)) => {
                self.strange(path, &more);
                leaf(head, more, true)
            }
            Err(error) => {
                self.hurt(path, error);
                None
            }
        }
    }

    fn paths(&self, folder: &str) -> Vec<String> {
        let start = format!("{folder}/");
        let paths = self.files.keys();
        let paths = paths.filter(|path| path.starts_with(&start) && path.ends_with(".md"));
        paths.cloned().collect()
    }
}

fn stem(path: &str) -> String {
    let name = path.rsplit('/').next().unwrap_or(path);
    let name = name.strip_suffix(".md").unwrap_or(name);
    let bare = name.trim_start_matches(|letter: char| letter.is_ascii_digit());
    let bare = bare.strip_prefix('-').unwrap_or(name);
    crate::words::capital(&bare.replace(['-', '_'], " "))
}

struct Texts {
    found: BTreeMap<String, Leaf<Own>>,
}

impl Texts {
    fn of(reader: &mut Reader) -> Self {
        let mut found = BTreeMap::new();
        for path in reader.paths("chapters") {
            if let Some(own) = reader.page::<Own>(&path) {
                found.insert(path, own);
            }
        }
        Self { found }
    }

    fn take(&mut self, file: &str, id: u32) -> Option<Leaf<Own>> {
        let listed = format!("chapters/{file}");
        if let Some(own) = self.found.remove(&listed) {
            return Some(own);
        }
        let mut paths = self.found.iter();
        let path = paths
            .find(|(_, own)| own.head.id == id)
            .map(|(path, _)| path.clone())?;
        self.found.remove(&path)
    }
}

fn listed(all: &Table) -> BTreeMap<u32, More> {
    let rows = all.get("chapters").and_then(toml::Value::as_array);
    let rows = rows.into_iter().flatten().filter_map(|row| row.as_table());
    let rows = rows.filter_map(|row| loosely::<Row>(row).ok());
    rows.map(|(row, more)| (row.id, more)).collect()
}

fn chapters(reader: &mut Reader, head: &Head, rows_more: &BTreeMap<u32, More>, built: &mut Built) {
    let mut texts = Texts::of(reader);
    let mut rows: Vec<(Chapter, Option<String>)> = Vec::new();
    for row in &head.chapters {
        let own = texts.take(&row.file, row.id);
        let title = own.as_ref().map_or("", |own| &own.head.title);
        let title = if title.is_empty() { &row.title } else { title };
        let chapter = Chapter {
            title: title.to_owned(),
            is_plain: row.is_plain,
            is_out: row.is_out,
            is_proposed: row.is_proposed,
            listed: rows_more.get(&row.id).cloned().unwrap_or_default(),
            more: own.as_ref().map(|own| own.more.clone()).unwrap_or_default(),
            ..Chapter::new(row.id, "")
        };
        rows.push((chapter, own.map(|own| own.body)));
    }
    let mut ids: BTreeSet<u32> = head.chapters.iter().map(|row| row.id).collect();
    for (path, leaf) in texts.found {
        let own = leaf.head;
        let mut id = own.id;
        while id == 0 || ids.contains(&id) {
            id = built.book.next_id();
        }
        ids.insert(id);
        let title = if own.title.is_empty() {
            stem(&path)
        } else {
            own.title
        };
        let chapter = Chapter {
            title,
            more: leaf.more,
            ..Chapter::new(id, "")
        };
        rows.push((chapter, Some(leaf.body)));
    }
    for (chapter, body) in rows {
        put_chapter(reader, built, chapter, body);
    }
}

fn put_chapter(reader: &mut Reader, built: &mut Built, chapter: Chapter, body: Option<String>) {
    let (id, path) = (chapter.id, format!("chapters/{}", chapter.title));
    let told: Told = reader
        .json(&format!("chats/chapter-{id}.json"))
        .unwrap_or_default();
    built.book.chapters.push(Chapter {
        sums: told.sums,
        tail: told.tail,
        told: told.more,
        ..chapter
    });
    let is_known = !told.pieces.is_empty();
    built
        .book
        .pieces
        .extend(told.pieces.into_iter().map(|mut piece| {
            Arc::make_mut(&mut piece).chapter = id;
            piece
        }));
    let was = built.book.text(id);
    let Some(body) = body else {
        if was.is_empty() {
            built.book.chapters.pop();
            reader.hurt(&path, "the file is missing");
        } else {
            reader.hurt(
                &path,
                "the file is missing, the text was taken from the copy",
            );
        }
        return;
    };
    if body == was {
        return;
    }
    if body.trim().is_empty() && !was.trim().is_empty() {
        reader.hurt(&path, "the file is empty, the text was taken from the copy");
        return;
    }
    built.book.rewrite(id, &body);
    if is_known {
        built.changed.push((id, was));
    }
}

fn cards(reader: &mut Reader, order: &[String], book: &mut Book) {
    let mut cards: Vec<Card> = Vec::new();
    for path in reader.paths("characters") {
        let Some(leaf) = reader.page::<Card>(&path) else {
            continue;
        };
        let mut card = leaf.head;
        if !leaf.has_head || card.name.is_empty() {
            card.name = stem(&path);
        }
        (card.page, card.more) = (leaf.body, leaf.more);
        let (first, mut count) = (card.name.clone(), 2);
        while cards.iter().any(|own| own.name == card.name) {
            card.name = format!("{first} {count}");
            count += 1;
        }
        cards.push(card);
    }
    let place = |card: &Card| order.iter().position(|name| *name == card.name);
    cards.sort_by_key(|card| place(card).unwrap_or(order.len()));
    book.stage.cast = cards;
}

fn first_kind(folder: &str) -> Kind {
    match folder {
        "world" => Kind::Thing,
        "events" => Kind::Event,
        "lines" => Kind::Main,
        _ => Kind::Research,
    }
}

fn notes(reader: &mut Reader, order: &[u32], book: &mut Book) {
    let mut notes: Vec<Note> = Vec::new();
    let mut seen = BTreeSet::new();
    let paths = ["world", "events", "lines", "notes"].map(|own| (own, reader.paths(own)));
    let paths = paths.into_iter();
    for (own, path) in paths.flat_map(|(own, paths)| paths.into_iter().map(move |path| (own, path)))
    {
        if path == "notes/ideas.md" {
            continue;
        }
        let Some(leaf) = reader.page::<Note>(&path) else {
            continue;
        };
        let mut note = leaf.head;
        if folder(note.kind) != own || !leaf.has_head {
            note.kind = first_kind(own);
        }
        note.is_own |= !leaf.has_head;
        if note.is_empty() {
            note.name = stem(&path);
        }
        (note.page, note.more) = (leaf.body, leaf.more);
        if !seen.insert(note.id) {
            note.id = 0;
        }
        notes.push(note);
    }
    book.next = book.next.max(seen.last().copied().unwrap_or(0));
    for note in notes.iter_mut().filter(|note| note.id == 0) {
        note.id = book.next_id();
    }
    let place = |note: &Note| order.iter().position(|id| *id == note.id);
    notes.sort_by_key(|note| (place(note).unwrap_or(order.len()), note.id));
    book.notes = notes;
}

fn mark(line: &str) -> Option<(By, u32)> {
    let (who, id) = line.strip_prefix("### ")?.split_once(' ')?;
    let by = match who {
        "Writer" => By::Writer,
        "Partner" => By::Mate,
        _ => return None,
    };
    Some((by, id.trim().parse().ok()?))
}

fn chat_pieces(body: &str) -> Vec<Piece> {
    let mut pieces: Vec<Piece> = Vec::new();
    for line in body.lines() {
        if let Some((by, id)) = mark(line) {
            pieces.push(Piece {
                id,
                by,
                is_read: true,
                ..Piece::default()
            });
        } else if let Some(piece) = pieces.last_mut() {
            let is_kept = line.trim_start_matches('\\').starts_with("### ");
            let line = if is_kept {
                line.strip_prefix('\\').unwrap_or(line)
            } else {
                line
            };
            piece.text.push_str(line);
            piece.text.push('\n');
        }
    }
    for piece in &mut pieces {
        piece.text = piece.text.trim().to_owned();
    }
    pieces
}

fn chats(reader: &mut Reader, book: &mut Book) {
    for path in reader.paths("chats") {
        let Some(leaf) = reader.page::<ChatHead>(&path) else {
            continue;
        };
        let head = leaf.head;
        let mut pieces = chat_pieces(&leaf.body);
        let extras = head
            .pieces
            .into_iter()
            .filter_map(|extra| value::<Piece>(extra).ok());
        for known in extras {
            if let Some(piece) = pieces.iter_mut().find(|piece| piece.id == known.id) {
                *piece = Piece {
                    text: std::mem::take(&mut piece.text),
                    by: piece.by,
                    is_read: true,
                    ..known
                };
            }
        }
        let is_twin = head.id == 0 || book.chats.iter().any(|chat| chat.id == head.id);
        let id = if is_twin { book.next_id() } else { head.id };
        book.chats.push(Chat {
            id,
            title: if head.title.is_empty() {
                stem(&path)
            } else {
                head.title
            },
            is_named: head.is_named,
            draft: head.draft,
            changed: head.changed,
            pieces: pieces.into_iter().map(Arc::new).collect(),
            more: leaf.more,
        });
    }
    book.chats.sort_by_key(|chat| chat.id);
}

fn pads(reader: &mut Reader, book: &mut Book) {
    for path in reader.paths("pads") {
        let Some(leaf) = reader.page::<Pad>(&path) else {
            continue;
        };
        let mut pad = leaf.head;
        if pad.name.is_empty() {
            pad.name = stem(&path);
        }
        (pad.text, pad.more) = (leaf.body, leaf.more);
        book.next = book.next.max(pad.id);
        book.pads.push(pad);
    }
}

fn small(reader: &mut Reader, book: &mut Book) {
    if let Some(leaf) = reader.page("idea.md").filter(|leaf| leaf.has_head) {
        book.idea = leaf.head;
        book.idea.more = leaf.more;
    }
    if let Some(text) = reader.text("outline.md") {
        book.points = tree::read(&text);
    }
    if let Some(text) = reader.text("notes/ideas.md") {
        let points = tree::read(&text).into_iter();
        let thoughts = points.map(|point| Thought {
            id: point.id,
            text: point.text,
            more: point.more,
        });
        book.thoughts = thoughts.collect();
    }
    book.remarks = reader.json("notes/remarks.json").unwrap_or_default();
    book.origins = reader.json("notes/sources.json").unwrap_or_default();
    book.export = reader.json(EXPORT).unwrap_or_default();
    book.branches = reader.json(TIMELINE).unwrap_or_default();
    book.spelling = reader.json(SPELLING).unwrap_or_default();
    book.cleared = reader.json(CLEARED).unwrap_or_default();
    for path in reader.paths("genres") {
        let own = path.trim_start_matches("genres/").trim_end_matches(".md");
        let names = crate::genre::GUIDES.iter().map(|(name, _)| *name);
        let names = names.chain(book.genre.names());
        let name = names.into_iter().find(|name| super::slug(name) == own);
        let name = name.map_or(own.replace('-', " "), str::to_owned);
        if let Some(text) = reader.text(&path) {
            book.genre.guides.insert(name, text);
        }
    }
}

fn fill(book: &mut Book, head: Head, rest: Rest, name: &str) {
    let title = name.strip_suffix(&format!(".{ENDING}")).unwrap_or(name);
    book.title = if head.title.is_empty() {
        title.to_owned()
    } else {
        head.title
    };
    (book.key, book.subtitle) = (head.key, head.subtitle);
    (book.author, book.language) = (head.author, head.language);
    (book.made, book.changed) = (head.made, head.changed);
    (book.is_archived, book.is_adult) = (head.is_archived, head.is_adult);
    (book.is_private, book.has_open_secrets) = (head.is_private, head.has_open_secrets);
    (book.dress, book.goal, book.now) = (head.dress, head.goal, head.now);
    (book.sections, book.uses) = (head.sections, head.uses);
    (book.writers, book.voices, book.matter) = (head.writers, head.voices, head.matter);
    (book.way, book.stage.place) = (head.way, rest.place);
    (book.draft, book.refused) = (rest.draft, rest.refused);
    (book.used, book.kept, book.state) = (rest.used, rest.kept, rest.more);
    for thought in &mut book.thoughts {
        if thought.id == 0 {
            book.next += 1;
            thought.id = book.next;
        }
    }
}

fn head(reader: &mut Reader, name: &str) -> (Head, More, BTreeMap<u32, More>) {
    let text = reader.text(name).unwrap_or_default();
    let all = text
        .parse::<Table>()
        .map_err(|error| error.message().to_owned());
    match all.and_then(|all| loosely::<Head>(&all).map(|own| (all, own))) {
        Ok((all, (head, more))) => {
            reader.strange(name, &more);
            (head, more, listed(&all))
        }
        Err(error) => {
            reader.hurt(name, error);
            <_>::default()
        }
    }
}

pub fn built(files: &Files, name: &str) -> Result<Built, Trouble> {
    let mut reader = Reader {
        files,
        damages: Vec::new(),
    };
    let (head, more, rows) = head(&mut reader, name);
    if head.format > FORMAT {
        return Err(Trouble::Newer);
    }
    let mut rest: Rest = reader.json("chats/state.json").unwrap_or_default();
    let mut built = Built::default();
    let book = &mut built.book;
    let last = head.chapters.iter().map(|row| row.id).max().unwrap_or(0);
    book.next = rest.next.max(last);
    book.genre = head.genre.clone();
    small(&mut reader, book);
    cards(&mut reader, &std::mem::take(&mut rest.cast), book);
    notes(&mut reader, &std::mem::take(&mut rest.notes), book);
    chats(&mut reader, book);
    book.take_asked(reader.json(ASKED).unwrap_or_default());
    pads(&mut reader, book);
    book.take_taken(reader.json(TAKEN).unwrap_or_default());
    chapters(&mut reader, &head, &rows, &mut built);
    built.book.more = more;
    fill(&mut built.book, head, rest, name);
    built.book = std::mem::take(&mut built.book).checked();
    built.damages = reader.damages;
    Ok(built)
}

pub fn read_folder(root: &Path) -> Result<(Files, Built, Option<String>), Trouble> {
    let (files, damages) = gather(root)?;
    let name = head_name(&files, root);
    let has_chapters = files.keys().any(|path| path.starts_with("chapters/"));
    if name.is_none() && !has_chapters {
        return Err(Trouble::NotOurs(root.to_owned()));
    }
    let mut built = built(&files, name.as_deref().unwrap_or(""))?;
    let is_hurt = |damage: &Damage| !damage.is_kept && Some(&damage.path) == name.as_ref();
    if files.len() < 2 && built.damages.iter().any(is_hurt) {
        return Err(Trouble::NotOurs(root.to_owned()));
    }
    built.damages.extend(damages);
    Ok((files, built, name))
}
