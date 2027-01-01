use super::dead;
use super::style::telling;
use quill_book::book::{Book, By, Card, Owner};
use quill_book::chance::{Chance, mixed};
use quill_book::words::{has_words, plain, sentences};
use std::collections::HashSet;

const UNSEEN: usize = 6;
const NEAR: usize = 8;
const LATEST: usize = 3;
const KNOWN: f32 = 0.5;
const BEGUN: u32 = 2;
const LEADS: [&str; 5] = ["a", "an", "another", "some", "one"];
const ANYBODY: [&str; 4] = ["somebody", "someone", "strangers", "footsteps"];
const PEOPLE: [&str; 30] = [
    "man",
    "woman",
    "stranger",
    "voice",
    "figure",
    "customer",
    "guest",
    "visitor",
    "neighbour",
    "neighbor",
    "guard",
    "clerk",
    "servant",
    "maid",
    "waiter",
    "waitress",
    "nurse",
    "officer",
    "driver",
    "colleague",
    "coworker",
    "assistant",
    "librarian",
    "shopkeeper",
    "owner",
    "cleaner",
    "crowd",
    "couple",
    "friend",
    "girl",
];
const ACTS: [&str; 46] = [
    "is", "was", "has", "had", "says", "said", "stands", "stood", "comes", "came", "sits", "sat",
    "goes", "went", "runs", "ran", "sees", "saw", "speaks", "spoke", "takes", "took", "holds",
    "held", "lets", "let", "puts", "put", "shakes", "shook", "lies", "lay", "falls", "fell",
    "keeps", "kept", "makes", "made", "gives", "gave", "rises", "rose", "leans", "tells", "told",
    "sets",
];
const COMES: [&str; 20] = [
    "footsteps approach",
    "footsteps approached",
    "footsteps echo",
    "footsteps echoed",
    "footsteps sound",
    "sound of footsteps",
    "bell above the door",
    "bell over the door",
    "door swings open",
    "door swung open",
    "door creaks open",
    "door creaked open",
    "door flies open",
    "door flew open",
    "door bursts open",
    "door burst open",
    "door opens",
    "door opened",
    "walks in on them",
    "walked in on them",
];
const NO_NAMES: [&str; 22] = [
    "i",
    "god",
    "jesus",
    "christ",
    "monday",
    "tuesday",
    "wednesday",
    "thursday",
    "friday",
    "saturday",
    "sunday",
    "january",
    "february",
    "march",
    "april",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
];

fn is_shared(card: &Card) -> bool {
    card.owner == Owner::Shared
}

pub fn leave_out_unseen(book: &mut Book) -> bool {
    let range = book.range(book.now);
    let pieces = &book.pieces[range];
    let is_told = pieces.len() >= UNSEEN;
    let texts: Vec<Vec<String>> = pieces.iter().map(|piece| plain(&piece.text)).collect();
    let mut has_changed = false;
    for card in &mut book.stage.cast {
        let is_seen = || texts.iter().any(|words| card.is_named(words));
        let is_out = card.is_unnamed() || is_told && !is_seen();
        if card.is_here && is_shared(card) && is_out {
            card.is_here = false;
            has_changed = true;
        }
    }
    has_changed
}

pub fn names_away(book: &Book, text: &str) -> bool {
    let words = plain(text);
    let cast = book.stage.cast.iter();
    let mut away = cast.filter(|card| is_shared(card) && !card.is_here);
    away.any(|card| card.is_named(&words))
}

pub fn is_near(book: &Book, card: &Card) -> bool {
    let mut near = book.pieces.iter().rev().take(NEAR);
    near.any(|piece| card.is_named(&plain(&piece.text)))
}

fn is_act(word: &str) -> bool {
    let has_end = word.ends_with("ed") || word.ends_with('s') && !word.ends_with("ss");
    ACTS.contains(&word) || word.len() > 3 && has_end && !word.contains('\'')
}

fn names_of(text: &str) -> HashSet<String> {
    let mut names = HashSet::new();
    for sentence in sentences(text) {
        let mut is_first = true;
        for word in sentence.split_whitespace() {
            let is_after = word.starts_with(['"', '\u{201c}', '*', '\u{2014}']);
            let bare = word.trim_matches(|letter: char| !letter.is_alphanumeric());
            let is_name = bare.chars().next().is_some_and(char::is_uppercase)
                && bare.chars().skip(1).all(char::is_lowercase);
            if is_name && !is_first && !is_after {
                names.insert(bare.to_lowercase());
            }
            is_first = word.ends_with(['.', '!', '?', ':', '"', '\u{201d}', '\u{2026}']);
        }
    }
    names
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Gate {
    #[default]
    Open,
    Known,
    Shut,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Late {
    #[default]
    Nobody,
    Waits(u32),
    Came(u32),
}

impl Late {
    fn is_due(self, many: u32) -> bool {
        match self {
            Self::Nobody => false,
            Self::Waits(since) => many > since,
            Self::Came(at) => many == at,
        }
    }
}

fn answers(book: &Book) -> u32 {
    let answers = book.pieces.iter().filter(|piece| piece.by == By::Mate);
    u32::try_from(answers.count()).unwrap_or(u32::MAX)
}

pub fn put_off(book: &Book, late: &mut Late) {
    let one_in = book.way.guests.one_in();
    if one_in.is_some_and(|one_in| is_due(book, one_in)) {
        *late = Late::Waits(answers(book));
    }
}

fn is_due(book: &Book, one_in: u32) -> bool {
    let many = answers(book);
    let seed = book
        .title
        .bytes()
        .fold(7, |sum, byte| mixed(sum, byte.into()));
    let place = mixed(seed.wrapping_add(many / one_in), 11) % one_in;
    many >= BEGUN && many % one_in == place
}

pub fn guest(book: &Book, names: &[String], late: &mut Late, chance: &mut Chance) -> Option<Guest> {
    let one_in = book.way.guests.one_in()?;
    let many = answers(book);
    if late.is_due(many) {
        *late = Late::Came(many);
    } else if !is_due(book, one_in) {
        return None;
    }
    let dead = dead::dead(book);
    let away = book.stage.cast.iter().filter(|card| {
        let is_free = is_shared(card) && !card.is_here && !card.is_unnamed();
        is_free && !dead.contains(&card.name)
    });
    let away: Vec<&Card> = away.collect();
    let is_known = !away.is_empty() && chance.part() < KNOWN;
    let known = is_known.then(|| away[chance.number() as usize % away.len()]);
    Some(match known {
        Some(card) => Guest {
            name: card.name.clone(),
            line: format!(
                "In this turn {} comes into the scene, for a reason of their own that fits to what was told before. Show how they come in and let them say or do one thing.",
                card.name
            ),
        },
        None => Guest {
            name: String::new(),
            line: format!(
                "In this turn somebody new comes into the scene: one person who fits to this place and this hour, with a name ({}), with work of their own and a reason to be here. Show how they come in and let them say or do one thing.",
                names.join(" or ")
            ),
        },
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Guest {
    pub name: String,
    pub line: String,
}

pub struct Door<'a> {
    is_shut: bool,
    away: Vec<&'a Card>,
    new: HashSet<String>,
    before: Vec<String>,
}

impl<'a> Door<'a> {
    pub fn of(book: &'a Book, gate: Gate, wishes: &[String], text: &str) -> Option<Self> {
        (gate != Gate::Open).then(|| Self::closed(book, gate == Gate::Shut, wishes, text))
    }

    fn closed(book: &'a Book, is_shut: bool, wishes: &[String], text: &str) -> Self {
        let mut last = book.pieces.iter().rev().take(LATEST);
        let last = last.find(|piece| piece.by == By::Writer);
        let last = last.map(|piece| piece.text.as_str());
        let asked = last.into_iter().chain(wishes.iter().map(String::as_str));
        let asked: Vec<Vec<String>> = asked.map(plain).collect();
        let is_away = |card: &&Card| {
            let is_asked = || asked.iter().any(|words| card.is_named(words));
            !card.is_here && card.owner != Owner::Writer && !card.is_unnamed() && !is_asked()
        };
        let near = book.pieces.iter().rev().take(NEAR);
        let near = near.flat_map(|piece| plain(&piece.text));
        let before: Vec<String> = near.chain(asked.iter().flatten().cloned()).collect();
        let mut new = names_of(text);
        if !new.is_empty() {
            let notes = book.notes.iter();
            let notes = notes.flat_map(|note| [note.name.as_str(), note.text.as_str()]);
            let texts = book.pieces.iter().map(|piece| piece.text.as_str());
            let wishes = wishes.iter().map(String::as_str);
            let known = texts.chain(notes).chain(wishes).flat_map(plain);
            let known: HashSet<String> = known.collect();
            let cards = book.stage.cast.iter().flat_map(Card::names);
            let cards: HashSet<String> = cards.collect();
            new.retain(|name| {
                let is_known = known.contains(name) || cards.contains(name);
                !is_known && !NO_NAMES.contains(&name.as_str())
            });
        }
        Self {
            is_shut,
            away: book.stage.cast.iter().filter(is_away).collect(),
            new,
            before,
        }
    }

    fn is_new(&self, words: &[String], at: usize) -> bool {
        let is_led = at.checked_sub(1).is_some_and(|at| {
            let lead = words[at].as_str();
            ["the", "a", "an", "his", "her", "their", "my", "your"].contains(&lead)
        });
        let acts = words.get(at + 1).is_some_and(|word| is_act(word));
        let says = at.checked_sub(1).is_some_and(|at| is_act(&words[at]));
        !is_led && self.new.contains(&words[at]) && (acts || says)
    }

    fn is_somebody(&self, words: &[String], at: usize) -> bool {
        let word = words[at].as_str();
        let has = |place: Option<usize>, known: &[&str]| {
            let word = place.and_then(|place| words.get(place));
            word.is_some_and(|word| known.contains(&word.as_str()))
        };
        let near = [1, 2].map(|back| at.checked_sub(back));
        let is_like = [1, 2, 3].map(|back| at.checked_sub(back));
        let is_like = is_like.into_iter().any(|at| has(at, &["like", "as", "if"]));
        let is_led = near.into_iter().any(|at| has(at, &LEADS));
        let is_one = ANYBODY.contains(&word) || PEOPLE.contains(&word) && is_led;
        let acts = [1, 2].iter().any(|next| {
            let next = words.get(at + next);
            next.is_some_and(|word| is_act(word))
        });
        is_one && acts && !is_like && !self.before.iter().any(|own| own == word)
    }

    pub fn is_opened_by(&self, sentence: &str) -> bool {
        let words = plain(&telling(sentence));
        let comes = COMES.iter().any(|phrase| {
            let phrase = plain(phrase);
            has_words(&words, &phrase) && !has_words(&self.before, &phrase)
        });
        let acts = |card: &&Card| {
            let place = card.named_at(&words);
            place.is_some_and(|place| {
                let next = words.get(place.end).is_some_and(|word| is_act(word));
                let before = place.start.checked_sub(1);
                next || before.is_some_and(|at| is_act(&words[at]))
            })
        };
        let mut places = 0..words.len();
        if self.is_shut {
            comes
                || self.away.iter().any(|card| card.is_named(&words))
                || places.any(|at| self.is_new(&words, at) || self.is_somebody(&words, at))
        } else {
            self.away.iter().any(acts) || places.any(|at| self.is_new(&words, at))
        }
    }

    pub fn is_open(&self, text: &str) -> bool {
        sentences(text)
            .iter()
            .any(|sentence| self.is_opened_by(sentence))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quill_book::Guests;
    use quill_book::samples::book;

    fn is_shut_for(book: &Book, wishes: &[String], text: &str) -> bool {
        let door = Door::of(book, Gate::Shut, wishes, text);
        door.is_some_and(|door| door.is_open(text))
    }

    fn with(names: &[&str]) -> Book {
        let mut book = book();
        for name in names {
            book.stage.add(Card::new(name, Owner::Shared));
        }
        book
    }

    fn here(book: &Book) -> Vec<&str> {
        book.stage.here().map(|card| card.name.as_str()).collect()
    }

    #[test]
    fn who_was_never_in_the_text_is_not_there() {
        let mut book = with(&["Eamon", "New character", "Odile"]);
        book.stage.card_mut("Tobin").unwrap().is_here = false;
        assert!(leave_out_unseen(&mut book));
        assert_eq!(here(&book), ["Jem", "Mara", "Eamon", "Odile"]);
        for text in [
            "Jem reads a new book.",
            "Mara nods.",
            "Odile waits.",
            "Jem reads on.",
            "Mara sits down.",
            "Jem laughs.",
        ] {
            book.add(By::Writer, text, Vec::new());
        }
        assert!(leave_out_unseen(&mut book));
        assert_eq!(here(&book), ["Jem", "Mara", "Odile"]);
        assert!(!leave_out_unseen(&mut book));
    }

    #[test]
    fn nobody_comes_through_the_door_of_a_scene() {
        let mut book = with(&["Olive"]);
        book.stage.card_mut("Olive").unwrap().is_here = false;
        book.add(By::Writer, "Jem kisses Mara.", Vec::new());
        for text in [
            "Across the room, Olive looked up from her book.",
            "\"Oh!\" Olive said.",
            "Mara laughs. In the doorway, Marcus clears his throat.",
            "A man steps out of the dark.",
            "Somebody coughs behind the shelf.",
            "The bell above the door rings.",
            "The door swings open.",
        ] {
            assert!(is_shut_for(&book, &[], text), "{text}");
        }
        for text in [
            "Mara pulls Jem closer and laughs.",
            "Mara opens the door of the stove. Her Egyptian sheets are warm.",
            "She holds on like a man who drowns.",
            "\"Olive oil,\" Mara says, \"is what the lamp needs.\"",
            "Heat rises in the room. Fingers slide over the wall.",
            "On Sunday nobody works, Mara thinks.",
        ] {
            assert!(!is_shut_for(&book, &[], text), "{text}");
        }
    }

    #[test]
    fn the_writer_may_bring_somebody_in() {
        let mut book = with(&["Olive"]);
        book.stage.card_mut("Olive").unwrap().is_here = false;
        let text = "Olive stands in the door and stares.";
        assert!(is_shut_for(&book, &[], text));
        assert!(!is_shut_for(&book, &["let Olive come in".into()], text));
        book.add(By::Writer, "Olive comes in.", Vec::new());
        assert!(!is_shut_for(&book, &[], text));
    }

    #[test]
    fn with_people_of_a_place_only_named_ones_are_kept_out() {
        let mut book = with(&["Olive"]);
        book.stage.card_mut("Olive").unwrap().is_here = false;
        let is_open = |text: &str| {
            let door = Door::of(&book, Gate::Known, &[], text);
            door.is_some_and(|door| door.is_open(text))
        };
        for text in ["Olive nods from the door.", "In the doorway Marcus laughs."] {
            assert!(is_open(text), "{text}");
        }
        for text in [
            "A waiter brings the soup.",
            "Mara thinks of Olive.",
            "The door opens, and the wind comes in.",
        ] {
            assert!(!is_open(text), "{text}");
        }
        assert!(Door::of(&book, Gate::Open, &[], "Olive nods.").is_none());
    }

    #[test]
    fn a_guest_who_was_put_off_comes_in_the_next_turn() {
        let mut book = with(&[]);
        book.way.guests = Guests::Seldom;
        let names = ["Ilse".to_owned()];
        let (mut late, mut chance) = (Late::default(), Chance::from(7));
        book.pieces.clear();
        while !is_due(&book, 20) {
            put_off(&book, &mut late);
            assert_eq!(late, Late::Nobody);
            book.add(By::Mate, "Mara nods.", Vec::new());
        }
        put_off(&book, &mut late);
        book.add(By::Mate, "Mara nods.", Vec::new());
        assert!(!is_due(&book, 20));
        for _ in 0..2 {
            assert!(guest(&book, &names, &mut late, &mut chance).is_some());
        }
        book.add(By::Mate, "Mara nods.", Vec::new());
        assert!(guest(&book, &names, &mut late, &mut chance).is_none());
        book.way.guests = Guests::Never;
        late = Late::Waits(0);
        assert!(guest(&book, &names, &mut late, &mut chance).is_none());
    }

    #[test]
    fn guests_come_as_often_as_it_was_chosen() {
        let mut book = with(&["Olive"]);
        book.stage.card_mut("Olive").unwrap().is_here = false;
        let names = ["Ilse".to_owned(), "Bram".to_owned()];
        let mut chance = Chance::from(7);
        for (guests, wanted) in [
            (Guests::Never, 0),
            (Guests::Seldom, 6),
            (Guests::Sometimes, 15),
            (Guests::Often, 40),
        ] {
            book.way.guests = guests;
            book.pieces.clear();
            let mut came = Vec::new();
            let mut last = 0;
            for turn in 0..120 {
                if let Some(guest) = guest(&book, &names, &mut Late::default(), &mut chance) {
                    let most = guests.one_in().unwrap() * 2;
                    assert!(turn >= 2 && turn - last < most, "{guests:?} {last} {turn}");
                    last = turn;
                    came.push(guest);
                }
                book.add(By::Mate, "Mara nods.", Vec::new());
            }
            assert!(
                came.len().abs_diff(wanted) <= 1,
                "{guests:?} {}",
                came.len()
            );
            if guests == Guests::Often {
                assert!(came.iter().any(|own| own.name == "Olive"));
                assert!(came.iter().any(|own| own.line.contains("Ilse or Bram")));
            }
        }
    }
}
