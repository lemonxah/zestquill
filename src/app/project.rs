use super::around::Around;
use super::fields::{Chosen, Fields, Key, Leaf, card, card_mut, note, note_mut, read, write};
pub use super::finding::Finding;
use crate::keeper::{Keeper, Order};
use crate::lanes::{self, Lanes};
use crate::pads::{Open, Paper};
use crate::page::{Act, Dress, Page, Wish};
use crate::settings::Split;
use iced::widget::text_editor::Action;
use quill_book::files::{Damage, Outside, Version};
use quill_book::pages::{GAP, Place, Sheet, pasted};
use quill_book::points::walk;
use quill_book::quotes::{curled, straight};
use quill_book::steps::Steps;
use quill_book::words::count;
use quill_book::{Book, Kind, Part, Quotes};
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

const SAVE_AFTER: Duration = Duration::from_millis(900);
const TRY_AGAIN: Duration = Duration::from_secs(5);
pub(crate) const MANY_WORDS: usize = 80;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Section {
    #[default]
    Chapters,
    Pads,
    Idea,
    Characters,
    World,
    Events,
    Lines,
    Notes,
    Books,
    Export,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Board {
    Outline,
    Ties,
    Times,
}

pub struct Project {
    pub book: Book,
    pub page: Page,
    pub folder: PathBuf,
    pub section: Section,
    pub has_board: bool,
    pub filter: String,
    pub chosen: Chosen,
    pub fields: Fields,
    pub name: String,
    pub finding: Finding,
    pub damages: Vec<Damage>,
    pub outside: Vec<Outside>,
    pub trouble: Option<String>,
    pub is_waiting: bool,
    pub around: Around,
    pub is_as_told: bool,
    pub lanes: Lanes,
    pub opens: Vec<Open>,
    pub pad: u32,
    pub has_pad: bool,
    pub is_on_pad: bool,
    pub split: Split,
    pub moving: Option<u32>,
    pub(crate) put: Option<(u32, bool)>,
    pub quotes: Quotes,
    first_name: String,
    pub(crate) steps: Steps,
    keeper: Keeper,
    changed: Option<Instant>,
    number: u64,
    saved: u64,
    counts: HashMap<u64, usize>,
    words: Vec<(u32, usize)>,
}

impl Board {
    pub fn name(self) -> &'static str {
        match self {
            Self::Outline => "Outline",
            Self::Ties => "Relationships",
            Self::Times => "Timeline",
        }
    }
}

impl Section {
    pub const ALL: [Self; 8] = [
        Self::Chapters,
        Self::Pads,
        Self::Idea,
        Self::Characters,
        Self::World,
        Self::Events,
        Self::Lines,
        Self::Notes,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Chapters => "Chapters",
            Self::Pads => "Scratch pads",
            Self::Idea => "Idea and storyline",
            Self::Characters => "Characters",
            Self::World => "World",
            Self::Events => "Events",
            Self::Lines => "Story lines",
            Self::Notes => "Notes",
            Self::Books => "Books",
            Self::Export => "Export",
        }
    }

    pub fn symbol(self) -> &'static str {
        match self {
            Self::Chapters => "book-open",
            Self::Pads => "square-pen",
            Self::Idea => "lightbulb",
            Self::Characters => "users",
            Self::World => "globe",
            Self::Events => "flag",
            Self::Lines => "git-branch",
            Self::Notes => "notebook",
            Self::Books => "library",
            Self::Export => "book-up",
        }
    }

    pub fn board(self) -> Option<Board> {
        match self {
            Self::Chapters => Some(Board::Outline),
            Self::Characters => Some(Board::Ties),
            Self::Events => Some(Board::Times),
            _ => None,
        }
    }

    pub fn kinds(self) -> &'static [Kind] {
        match self {
            Self::World => &Kind::WORLD,
            Self::Events => &Kind::EVENTS,
            Self::Lines => &Kind::LINES,
            Self::Notes => &Kind::EXTRA,
            _ => &[],
        }
    }

    pub fn of(kind: Kind) -> Self {
        let own = Self::ALL
            .into_iter()
            .find(|own| own.kinds().contains(&kind));
        own.unwrap_or(Self::Notes)
    }
}

pub(crate) fn write_down(book: &mut Book, page: &mut Page, steps: &mut Steps, wish: &Wish) {
    if wish.kind == crate::page::Kind::Typed {
        let at = (wish.edit.at.sheet << 32) + wish.edit.at.at;
        steps.note_typing(book, at, Instant::now());
    } else {
        steps.note(book);
    }
    book.apply(&wish.edit.changes);
    page.take(book, wish);
}

impl Project {
    pub fn new(book: Book, folder: PathBuf, keeper: Keeper) -> Self {
        let page = Page::new(&book);
        let mut project = Self {
            is_as_told: lanes::is_as_told(&book),
            lanes: Lanes::default(),
            page,
            book,
            folder,
            section: Section::Chapters,
            has_board: false,
            filter: String::new(),
            chosen: Chosen::Nothing,
            fields: Fields::default(),
            name: String::new(),
            finding: Finding::default(),
            damages: Vec::new(),
            outside: Vec::new(),
            trouble: None,
            is_waiting: false,
            around: Around::default(),
            opens: Vec::new(),
            pad: 0,
            has_pad: false,
            is_on_pad: false,
            split: Split::Whole,
            moving: None,
            put: None,
            quotes: Quotes::default(),
            first_name: String::new(),
            steps: Steps::default(),
            keeper,
            changed: None,
            number: 0,
            saved: 0,
            counts: HashMap::new(),
            words: Vec::new(),
        };
        project.count();
        project.match_pads();
        project
    }

    pub fn dress(&mut self, is_manuscript: bool, zoom: f32) {
        let dress = if is_manuscript {
            Dress::Manuscript
        } else {
            Dress::Book
        };
        self.page.dress(dress, zoom);
        for own in &mut self.opens {
            own.page.dress(dress, zoom);
        }
    }

    fn count(&mut self) {
        let mut known = std::mem::take(&mut self.counts);
        let mut words = Vec::with_capacity(self.page.pages.sheets.len());
        for sheet in &self.page.pages.sheets {
            let mut all = 0;
            for para in sheet.paras.iter().skip(1).filter(|para| !para.is_break) {
                let own = known.remove(&para.key);
                let own = own.unwrap_or_else(|| count(&para.shown.text));
                self.counts.insert(para.key, own);
                all += own;
            }
            words.push((sheet.id, all));
        }
        self.words = words;
    }

    pub fn words(&self) -> usize {
        self.words.iter().map(|(_, words)| words).sum()
    }

    pub fn words_in(&self, chapter: u32) -> usize {
        let own = self.words.iter().find(|(id, _)| *id == chapter);
        own.map_or(0, |(_, words)| *words)
    }

    pub fn words_selected(&self) -> usize {
        if self.page.has_selection() {
            self.page.pages.count(self.page.from, self.page.at)
        } else {
            0
        }
    }

    pub(crate) fn touch(&mut self) {
        self.put = None;
        self.book.changed = crate::shelf::now();
        self.number += 1;
        self.changed.get_or_insert_with(Instant::now);
    }

    pub fn number(&self) -> u64 {
        self.number
    }

    pub fn is_saved(&self) -> bool {
        self.saved == self.number
    }

    pub fn is_due(&self, now: Instant) -> bool {
        let pause = if self.trouble.is_some() {
            TRY_AGAIN
        } else {
            SAVE_AFTER
        };
        let since = |changed: Instant| now.saturating_duration_since(changed);
        self.changed.is_some_and(|changed| since(changed) >= pause)
    }

    pub fn has_changes(&self) -> bool {
        self.changed.is_some()
    }

    pub fn save(&mut self) {
        self.take_name();
        self.changed = None;
        let book = Box::new(self.book.clone());
        self.keeper.order(Order::Save(book, self.number));
    }

    pub fn was_saved(&mut self, number: u64) {
        self.saved = self.saved.max(number);
        self.trouble = None;
    }

    pub fn failed(&mut self, error: String) {
        self.trouble = Some(error);
        self.changed = Some(Instant::now());
    }

    pub fn save_last(&mut self) -> Result<(), String> {
        self.leave();
        if self.is_saved() && self.changed.is_none() && self.outside.is_empty() {
            return Ok(());
        }
        let saved = self.keeper.save_last(&self.book);
        match &saved {
            Ok(()) => (self.changed, self.trouble, self.saved) = (None, None, self.number),
            Err(error) => self.failed(error.clone()),
        }
        saved
    }

    pub fn close(&mut self) {
        let _ = self.save_last();
        self.keeper.end();
    }

    pub fn look_outside(&self) {
        self.keeper.order(Order::Look);
    }

    pub fn ask_versions(&self) {
        self.keeper.order(Order::Versions);
    }

    pub fn keep_version(&self, why: &str) {
        let book = Box::new(self.book.clone());
        self.keeper.order(Order::Version(book, why.into()));
    }

    pub fn restore(&mut self, version: Version) {
        self.is_waiting = true;
        let book = Box::new(self.book.clone());
        self.keeper.order(Order::Restore(book, version));
    }

    pub fn answer_outside(&mut self, is_taken: bool) {
        if self.outside.is_empty() {
            return;
        }
        let outside = self.outside.remove(0);
        if is_taken {
            self.is_waiting = true;
            let book = Box::new(self.book.clone());
            self.keeper.order(Order::Take(book, outside));
        } else {
            self.keeper.order(Order::Keep(outside));
            self.touch();
        }
    }

    pub fn replace_book(&mut self, book: Book) {
        self.steps.note_whole(&self.book, &book);
        self.is_waiting = false;
        self.book = book;
        self.shown_again();
        self.touch();
    }

    pub(crate) fn shown_again(&mut self) {
        self.page.sync(&self.book);
        self.match_pads();
        self.count();
        self.refresh();
        self.seek_again();
    }

    pub fn keys(&self) -> Vec<Key> {
        let mut keys = match &self.chosen {
            Chosen::Nothing => Vec::new(),
            Chosen::Card(name) => {
                let count = card(&self.book, name).map_or(0, |card| card.relations.len());
                let fields = quill_book::Field::ALL.into_iter().skip(1).map(Key::Card);
                let more = [Key::Others, Key::Page];
                fields
                    .chain(more)
                    .chain((0..count).map(Key::Relation))
                    .collect()
            }
            Chosen::Note(id) => {
                let extra = note(&self.book, *id).map(labels).unwrap_or_default();
                let first = [Key::Name, Key::Text, Key::When, Key::Page];
                first
                    .into_iter()
                    .chain(extra.into_iter().map(Key::Extra))
                    .collect()
            }
            Chosen::Point(id) => vec![Key::Point(*id)],
        };
        if self.section == Section::Export {
            keys.extend(Leaf::ALL.map(Key::Leaf));
            keys.push(Key::Contact);
        }
        if self.section == Section::Idea {
            keys.extend(Part::ALL.map(Key::Idea));
            keys.extend(
                walk(&self.book.points)
                    .iter()
                    .map(|(_, own)| Key::Point(own.id)),
            );
        }
        if matches!(self.section, Section::Idea | Section::Notes) {
            keys.extend(self.book.thoughts.iter().map(|own| Key::Thought(own.id)));
        }
        keys
    }

    pub fn refresh(&mut self) {
        let is_there = match &self.chosen {
            Chosen::Nothing => true,
            Chosen::Card(name) => card(&self.book, name).is_some(),
            Chosen::Note(id) => note(&self.book, *id).is_some(),
            Chosen::Point(id) => self.book.point(*id).is_some(),
        };
        if !is_there {
            self.chosen = Chosen::Nothing;
        }
        self.name = self.known_name();
        let keys = self.keys();
        self.fields.fill(keys, &self.book, &self.chosen);
        self.look_around();
    }

    fn known_name(&self) -> String {
        read(&self.book, &self.chosen, &Key::Name).unwrap_or_default()
    }

    pub fn show(&mut self, section: Section) {
        self.leave();
        if self.section != section {
            self.has_board = false;
            self.filter.clear();
        }
        self.section = section;
        self.refresh();
    }

    pub fn show_book(&mut self) {
        self.has_board = false;
        self.has_pad &= self.split != Split::Whole;
        if matches!(self.section, Section::Idea | Section::Export) {
            self.show(Section::Chapters);
        }
    }

    pub fn board(&self) -> Option<Board> {
        self.section.board().filter(|_| self.has_board)
    }

    pub fn is_page_shown(&self) -> bool {
        !matches!(self.section, Section::Idea | Section::Export) && self.board().is_none()
    }

    pub fn is_wanted(&self, texts: &[&str]) -> bool {
        let wanted = self.filter.trim().to_lowercase();
        let mut texts = texts.iter();
        wanted.is_empty() || texts.any(|text| text.to_lowercase().contains(&wanted))
    }

    pub fn choose(&mut self, chosen: Chosen) {
        self.leave();
        self.chosen = chosen;
        self.fields.drop_all();
        self.refresh();
        self.first_name.clone_from(&self.name);
    }

    fn leave(&mut self) {
        self.take_name();
        let (old, new) = (self.first_name.clone(), self.name.clone());
        if matches!(self.chosen, Chosen::Note(_)) && old != new {
            let mut book = self.book.clone();
            if !old.is_empty() && !new.is_empty() && book.change_links(&old, &new) {
                self.change_all(|own| *own = book);
            }
            self.first_name = new;
        }
    }

    pub fn is_name_free(&self) -> bool {
        let name = self.name.trim();
        match &self.chosen {
            Chosen::Card(own) => {
                let is_other = |card: &&quill_book::Card| card.name != *own && card.name == name;
                !name.is_empty() && !self.book.stage.cast.iter().any(|card| is_other(&card))
            }
            _ => true,
        }
    }

    pub fn take_name(&mut self) {
        let Chosen::Card(old) = self.chosen.clone() else {
            return;
        };
        let new = self.name.trim().to_owned();
        if new == old || !self.is_name_free() {
            return;
        }
        self.steps.note_all(&self.book);
        self.book.rename_card(&old, &new);
        self.chosen = Chosen::Card(new);
        self.touch();
        self.shown_again();
    }

    pub fn act(&mut self, act: Act) {
        if self.is_waiting && !matches!(act, Act::Wheel(_) | Act::Bar(_)) {
            return;
        }
        match act {
            Act::Undo => return self.undo(),
            Act::Redo => return self.redo(),
            Act::Press(point, 1, _) if self.moving.is_some() => {
                return self.take_pin(point);
            }
            Act::Copied => return self.copied(Paper::Page),
            _ => {}
        }
        let before = self.words_selected();
        let Some(wish) = self.page.act(act) else {
            return;
        };
        if wish.edit.changes.is_empty() {
            self.page.take(&self.book, &wish);
            return;
        }
        if before >= MANY_WORDS {
            self.keep_version("before a deletion");
        }
        write_down(&mut self.book, &mut self.page, &mut self.steps, &wish);
        self.count();
        self.seek_again();
        self.touch();
    }

    pub(crate) fn even_quotes(&self, text: &str) -> String {
        if self.spelling_kind().is_none() {
            text.to_owned()
        } else if self.quotes.is_curly(&self.book) {
            curled("", text)
        } else {
            straight(text)
        }
    }

    pub(crate) fn typed_quotes(&self, paper: Paper, text: String) -> String {
        let is_english = self.spelling_kind().is_some();
        if is_english && self.quotes.is_curly(&self.book) {
            curled(self.page_of(paper).before(), &text)
        } else {
            text
        }
    }

    pub fn put_text(&mut self, paper: Paper, text: &str) {
        let text = self.even_quotes(&pasted(text.trim()));
        if text.is_empty() {
            return;
        }
        let page = self.sought(paper).1;
        let mut at = page.at;
        if page.pages.spot(at).para == 0 {
            at.at = page.pages.sheets.get(at.sheet).map_or(0, Sheet::body);
        }
        let spot = page.pages.spot(at);
        let para = page.pages.para(spot.sheet, spot.para);
        let long = para.map_or(0, |para| para.shown.text.len());
        let is_break = para.is_some_and(|para| para.is_break);
        let text = match spot.shown {
            _ if long == 0 || is_break => text,
            0 => format!("{text}{GAP}"),
            shown if shown == long => format!("{GAP}{text}"),
            _ if text.contains(GAP) => format!("{GAP}{text}{GAP}"),
            _ => text,
        };
        page.select(at, at);
        self.act_on(paper, Act::Insert(text));
        self.sought(paper).1.reveal();
    }

    pub fn change(&mut self, change: impl FnOnce(&mut Book)) {
        self.steps.note(&self.book);
        change(&mut self.book);
        self.shown_again();
        self.touch();
    }

    pub fn change_things(&mut self, change: impl FnOnce(&mut Book)) {
        self.steps.note_things(&self.book);
        change(&mut self.book);
        self.refresh();
        self.touch();
    }

    pub fn change_all(&mut self, change: impl FnOnce(&mut Book)) {
        self.steps.note_all(&self.book);
        change(&mut self.book);
        self.shown_again();
        self.touch();
    }

    pub fn change_chat(&mut self, id: u32, change: impl FnOnce(&mut Book)) {
        self.steps.note_chat(&self.book, id);
        change(&mut self.book);
        self.touch();
    }

    pub fn change_leaf(&mut self, chat: u32, id: u32, change: impl FnOnce(&mut Book)) {
        self.steps.note_leaf(&self.book, chat, id);
        change(&mut self.book);
        self.touch();
    }

    pub fn quietly(&mut self, change: impl FnOnce(&mut Book)) {
        change(&mut self.book);
        self.shown_again();
        self.touch();
    }

    pub fn set(&mut self, change: impl FnOnce(&mut Book)) {
        change(&mut self.book);
        self.touch();
    }

    pub fn depth(&self) -> usize {
        self.steps.depth()
    }

    pub fn has_back(&self) -> bool {
        self.steps.has_back()
    }

    pub fn is_talk_last(&self) -> bool {
        self.steps.is_talk_last()
    }

    pub fn has_ahead(&self) -> bool {
        self.steps.has_ahead()
    }

    pub fn undo(&mut self) {
        if self.steps.back(&mut self.book) {
            self.page.follow(&self.book);
            self.shown_again();
            self.touch();
        }
    }

    pub fn redo(&mut self) {
        if self.steps.ahead(&mut self.book) {
            self.page.follow(&self.book);
            self.shown_again();
            self.touch();
        }
    }

    pub fn type_into(&mut self, key: &Key, action: Action) {
        if self.is_waiting {
            return;
        }
        let Some(text) = self.fields.act(key, action) else {
            return;
        };
        let field = format!("{:?} {key:?}", self.chosen);
        let now = Instant::now();
        self.steps
            .note_field(&self.book, &field, key.is_text(), now);
        write(&mut self.book, &self.chosen, key, &text);
        self.fields.wrote(key, &self.book, &self.chosen);
        if *key == Key::Name {
            self.name = text;
        }
        if matches!(key, Key::Name | Key::Others) {
            self.look_around();
        } else {
            self.look_for_links();
        }
        self.touch();
    }

    pub fn remove_card(&mut self, name: &str) {
        self.change_all(|book| book.drop_card(name));
    }

    pub fn change_note(&mut self, id: u32, change: impl FnOnce(&mut quill_book::Note)) {
        self.change_things(|book| {
            if let Some(note) = note_mut(book, id) {
                change(note);
                (note.is_own, note.is_new) = (true, false);
            }
        });
    }

    pub fn change_card(&mut self, name: &str, change: impl FnOnce(&mut quill_book::Card)) {
        self.change_things(|book| {
            if let Some(card) = card_mut(book, name) {
                change(card);
                card.is_kept = true;
            }
        });
    }

    pub fn chapter_here(&self) -> Option<u32> {
        let sheets = &self.page.pages.sheets;
        let sheet = sheets.get(self.page.sheet_in_sight()).or(sheets.last());
        sheet.map(|sheet| sheet.id)
    }

    pub fn go_to_chapter(&mut self, id: u32) {
        if let Some(sheet) = self.page.pages.order(id) {
            let at = self.page.pages.sheets[sheet].body();
            self.page.go(Place { sheet, at });
        }
    }

    pub fn go_to_scene(&mut self, id: u32, scene: usize) {
        let Some(sheet) = self.page.pages.order(id) else {
            return;
        };
        let own = &self.page.pages.sheets[sheet];
        let mut breaks = own.paras.iter().enumerate().skip(1);
        let before = breaks.by_ref().filter(|(_, para)| para.is_break);
        let first = before
            .map(|(place, _)| place + 1)
            .nth(scene.wrapping_sub(2));
        let first = first.and_then(|place| own.paras.get(place));
        let at = first.map_or_else(|| own.body(), |para| para.from);
        self.page.go(Place { sheet, at });
    }

    pub fn go_to_end(&mut self) {
        let end = self
            .page
            .pages
            .sheets
            .last()
            .map(quill_book::pages::Sheet::end);
        let sheet = self.page.pages.sheets.len().saturating_sub(1);
        self.page.go(Place {
            sheet,
            at: end.unwrap_or(0),
        });
        self.page.reveal();
    }

    fn seek_again(&mut self) {
        self.finding.seek_again(&mut self.page);
    }
}

pub fn point_ids(book: &Book) -> Vec<(usize, u32)> {
    let points = walk(&book.points).into_iter();
    points.map(|(deep, point)| (deep, point.id)).collect()
}

pub fn labels(note: &quill_book::Note) -> Vec<String> {
    let own = note.kind.fields().iter().map(|name| (*name).to_owned());
    let mut labels: Vec<String> = own.collect();
    for (name, _) in &note.extra {
        if !labels.contains(name) {
            labels.push(name.clone());
        }
    }
    labels
}
