mod field;

use crate::app::command::Command;
use crate::app::popup::{Item, Popup, Target, item};
use crate::app::project::Project;
use crate::app::{App, Message, focus};
use crate::kit::Element;
use crate::page::Found;
use crate::play::seat::Seat;
use crate::settings::Dirs;
pub use field::{Asked, Where, asks, new_text};
use iced::{Point, Task};
use quill_book::Spelling;
use quill_book::files::write_whole;
use quill_book::pages::Place;
use quill_spell::{Kind, Speller, root};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{ErrorKind, Read};
use std::path::PathBuf;
use std::rc::Rc;

const LARGEST: u64 = 4 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Act {
    Put(Place, Place, String),
    Know(String, bool),
    Forget(String, bool),
    Pass(String),
    MarkAgain(String),
    Next(bool),
    Switch,
    Kind(Kind),
    In(Where, Box<Act>),
    Swap(Asked, String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Word {
    pub found: Found,
    pub likes: Vec<String>,
}

#[derive(Debug, Default)]
pub struct Words {
    file: PathBuf,
    all: Vec<String>,
    print: Option<u64>,
    speller: Option<Rc<Speller>>,
}

fn print(kind: Kind, all: &[String], names: &[String], book: &quill_book::Book) -> u64 {
    let mut hasher = DefaultHasher::new();
    (kind, all, names).hash(&mut hasher);
    (&book.spelling.words, &book.spelling.passed).hash(&mut hasher);
    book.known_names().for_each(|name| name.hash(&mut hasher));
    hasher.finish()
}

fn speller(kind: Kind, all: &[String], book: &quill_book::Book) -> Speller {
    let mut speller = Speller::new(kind);
    let Spelling { words, passed, .. } = &book.spelling;
    let words = all.iter().chain(words).map(String::as_str);
    words
        .chain(book.known_names())
        .for_each(|own| speller.learn(own));
    passed.iter().for_each(|own| speller.pass(own));
    speller
}

impl Words {
    pub fn read(dirs: &Dirs) -> Self {
        let mut words = Self {
            file: dirs.data.join("words.txt"),
            ..Self::default()
        };
        let _ = words.read_again();
        words
    }

    pub fn speller(&self) -> Option<Rc<Speller>> {
        self.speller.clone()
    }

    pub fn new_speller(&self, kind: Kind, book: &quill_book::Book) -> Speller {
        speller(kind, &self.all, book)
    }

    fn read_again(&mut self) -> Result<(), String> {
        let told = |error: std::io::Error| format!("{}: {error}", self.file.display());
        let file = match std::fs::File::open(&self.file) {
            Ok(file) => file,
            Err(error) if error.kind() == ErrorKind::NotFound => {
                self.all.clear();
                return Ok(());
            }
            Err(error) => return Err(told(error)),
        };
        let mut text = String::new();
        file.take(LARGEST).read_to_string(&mut text).map_err(told)?;
        let words = text.lines().map(str::trim).filter(|word| !word.is_empty());
        self.all = words.map(str::to_owned).collect();
        Ok(())
    }

    fn change(&mut self, change: impl FnOnce(&mut Vec<String>)) -> Result<(), String> {
        self.read_again()?;
        change(&mut self.all);
        let text: String = self.all.iter().map(|word| format!("{word}\n")).collect();
        write_whole(&self.file, text.as_bytes()).map_err(|error| error.to_string())
    }

    fn know(&mut self, word: &str) -> Result<(), String> {
        self.change(|all| {
            if !all.iter().any(|known| known == word) {
                all.push(word.to_owned());
            }
        })
    }

    fn forget(&mut self, word: &str) -> Result<(), String> {
        self.change(|all| all.retain(|known| known != word))
    }
}

fn place(is_for_all: bool) -> &'static str {
    if is_for_all {
        "the words of all books"
    } else {
        "the words of this book"
    }
}

impl Project {
    pub(crate) fn spell(&mut self, speller: Option<&Rc<Speller>>) {
        self.page.spell(speller);
        for own in &mut self.opens {
            own.page.spell(speller);
        }
    }

    pub fn spelling_kind(&self) -> Option<Kind> {
        Kind::of(&self.book.language)
    }
}

impl App {
    pub(crate) fn has_spelling(&self) -> bool {
        let kind = self.project.as_ref().and_then(Project::spelling_kind);
        self.settings.has_spelling && kind.is_some()
    }

    pub(crate) fn keep_spelling(&mut self) {
        let has_spelling = self.settings.has_spelling;
        let Some(project) = &mut self.project else {
            return;
        };
        let names = self.partner.seat.as_ref().map(Seat::start_names);
        let names = names.unwrap_or_default();
        let words = &mut self.words;
        let Some(kind) = project.spelling_kind().filter(|_| has_spelling) else {
            (words.print, words.speller) = (None, None);
            return project.spell(None);
        };
        let new = Some(print(kind, &words.all, &names, &project.book));
        if words.print != new {
            let mut speller = speller(kind, &words.all, &project.book);
            names.iter().for_each(|name| speller.learn(name));
            words.speller = Some(Rc::new(speller));
            words.print = new;
        }
        project.spell(words.speller.as_ref());
    }

    pub(crate) fn spelling_tool(&self) -> Element<'_> {
        let hint = "Mark the words that are not known";
        let kind = self.project.as_ref().and_then(Project::spelling_kind);
        let switch = Command::Spell(Act::Switch);
        self.tool(
            "spell-check",
            hint,
            self.has_spelling(),
            switch,
            kind.is_some(),
        )
    }

    pub(crate) fn look_for_words(&mut self) {
        if let Err(error) = self.words.read_again() {
            self.tell(error, None);
        }
    }

    pub(crate) fn word_here(&self) -> Option<Word> {
        let paper = self.paper_in_use();
        let page = self.project.as_ref()?.page_of(paper);
        let found = page.wrong_at(page.at)?;
        let likes = self.words.speller.as_ref()?.likes(&found.text);
        Some(Word { found, likes })
    }

    pub(crate) fn known_items(&self, project: &Project) -> Vec<Item> {
        let page = project.page_of(self.paper_in_use());
        let found = page.word_at(page.at).filter(|_| self.has_spelling());
        let items = found.map(|own| self.own_items(&own.text, &own.trace, Command::Spell));
        items.unwrap_or_default()
    }

    fn own_items(&self, text: &str, trace: &str, does: impl Fn(Act) -> Command) -> Vec<Item> {
        let Some(project) = &self.project else {
            return Vec::new();
        };
        let Spelling { words, passed, .. } = &project.book.spelling;
        let mut items = Vec::new();
        for (all, is_for_all) in [(words, false), (&self.words.all, true)] {
            let mut own = all.iter();
            if let Some(word) = own.find(|word| root(word) == root(text)) {
                let name = format!("Take out of {}", place(is_for_all));
                let forget = Act::Forget(word.clone(), is_for_all);
                items.push(item("minus", &name, does(forget)));
            }
        }
        if passed.iter().any(|own| own == trace) {
            let again = does(Act::MarkAgain(trace.to_owned()));
            items.push(item("spell-check", "Mark this word again", again));
        }
        items
    }

    pub(crate) fn open_text_menu(&mut self, at: Point) -> Task<Message> {
        let target = self.word_here().map_or(Target::Text, Target::Word);
        let paper = self.paper_in_use();
        let project = self.project.as_mut();
        let is_asked = project.is_some_and(|project| {
            let page = project.sought(paper).1;
            std::mem::take(&mut page.is_asking)
        });
        let task = self.open_popup(Popup::Menu(target, at));
        self.menu_row = is_asked.then_some(0);
        task
    }

    fn go_to_word(&mut self, is_back: bool) {
        let paper = self.paper_in_use();
        let has_spelling = self.has_spelling();
        let Some(project) = &mut self.project else {
            return;
        };
        let page = project.sought(paper).1;
        if let Some(found) = page.next_wrong(is_back) {
            page.select(found.from, found.until);
            page.is_asking = true;
            return;
        }
        let text = if has_spelling {
            "Every word is known."
        } else {
            "The spelling is not checked: it is switched off, or the book is not in English."
        };
        self.tell(text, None);
    }

    fn change_words(&mut self, word: &str, is_for_all: bool, is_known: bool) {
        let changed = match (is_for_all, is_known) {
            (true, true) => self.words.know(word),
            (true, false) => self.words.forget(word),
            (false, _) => {
                if let Some(project) = &mut self.project {
                    project.set(|book| {
                        if is_known {
                            book.spelling.add(word);
                        } else {
                            book.spelling.drop_word(word);
                        }
                    });
                }
                Ok(())
            }
        };
        if let Err(error) = changed {
            return self.tell(format!("The word was not kept: {error}"), None);
        }
        if is_known {
            let text = format!("\u{201c}{word}\u{201d} is in {} now.", place(is_for_all));
            let undo = Act::Forget(word.to_owned(), is_for_all);
            self.tell(text, Some(Command::Spell(undo)));
        }
    }

    pub(crate) fn follow_spelling(&mut self, act: Act) -> Task<Message> {
        if let Act::In(place, act) = act {
            return self.spell_in(&place, *act);
        }
        self.spell(act);
        if self.popup.is_some() {
            return Task::none();
        }
        focus(self.paper_in_use().id())
    }

    fn spell(&mut self, act: Act) {
        let paper = self.paper_in_use();
        match act {
            Act::Put(from, until, text) => {
                if let Some(project) = &mut self.project {
                    project.put_word(paper, from, until, &text);
                }
            }
            Act::Know(word, is_for_all) => self.change_words(&word, is_for_all, true),
            Act::Forget(word, is_for_all) => self.change_words(&word, is_for_all, false),
            Act::Pass(trace) => {
                if let Some(project) = &mut self.project {
                    project.set(|book| book.spelling.pass(&trace));
                }
                let undo = Command::Spell(Act::MarkAgain(trace));
                self.tell("The word is ignored at this place.", Some(undo));
            }
            Act::MarkAgain(trace) => {
                if let Some(project) = &mut self.project {
                    project.set(|book| book.spelling.mark_again(&trace));
                }
            }
            Act::Next(is_back) => self.go_to_word(is_back),
            Act::Switch => self.settings.has_spelling = !self.settings.has_spelling,
            Act::Kind(kind) => {
                if let Some(project) = &mut self.project {
                    project.change_things(|book| kind.language().clone_into(&mut book.language));
                }
            }
            Act::In(..) | Act::Swap(..) => {}
        }
    }
}

pub(crate) fn items(word: &Word) -> Vec<Item> {
    let Found {
        from,
        until,
        text,
        trace,
    } = &word.found;
    let put = |like: &str| Act::Put(*from, *until, like.to_owned());
    word_items(text, trace, &word.likes, put, Command::Spell)
}

fn word_items(
    text: &str,
    trace: &str,
    likes: &[String],
    put: impl Fn(&str) -> Act,
    does: impl Fn(Act) -> Command,
) -> Vec<Item> {
    let line = |symbol, name: &str, act| item(symbol, name, does(act));
    let mut items: Vec<Item> = likes.iter().map(|like| line("", like, put(like))).collect();
    if items.is_empty() {
        let nothing = line("", "No word is like it", Act::Next(false));
        items.push(nothing.only_if(false));
    }
    let know = |is_for_all| Act::Know(root(text).to_owned(), is_for_all);
    items.push(line("plus", "Add to the words of this book", know(false)).apart());
    items.push(line("library", "Add to the words of all books", know(true)));
    items.push(line("check", "Ignore here", Act::Pass(trace.to_owned())));
    items
}
