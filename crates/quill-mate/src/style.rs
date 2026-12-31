use quill_book::book::{Book, By};
use quill_book::words::{acted, count, is_english, plain, told};

const LOOKS_AT: usize = 3;
const FEWEST: usize = 24;
const MOST: usize = 150;
const FIRST: usize = 70;
const PAST: [&str; 40] = [
    "was", "were", "had", "did", "said", "went", "took", "stood", "sat", "felt", "saw", "heard",
    "knew", "thought", "came", "ran", "held", "kept", "left", "found", "got", "gave", "turned",
    "looked", "asked", "could", "would", "made", "told", "fell", "began", "opened", "walked",
    "pulled", "wasn't", "didn't", "couldn't", "stepped", "smiled", "nodded",
];
const PRESENT: [&str; 44] = [
    "is", "are", "am", "i'm", "has", "does", "says", "goes", "takes", "stands", "sits", "feels",
    "sees", "hears", "knows", "thinks", "comes", "runs", "holds", "keeps", "leaves", "finds",
    "gets", "gives", "turns", "looks", "asks", "can", "makes", "tells", "falls", "begins", "opens",
    "walks", "pulls", "isn't", "doesn't", "can't", "steps", "smiles", "nods", "don't", "it's",
    "closes",
];
const OWN: [&str; 9] = [
    "i", "i'm", "i've", "i'll", "i'd", "my", "me", "myself", "mine",
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tense {
    Past,
    Present,
    #[default]
    Unknown,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Form {
    #[default]
    Prose,
    Script,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Style {
    pub tense: Tense,
    pub form: Form,
    pub is_first: bool,
    pub is_english: bool,
    pub length: usize,
}

fn found(words: &[String], known: &[&str]) -> usize {
    let is_known = |word: &&String| known.contains(&word.as_str());
    words.iter().filter(is_known).count()
}

pub fn tense(text: &str) -> Tense {
    let words = plain(text);
    let is_past =
        |word: &&String| word.len() > 4 && word.ends_with("ed") && !PAST.contains(&word.as_str());
    let past = found(&words, &PAST) + words.iter().filter(is_past).count() / 2;
    let present = found(&words, &PRESENT);
    match (past, present) {
        (0, 0) => Tense::Unknown,
        (past, present) if past > 2 * present => Tense::Past,
        (past, present) if present > past => Tense::Present,
        _ => Tense::Unknown,
    }
}

pub fn form(text: &str) -> Form {
    let has_stars = text.matches('*').count() >= 2;
    let is_line = |line: &str| {
        let name = line.split_once(':').map(|(name, _)| name);
        name.is_some_and(|name| count(name) <= 3 && name.starts_with(char::is_uppercase))
    };
    let lines: Vec<&str> = text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();
    let is_script = has_stars || !lines.is_empty() && lines.iter().all(|line| is_line(line));
    if is_script { Form::Script } else { Form::Prose }
}

pub fn telling(text: &str) -> String {
    match form(text) {
        Form::Prose => told(text),
        Form::Script => acted(text),
    }
}

pub fn is_first(text: &str) -> bool {
    let words = plain(&telling(text));
    let own = found(&words, &OWN);
    own > 0 && own * 25 >= words.len()
}

impl Style {
    pub fn of(book: &Book) -> Self {
        let own = book.pieces.iter().rev();
        let own = own.filter(|piece| piece.by == By::Writer).take(LOOKS_AT);
        let own: Vec<&str> = own.map(|piece| piece.text.as_str()).collect();
        let all = if own.is_empty() {
            book.world()
        } else {
            own.join("\n")
        };
        let Some(last) = own.first() else {
            return Self {
                is_english: is_english(&all),
                length: FIRST,
                ..Self::default()
            };
        };
        Self {
            tense: tense(&telling(&all)),
            form: form(last),
            is_first: is_first(&all),
            is_english: is_english(&all),
            length: count(last).clamp(FEWEST, MOST),
        }
    }

    pub fn most(self) -> usize {
        self.length + self.length / 2 + 10
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quill_book::samples::book;

    fn style(text: &str) -> Style {
        let mut book = book();
        book.add(By::Writer, text, Vec::new());
        book.add(By::Mate, "The bird was gone. He had left.", Vec::new());
        Style::of(&book)
    }

    #[test]
    fn the_way_of_the_writer_is_seen() {
        let own = style("Jem opens the door and she finds something inside.");
        assert_eq!((own.tense, own.form), (Tense::Present, Form::Prose));
        assert!(!own.is_first && own.is_english && own.length == FEWEST);
        let own = style("Jem opened the door. \"I am here,\" she said. \"It is cold!\"");
        assert_eq!(own.tense, Tense::Past);
        assert!(!own.is_first);
        let own = style("I push the door open and hold my breath.");
        assert!(own.is_first);
        let own = style("*opens the door* Who's there? I have a knife!");
        assert_eq!((own.form, own.is_first), (Form::Script, false));
        let own = style("Jem: Who's there?");
        assert_eq!(own.form, Form::Script);
    }

    #[test]
    fn her_pieces_are_about_as_long_as_the_last_one_of_the_writer() {
        let own = style(&"The rain goes on and on. ".repeat(12));
        assert_eq!(own.length, 72);
        assert_eq!(style(&"rain ".repeat(900)).length, MOST);
        assert!(!style("Die deur gaan oop en sy sien iets wat daar binne sit.").is_english);
    }

    #[test]
    fn a_new_story_has_a_usual_style() {
        let own = Style::of(&Book::new("a"));
        assert_eq!(
            (own.length, own.form, own.tense),
            (FIRST, Form::Prose, Tense::Unknown)
        );
        assert!(own.is_english);
    }

    #[test]
    fn a_colon_in_prose_is_no_script() {
        assert_eq!(form("She had one rule: never open the door."), Form::Prose);
        assert_eq!(form("Mara: Out!\nTobin: No."), Form::Script);
        assert_eq!(tense("A door."), Tense::Unknown);
    }
}
