use quill_book::book::{Book, Owner};
use quill_book::words::{has_words, plain, sentences, short, told};

const LONG: usize = 180;
const NEAR: usize = 3;
const TIMES: [&str; 14] = [
    "morning",
    "dawn",
    "sunrise",
    "noon",
    "midday",
    "afternoon",
    "evening",
    "dusk",
    "sunset",
    "night",
    "midnight",
    "daybreak",
    "twilight",
    "nightfall",
];
const OTHER_TIMES: [&str; 14] = [
    "last",
    "every",
    "each",
    "tomorrow",
    "yesterday",
    "one",
    "that",
    "good",
    "some",
    "most",
    "other",
    "until",
    "all",
    "by",
];
const PLACES: [&str; 20] = [
    "shop",
    "store",
    "bookshop",
    "bookstore",
    "bar",
    "cafe",
    "caf\u{e9}",
    "pub",
    "tavern",
    "inn",
    "restaurant",
    "library",
    "museum",
    "market",
    "club",
    "office",
    "gallery",
    "theatre",
    "theater",
    "bakery",
];
const ROOMS: [&str; 12] = [
    "room", "house", "flat", "building", "hall", "street", "beach", "place", "floor", "corridor",
    "garden", "kitchen",
];
const OPEN: [&str; 4] = ["open", "opened", "opens", "unlocked"];
const SHUT: [&str; 6] = ["closed", "closes", "shut", "shuts", "locked", "locks"];
const ALONE: [&str; 18] = [
    "nobody else is",
    "nobody else was",
    "nobody else in",
    "nobody else there",
    "no one else is",
    "no one else was",
    "no one else in",
    "no one else there",
    "no other customers",
    "no other people",
    "no other guests",
    "just the two of them",
    "only the two of them",
    "alone together",
    "they are alone",
    "they were alone",
    "the only ones",
    "the only people",
];
const NOT_YET: [&str; 14] = [
    "not open yet",
    "isn't open yet",
    "aren't open yet",
    "don't open yet",
    "doesn't open yet",
    "not yet open",
    "before we open",
    "until we open",
    "before the shop opens",
    "before the store opens",
    "opens soon",
    "open soon",
    "opening soon",
    "about to open",
];
const SPANS: [&str; 6] = ["minute", "minutes", "hour", "hours", "half", "soon"];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settled {
    time: String,
    state: String,
    alone: String,
    is_open: bool,
}

fn is_in(words: &[String], known: &[&str]) -> bool {
    words.iter().any(|word| known.contains(&word.as_str()))
}

fn tells_time(words: &[String]) -> bool {
    (0..words.len()).any(|at| {
        let before = &words[at.saturating_sub(2)..at];
        TIMES.contains(&words[at].as_str()) && !is_in(before, &OTHER_TIMES)
    })
}

fn state(words: &[String]) -> Option<bool> {
    let places = (0..words.len()).filter(|at| PLACES.contains(&words[*at].as_str()));
    let mut found = None;
    for at in places {
        let near = at.saturating_sub(NEAR)..words.len().min(at + NEAR + 1);
        let near = near.filter(|own| *own != at);
        for own in near {
            let word = words[own].as_str();
            let before = &words[at.min(own).saturating_sub(NEAR)..at.max(own)];
            let is_later = is_in(before, &["before", "until", "not", "never", "will", "when"]);
            if OPEN.contains(&word) {
                found = Some(!is_later);
            } else if SHUT.contains(&word) && !is_later {
                found = Some(false);
            }
        }
    }
    found
}

fn tells_alone(words: &[String]) -> bool {
    let has = |phrase: &&str| has_words(words, &plain(phrase));
    let is_empty = words.iter().enumerate().any(|(at, word)| {
        let near = &words[at.saturating_sub(NEAR + 1)..words.len().min(at + NEAR)];
        let is_own = word == "themselves" && at > 0 && words[at - 1] == "to";
        let is_bare = word == "empty" || word == "deserted" || is_own;
        is_bare && (is_in(near, &PLACES) || is_in(near, &ROOMS))
    });
    is_empty || ALONE.iter().any(has)
}

impl Settled {
    pub fn of(book: &Book) -> Self {
        let mut settled = Self::default();
        let others = book.stage.cast.iter();
        let others = others.filter(|card| card.owner == Owner::Shared && !card.is_unnamed());
        let others: Vec<_> = others.collect();
        for piece in &book.pieces[book.range(book.now)] {
            for sentence in sentences(&piece.text) {
                let words = plain(&told(&sentence));
                if words.is_empty() {
                    continue;
                }
                if others.iter().any(|card| card.is_named(&words)) {
                    settled.alone.clear();
                }
                let quote = || short(&sentence, LONG);
                if tells_time(&words) {
                    settled.time = quote();
                }
                if let Some(is_open) = state(&words) {
                    (settled.state, settled.is_open) = (quote(), is_open);
                }
                if tells_alone(&words) {
                    settled.alone = quote();
                }
            }
        }
        settled
    }

    pub fn is_alone(&self) -> bool {
        !self.alone.is_empty()
    }

    pub fn told(&self) -> Option<String> {
        let known = self.known()?;
        Some(format!(
            "{known} Nobody says or does anything that does not fit to it."
        ))
    }

    pub fn known(&self) -> Option<String> {
        let mut lines: Vec<&str> = Vec::new();
        for line in [&self.time, &self.state, &self.alone] {
            if !line.is_empty() && !lines.contains(&line.as_str()) {
                lines.push(line);
            }
        }
        let lines: Vec<String> = lines.iter().map(|line| format!("\"{line}\"")).collect();
        (!lines.is_empty()).then(|| {
            let open = if self.is_open { " It is open now." } else { "" };
            format!("The story has settled this: {}{open}", lines.join(" "))
        })
    }

    pub fn is_denied_by(&self, sentence: &str) -> bool {
        if !self.is_open {
            return false;
        }
        let words = plain(sentence);
        let is_still_to_open = words.iter().enumerate().any(|(at, word)| {
            let is_opening = ["open", "opens", "opening"].contains(&word.as_str());
            let next = words.get(at + 1).is_some_and(|word| word == "in");
            let span = &words[(at + 1).min(words.len())..words.len().min(at + 6)];
            let before = &words[at.saturating_sub(NEAR)..at];
            let is_place = is_in(before, &PLACES) || is_in(before, &["we", "we'll", "we're"]);
            is_opening && next && is_place && is_in(span, &SPANS)
        });
        let has = |phrase: &&str| has_words(&words, &plain(phrase));
        is_still_to_open || NOT_YET.iter().any(has)
    }

    pub fn is_denied(&self, text: &str) -> bool {
        self.is_open
            && sentences(text)
                .iter()
                .any(|sentence| self.is_denied_by(sentence))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quill_book::book::{By, Card};
    use quill_book::samples::book;

    const FIRST: &str =
        "its early morning just after the shop opened, Jem has some coffee in her hand";

    fn after(texts: &[&str]) -> Settled {
        let mut book = book();
        for text in texts {
            book.add(By::Writer, text, Vec::new());
        }
        Settled::of(&book)
    }

    #[test]
    fn what_was_told_first_still_holds_later() {
        let settled = after(&[
            FIRST,
            "Jem opens a book. \"Last night was long,\" she says.",
        ]);
        assert_eq!(settled.time, FIRST);
        assert!(settled.is_open && !settled.is_alone());
        let told = settled.told().unwrap();
        assert_eq!(told.matches(FIRST).count(), 1);
        assert!(told.contains("It is open now."), "{told}");
        for text in [
            "\"The store opens in an hour, you know.\"",
            "\"We open in ten minutes,\" she says.",
            "\"We are not open yet.\"",
        ] {
            assert!(settled.is_denied(text), "{text}");
        }
        for text in [
            "\"We are closed,\" she lies.",
            "She opens in the middle of the book.",
            "The shop opens into a yard.",
        ] {
            assert!(!settled.is_denied(text), "{text}");
        }
        assert_eq!(after(&["Jem opens the letter."]).told(), None);
    }

    #[test]
    fn the_newest_line_counts() {
        let settled = after(&[FIRST, "In the evening Mara locks the shop."]);
        assert_eq!(settled.time, "In the evening Mara locks the shop.");
        assert!(!settled.is_open);
        assert!(!after(&["Jem waits before the shop opens."]).is_open);
    }

    #[test]
    fn an_empty_room_is_empty_until_somebody_comes() {
        let mut book = book();
        book.stage.add(Card::new("Tobin", Owner::Shared));
        book.add(
            By::Writer,
            "Jem looks around, the shop is empty.",
            Vec::new(),
        );
        assert!(Settled::of(&book).is_alone());
        book.add(By::Mate, "Mara nods. They are alone together.", Vec::new());
        assert!(Settled::of(&book).is_alone());
        book.add(By::Writer, "Tobin comes in.", Vec::new());
        assert!(!Settled::of(&book).is_alone());
        for text in [
            "The cup is empty.",
            "Nobody else knows it.",
            "They smile to themselves.",
        ] {
            assert!(!after(&[text]).is_alone(), "{text}");
        }
    }
}
