use crate::book::Book;
use crate::cast::Step;
use crate::files::More;
use crate::words::{cut, is_alike, plain, root, short};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

const MOST: usize = 6000;
const MOST_ALL: usize = 20_000;
const MOST_REFUSED: usize = 200;
const NEGLECTED: usize = 3;
const NAME: usize = 120;
const TEXT: usize = 20_000;
const MOST_KNOW: usize = 1000;
const MOST_EXTRA: usize = 200;
const MOST_STEPS: usize = 400;
const PAGE: usize = 2_000_000;
pub const INSIDE: &str = "Where it is";
const NOT: [&str; 10] = [
    "not", "no", "never", "nobody", "nothing", "none", "nicht", "nie", "kein", "keine",
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    World,
    Place,
    Group,
    History,
    Rule,
    #[default]
    Thing,
    Language,
    Main,
    Side,
    Promise,
    Event,
    Style,
    Magic,
    Minor,
    Research,
    Own,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Planned,
    #[default]
    Open,
    Turned,
    Closed,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Note {
    pub id: u32,
    pub kind: Kind,
    pub name: String,
    pub text: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub steps: Vec<Step>,
    pub todo: String,
    pub knows: Vec<String>,
    pub state: State,
    pub touches: Option<u32>,
    pub chapter: Option<u32>,
    pub is_pinned: bool,
    pub is_own: bool,
    pub is_new: bool,
    pub from: Option<u32>,
    pub chat: Option<u32>,
    pub over: Option<u32>,
    pub question: String,
    pub when: String,
    pub section: String,
    pub extra: Vec<(String, String)>,
    pub pictures: Vec<String>,
    pub is_local: bool,
    #[serde(skip)]
    pub page: String,
    #[serde(skip)]
    pub more: More,
}

impl Kind {
    pub const WORLD: [Self; 8] = [
        Self::World,
        Self::Place,
        Self::Group,
        Self::Magic,
        Self::Thing,
        Self::History,
        Self::Language,
        Self::Rule,
    ];
    pub const EVENTS: [Self; 2] = [Self::Event, Self::Minor];
    pub const EXTRA: [Self; 2] = [Self::Research, Self::Style];
    pub const LINES: [Self; 3] = [Self::Main, Self::Side, Self::Promise];

    pub fn name(self) -> &'static str {
        match self {
            Self::World => "The world at large",
            Self::Place => "Places",
            Self::Group => "Peoples and groups",
            Self::History => "History and legends",
            Self::Rule => "Rules",
            Self::Thing => "Things",
            Self::Language => "Languages and names",
            Self::Main => "Main lines",
            Self::Side => "Side lines",
            Self::Promise => "Promises and open questions",
            Self::Event => "Main events",
            Self::Minor => "Minor events",
            Self::Magic => "Magic systems",
            Self::Research => "Research and notes",
            Self::Own => "Own section",
            Self::Style => "Way of writing",
        }
    }

    pub fn fields(self) -> &'static [&'static str] {
        match self {
            Self::Magic => &["Rules", "What it costs", "Limits", "Who can do it"],
            Self::Place => &[INSIDE, "What it looks and smells like", "Who lives there"],
            Self::Group => &["What they believe", "Customs", "Who leads them"],
            Self::Thing => &[INSIDE, "What it can do"],
            Self::Language => &["Sounds and names", "Words"],
            _ => &[],
        }
    }

    pub fn is_line(self) -> bool {
        matches!(self, Self::Main | Self::Side)
    }
}

impl State {
    pub const ALL: [Self; 4] = [Self::Planned, Self::Open, Self::Turned, Self::Closed];

    pub fn name(self) -> &'static str {
        match self {
            Self::Planned => "planned",
            Self::Open => "open",
            Self::Turned => "turned",
            Self::Closed => "closed",
        }
    }
}

impl Note {
    pub fn new(kind: Kind, name: &str, text: &str) -> Self {
        Self {
            kind,
            name: short(name, NAME),
            text: cut(text.trim(), TEXT),
            ..Self::default()
        }
    }

    pub fn open(text: &str) -> Self {
        Self::new(Kind::Promise, "", text)
    }

    pub fn words(&self) -> String {
        match (self.name.as_str(), self.text.as_str()) {
            ("", text) => text.to_owned(),
            (name, "") => name.to_owned(),
            (name, text) => format!("{name}: {text}"),
        }
    }

    pub fn is_empty(&self) -> bool {
        let is_bare = self.name.is_empty() && self.text.is_empty();
        is_bare && self.page.trim().is_empty() && self.extra.iter().all(|(_, text)| text.is_empty())
    }

    pub fn is_over(&self) -> bool {
        self.over.is_some() || self.kind.is_line() && self.state == State::Closed
    }

    fn checked(mut self) -> Self {
        self.name = short(&self.name, NAME);
        self.text = cut(self.text.trim(), TEXT);
        self.todo = short(&self.todo, TEXT);
        self.question = short(&self.question, TEXT);
        self.knows.truncate(MOST_KNOW);
        self.when = short(&self.when, NAME);
        self.extra.truncate(MOST_EXTRA);
        self.steps.truncate(MOST_STEPS);
        for (_, text) in &mut self.extra {
            *text = cut(text.trim(), TEXT);
        }
        self.pictures.truncate(MOST_EXTRA);
        self.page = cut(&self.page, PAGE);
        self
    }

    fn is_same(&self, other: &Self) -> bool {
        let is_named = !self.name.is_empty() && plain(&self.name) == plain(&other.name);
        let is_free = self.name.is_empty() || Kind::EVENTS.contains(&self.kind);
        self.kind == other.kind && (is_named && !is_free || is_free && self.is_like(other))
    }

    fn is_like(&self, other: &Self) -> bool {
        let is_named = !self.name.is_empty() && !other.name.is_empty();
        let (one, two) = if is_named {
            (self.text.clone(), other.text.clone())
        } else {
            (self.words(), other.words())
        };
        let is_not = |text: &str| plain(text).iter().any(|word| NOT.contains(&word.as_str()));
        plain(&one) == plain(&two) || is_not(&one) == is_not(&two) && is_alike(&one, &two)
    }
}

pub fn roots(text: &str) -> BTreeSet<String> {
    let words = plain(text).into_iter();
    let words = words.filter(|word| word.chars().count() > 3);
    words.map(|word| root(&word).to_owned()).collect()
}

impl Book {
    pub fn check_notes(&mut self) {
        let known = std::mem::take(&mut self.notes).into_iter();
        let known = known.map(Note::checked).filter(|note| !note.is_empty());
        self.notes = known.collect();
        self.notes.truncate(MOST_ALL);
        self.refused.truncate(MOST_REFUSED);
    }

    fn keep_few_notes(&mut self) {
        while self.notes.len() > MOST {
            let free = |note: &&Note| !note.is_pinned && !note.is_own;
            let oldest = self.notes.iter().filter(free);
            let oldest = oldest.min_by_key(|note| (!note.is_over(), note.id));
            let Some(id) = oldest.map(|note| note.id) else {
                return;
            };
            self.notes.retain(|note| note.id != id);
        }
    }

    pub fn note(&mut self, note: Note) -> u32 {
        let id = self.next_id();
        self.notes.push(Note { id, ..note });
        self.keep_few_notes();
        id
    }

    pub fn learn(&mut self, note: Note, from: u32) {
        let words = note.words();
        let is_refused = |known: &String| *known == words || is_alike(known, &words);
        if note.is_empty() || self.refused.iter().any(is_refused) {
            return;
        }
        let is_known = |known: &Note| !known.is_over() && known.is_same(&note);
        if let Some(known) = self.notes.iter_mut().find(|known| is_known(known)) {
            if known.is_like(&note) {
                return;
            }
            if known.is_own {
                known.question = note.text;
                return;
            }
            known.over = Some(from);
        }
        self.note(Note {
            from: Some(from),
            is_new: true,
            ..note
        });
    }

    pub fn settle(&mut self, id: u32, by: u32) {
        let Some(note) = self.notes.iter_mut().find(|note| note.id == id) else {
            return;
        };
        if note.is_own || note.kind.is_line() {
            note.question = "The text seems to end this.".into();
        } else if note.over.is_none() {
            note.over = Some(by);
        }
    }

    pub fn touch(&mut self, id: u32, chapter: u32) {
        if let Some(note) = self.notes.iter_mut().find(|note| note.id == id) {
            note.chapter = Some(chapter);
        }
    }

    pub fn is_neglected(&self, note: &Note) -> bool {
        let is_running = matches!(note.state, State::Open | State::Turned);
        let last = note.chapter.map(|chapter| self.order(chapter));
        let now = self.order(self.now);
        let is_long_ago = last.is_some_and(|last| last + NEGLECTED <= now);
        note.kind.is_line() && is_running && is_long_ago
    }

    pub fn source(&self, note: &Note) -> String {
        let piece = note.from.and_then(|id| self.place_of(id));
        let chat = note.chat.and_then(|id| self.chat(id));
        match (piece, chat) {
            (_, Some(chat)) => format!("chat \u{201c}{}\u{201d}", chat.title),
            _ if note.is_own => "written by you".into(),
            (Some(place), _) => self.heading(self.pieces[place].chapter),
            _ => "noted earlier".into(),
        }
    }

    pub fn answer_question(&mut self, id: u32, is_taken: bool) {
        let Some(note) = self.notes.iter_mut().find(|note| note.id == id) else {
            return;
        };
        let question = std::mem::take(&mut note.question);
        if is_taken && note.kind.is_line() {
            note.state = State::Closed;
        } else if is_taken {
            note.text = question;
        }
    }

    pub fn see_notes(&mut self, kinds: &[Kind]) {
        let shown = self.notes.iter_mut();
        let shown = shown.filter(|note| kinds.contains(&note.kind));
        shown.for_each(|note| note.is_new = false);
    }

    pub fn open_points(&self) -> Vec<&Note> {
        let is_open = |note: &&Note| Kind::LINES.contains(&note.kind) && !note.is_over();
        self.notes.iter().filter(is_open).collect()
    }

    pub fn forget(&mut self, pieces: &BTreeSet<u32>) {
        let has = |id: Option<u32>| id.is_some_and(|id| pieces.contains(&id));
        self.forget_facts(pieces);
        let stays = |note: &Note| {
            note.is_own || note.is_pinned || !note.steps.is_empty() || !has(note.from)
        };
        let used = self.used_lines(stays);
        self.notes
            .retain(|note| stays(note) || used.contains(&note.id));
        self.stage.keep_steps(|from| !pieces.contains(&from));
        for note in &mut self.notes {
            if has(note.over) {
                note.over = None;
            }
        }
    }

    pub fn change_note(&mut self, id: u32, name: &str, text: &str) {
        if let Some(note) = self.notes.iter_mut().find(|note| note.id == id) {
            let new = Note::new(note.kind, name, text);
            (note.name, note.text, note.is_own) = (new.name, new.text, true);
            note.question.clear();
            (note.is_new, note.chat) = (false, None);
        }
        self.notes.retain(|note| note.id != id || !note.is_empty());
    }

    pub fn pin_note(&mut self, id: u32, is_pinned: bool) {
        if let Some(note) = self.notes.iter_mut().find(|note| note.id == id) {
            note.is_pinned = is_pinned;
        }
    }

    pub fn remove_note(&mut self, id: u32) {
        let Some(place) = self.notes.iter().position(|note| note.id == id) else {
            return;
        };
        let note = self.notes.remove(place);
        self.refused.push(note.words());
        let many = self.refused.len().saturating_sub(MOST_REFUSED);
        self.refused.drain(..many);
    }

    pub fn world(&self) -> String {
        let world = self.notes.iter().filter(|note| note.kind == Kind::World);
        world.map(Note::words).collect::<Vec<_>>().join(" ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::samples::book;

    fn thing(name: &str, text: &str) -> Note {
        Note::new(Kind::Thing, name, text)
    }

    fn now(book: &Book) -> Vec<String> {
        let known = book.notes.iter().filter(|note| !note.is_over());
        known.map(Note::words).collect()
    }

    #[test]
    fn a_later_note_takes_the_place_of_an_older_one_until_its_piece_goes() {
        let mut book = book();
        book.learn(thing("the silver key", "Jem has it."), 5);
        book.learn(thing("The silver key", "Jem has it."), 6);
        assert_eq!(now(&book), ["the silver key: Jem has it."]);
        book.learn(thing("the silver key", "Mara has taken it."), 7);
        assert_eq!(now(&book), ["the silver key: Mara has taken it."]);
        book.forget(&BTreeSet::from([7]));
        assert_eq!(now(&book), ["the silver key: Jem has it."]);
        book.forget(&BTreeSet::from([5]));
        assert!(book.notes.is_empty());
    }

    #[test]
    fn what_the_writer_wrote_is_never_changed_and_what_was_deleted_stays_away() {
        let mut book = book();
        book.learn(thing("the bell", "It is cracked."), 5);
        let id = book.notes[0].id;
        book.change_note(id, "the bell", "It never rings.");
        book.learn(thing("the bell", "It rings loudly."), 6);
        book.forget(&BTreeSet::from([5, 6]));
        assert_eq!(now(&book), ["the bell: It never rings."]);
        assert_eq!(book.notes[0].question, "It rings loudly.");
        book.answer_question(id, false);
        assert!(book.notes[0].question.is_empty());
        book.remove_note(id);
        book.learn(thing("the bell", "It never rings."), 8);
        assert!(book.notes.is_empty());
        book.learn(thing("a coat", ""), 8);
        book.change_note(book.notes[0].id, "", " ");
        assert!(book.notes.is_empty());
    }

    #[test]
    fn open_points_are_settled_and_come_back() {
        let mut book = book();
        book.learn(Note::open("Who rang the bell last night?"), 3);
        book.learn(Note::open("Mara promised to pay on Friday."), 3);
        assert_eq!(book.open_points().len(), 2);
        book.settle(book.open_points()[0].id, 9);
        assert_eq!(book.open_points().len(), 1);
        book.forget(&BTreeSet::from([9]));
        assert_eq!(book.open_points().len(), 2);
    }

    #[test]
    fn a_line_is_closed_by_the_writer_and_missed_when_nobody_touches_it() {
        let mut book = book();
        let id = book.note(Note {
            state: State::Turned,
            ..Note::new(Kind::Main, "The heir", "Who gets the inn?")
        });
        book.touch(id, book.now);
        book.settle(id, 3);
        assert!(!book.notes[0].is_over() && !book.notes[0].question.is_empty());
        for _ in 0..NEGLECTED {
            assert!(!book.is_neglected(&book.notes[0]));
            book.new_chapter("");
        }
        assert!(book.is_neglected(&book.notes[0]));
        book.answer_question(id, true);
        assert!(book.notes[0].is_over() && !book.is_neglected(&book.notes[0]));
    }

    #[test]
    fn old_notes_go_first_and_pinned_ones_never() {
        let mut book = book();
        book.learn(thing("the first", "It is pinned."), 1);
        book.pin_note(book.notes[0].id, true);
        for count in 0..MOST + 20 {
            book.learn(thing(&format!("thing {count}"), &format!("n{count}")), 1);
        }
        assert_eq!(book.notes.len(), MOST);
        assert_eq!(book.notes[0].name, "the first");
        assert_eq!(book.notes[1].name, "thing 21");
    }
}
