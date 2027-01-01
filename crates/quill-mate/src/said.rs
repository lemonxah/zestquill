use super::dead::is_told_dead;
use super::moves::SAYS;
use super::style::{Form, form};
use quill_book::book::{Book, By, Card, Owner, Piece, Pronoun};
use quill_book::words::{closers, plain, sentences};
use std::ops::Range;

const OWN: [&str; 3] = ["i", "i'm", "i've"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Quote {
    pub place: Range<usize>,
    line: usize,
    before: Range<usize>,
    after: Range<usize>,
    name: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    pub text: String,
    pub speaker: String,
}

fn prose_quotes(text: &str) -> Vec<Quote> {
    let mut found: Vec<Quote> = Vec::new();
    let mut start = 0;
    for (line, words) in text.split('\n').enumerate() {
        let mut open: Option<(usize, &[char])> = None;
        let mut end = start;
        let first = found.len();
        for (at, letter) in words.char_indices() {
            let at = start + at;
            match open {
                Some((from, closes)) if closes.contains(&letter) => {
                    let place = from..at + letter.len_utf8();
                    let before = end..from;
                    if let Some(last) = found.get_mut(first..).and_then(<[Quote]>::last_mut) {
                        last.after = before.clone();
                    }
                    end = place.end;
                    found.push(Quote {
                        after: end..start + words.len(),
                        place,
                        line,
                        before,
                        name: String::new(),
                    });
                    open = None;
                }
                None if !closers(letter).is_empty() => open = Some((at, closers(letter))),
                _ => {}
            }
        }
        start += words.len() + 1;
    }
    found
}

fn script_quotes(text: &str) -> Vec<Quote> {
    let mut found = Vec::new();
    let mut start = 0;
    for (line, words) in text.split('\n').enumerate() {
        let name = words.split_once(':').map(|(name, _)| name);
        let is_name = |name: &&str| plain(name).len() <= 4 && !name.contains('*');
        let name = name.filter(is_name).unwrap_or_default();
        let from = if name.is_empty() { 0 } else { name.len() + 1 };
        let mut at = from;
        for (count, part) in words.get(from..).unwrap_or_default().split('*').enumerate() {
            let is_said = count % 2 == 0 && part.contains(char::is_alphanumeric);
            let lead = part.len() - part.trim_start().len();
            if is_said {
                let from = start + at + lead;
                found.push(Quote {
                    place: from..from + part.trim().len(),
                    line,
                    before: from..from,
                    after: from..from,
                    name: name.trim().to_owned(),
                });
            }
            at += part.len() + 1;
        }
        start += words.len() + 1;
    }
    found
}

pub fn quotes(text: &str) -> Vec<Quote> {
    match form(text) {
        Form::Prose => prose_quotes(text),
        Form::Script => script_quotes(text),
    }
}

pub fn is_like(card: &Card, word: &str) -> bool {
    match card.pronoun {
        Pronoun::She => word == "she",
        Pronoun::He => word == "he",
        Pronoun::They => word == "they",
        Pronoun::Unknown => false,
    }
}

pub fn is_called(card: &Card, said: &str) -> bool {
    let mut is_apart = true;
    said.split_inclusive([',', '.', '!', '?', '\u{2026}', '\u{2014}', ';'])
        .any(|part| {
            let words = plain(part);
            let is_whole = |place: Range<usize>| place == (0..words.len());
            let is_called = is_apart && card.named_at(&words).is_some_and(is_whole);
            is_apart = part.ends_with([',', '.', '!', '?', '\u{2026}', '\u{2014}', ';']);
            is_called
        })
}

struct Finder<'a> {
    book: &'a Book,
    last: Vec<&'a Card>,
    said: String,
    is_first: bool,
}

impl<'a> Finder<'a> {
    fn named(&self, words: &[String]) -> Vec<(usize, &'a Card)> {
        let cast = self.book.stage.cast.iter();
        let mut named: Vec<(usize, &Card)> = cast
            .filter_map(|card| Some((card.first_at(words)?, card)))
            .collect();
        named.sort_by_key(|(at, _)| *at);
        named
    }

    fn writers(&self) -> Option<&'a Card> {
        self.book.stage.of(Owner::Writer).next()
    }

    fn meant(&self, word: &str) -> Option<&'a Card> {
        if self.is_first && OWN.contains(&word) {
            return self.writers();
        }
        self.last
            .iter()
            .rev()
            .find(|card| is_like(card, word) && !is_called(card, &self.said))
            .copied()
    }

    fn follow(&mut self, text: &str) {
        for sentence in sentences(text) {
            let named = self.named(&plain(&sentence)).into_iter().rev();
            for (_, card) in named {
                self.last.retain(|known| known.name != card.name);
                if !is_told_dead(card, &sentence) {
                    self.last.push(card);
                }
            }
        }
    }

    fn says_after(&self, after: &str) -> Option<&'a Card> {
        let first = sentences(after).into_iter().next()?;
        let words = plain(&first);
        let near = &words[..words.len().min(6)];
        let mut says = near.iter().take(4);
        let says = says.position(|word| SAYS.contains(&word.as_str()))?;
        let (at, card) = self.named(near).into_iter().next()?;
        (at <= says + 3).then_some(card)
    }

    fn told_after(&self, after: &str) -> Option<&'a Card> {
        let first = sentences(after).into_iter().next()?;
        let words = plain(&first);
        let near = &words[..words.len().min(6)];
        let says = near
            .iter()
            .take(4)
            .position(|word| SAYS.contains(&word.as_str()));
        let named = self.named(near);
        if let Some(says) = says {
            let named = named
                .first()
                .filter(|(at, _)| *at <= says + 3)
                .map(|(_, card)| *card);
            let meant = || self.meant(words.get(usize::from(says == 0))?);
            return named.or_else(meant);
        }
        let is_new = after.trim_start().starts_with(char::is_uppercase);
        let subject = named
            .first()
            .filter(|(at, _)| *at == 0)
            .map(|(_, card)| *card);
        let meant = || self.meant(words.first()?);
        subject.or_else(meant).filter(|_| is_new)
    }

    fn told_before(&self, before: &str) -> Option<&'a Card> {
        let last = sentences(before).pop()?;
        let words = plain(&last);
        let named = self.named(&words);
        let subject = named
            .first()
            .filter(|(at, _)| *at <= 2)
            .map(|(_, card)| *card);
        subject.or_else(|| self.meant(words.first()?))
    }
}

pub fn is_named_speaker(book: &Book, piece: &Piece, card: &Card) -> bool {
    let text = piece.text.as_str();
    let finder = Finder {
        book,
        last: Vec::new(),
        said: String::new(),
        is_first: false,
    };
    let is_script = form(text) == Form::Script;
    quotes(text).iter().any(|quote| {
        let after = || text.get(quote.after.clone()).unwrap_or_default();
        let said = if is_script {
            book.stage.card(&quote.name)
        } else {
            finder.says_after(after())
        };
        said.is_some_and(|said| said.name == card.name)
    })
}

pub fn speakers(book: &Book, piece: &Piece, before: &str) -> Vec<String> {
    let text = piece.text.as_str();
    let mut finder = Finder {
        book,
        last: Vec::new(),
        said: String::new(),
        is_first: piece.by == By::Writer && super::style::is_first(text),
    };
    finder.follow(before);
    let quotes = quotes(text);
    let mut found: Vec<Option<&Card>> = Vec::new();
    for quote in &quotes {
        let part = |place: &Range<usize>| text.get(place.clone()).unwrap_or_default();
        if form(text) == Form::Script {
            let card = book.stage.card(&quote.name);
            let writer = finder.writers().filter(|_| piece.by == By::Writer);
            found.push(if quote.name.is_empty() { writer } else { card });
            continue;
        }
        let (before, after) = (part(&quote.before), part(&quote.after));
        finder.follow(before);
        finder.said = part(&quote.place).to_owned();
        let is_going_on = !before.contains(['.', '!', '?']);
        let last = found.last().copied().flatten();
        let last = last.filter(|_| is_going_on && found.len() > quotes_before(&quotes, quote.line));
        let speaker = finder
            .told_after(after)
            .filter(|_| !before.trim_end().ends_with(':'))
            .or_else(|| finder.told_before(before))
            .or(last);
        found.push(speaker);
    }
    let names = found
        .into_iter()
        .map(|card| card.map_or(String::new(), |card| card.name.clone()));
    names.collect()
}

fn quotes_before(quotes: &[Quote], line: usize) -> usize {
    quotes.iter().take_while(|quote| quote.line < line).count()
}

fn bare(text: &str) -> String {
    let text = text.replace(['*', '_'], " ");
    let words: Vec<&str> = text.split_whitespace().collect();
    words.join(" ")
}

pub fn parts(piece: &Piece) -> Vec<Part> {
    let text = piece.text.as_str();
    let mut parts = Vec::new();
    let mut add = |words: &str, speaker: &str| {
        let words = bare(words);
        if words.contains(char::is_alphanumeric) {
            parts.push(Part {
                text: words,
                speaker: speaker.to_owned(),
            });
        }
    };
    let is_script = form(text) == Form::Script;
    let mut from = 0;
    for (place, quote) in quotes(text).into_iter().enumerate() {
        let speaker = piece.speakers.get(place).map_or("", String::as_str);
        let between = text.get(from..quote.place.start).unwrap_or_default();
        let between: Vec<&str> = between
            .split('\n')
            .map(|line| match line.split_once(':') {
                Some((name, rest)) if is_script && !name.contains('*') => rest,
                _ => line,
            })
            .collect();
        add(&between.join("\n"), "");
        add(text.get(quote.place.clone()).unwrap_or_default(), speaker);
        from = quote.place.end;
    }
    add(text.get(from..).unwrap_or_default(), "");
    parts
}

#[cfg(test)]
mod tests {
    use super::*;
    use quill_book::samples::book;

    fn said(text: &str, by: By) -> Vec<String> {
        let mut book = book();
        book.add(by, text, Vec::new());
        speakers(&book, &book.pieces[0], "")
    }

    #[test]
    fn the_speaker_stands_beside_the_words() {
        for (text, wanted) in [
            ("\"Out,\" says Mara.", &["Mara"][..]),
            ("\"Out!\" Mara points at the door.", &["Mara"]),
            ("Mara looks at Jem. \"You again.\"", &["Mara"]),
            ("Tobin says: \"No.\" Mara laughs.", &["Tobin"]),
            ("\"One,\" Tobin whispers, \"and two.\"", &["Tobin", "Tobin"]),
            ("Tobin falls. \"Ow,\" he says.", &["Tobin"]),
            ("\"Out!\"", &[""]),
            (
                "Tobin waits. Mara looks at Jem. \"Sit down,\" she says.",
                &["Mara"],
            ),
            (
                "Mara waits. Jem sits down. \"Not there, Jem,\" she says.",
                &["Mara"],
            ),
            ("Mara nods.\n\"Tea?\" asks Tobin.\n\"No.\"", &["Tobin", ""]),
            ("\u{201e}Nein\u{201c}, sagt Mara.", &["Mara"]),
        ] {
            assert_eq!(said(text, By::Mate), wanted, "{text}");
        }
    }

    #[test]
    fn the_writer_speaks_for_the_own_character() {
        assert_eq!(said("I sit down. \"Tea,\" I say.", By::Writer), ["Jem"]);
        assert_eq!(
            said("*sits down* Tea, please. *waits*", By::Writer),
            ["Jem"]
        );
        assert_eq!(
            said("Jem: Tea.\nMara: *nods* Two coins.", By::Writer),
            ["Jem", "Mara"]
        );
    }

    #[test]
    fn a_piece_is_read_in_parts_without_marks_and_names() {
        let mut book = book();
        book.add(
            By::Mate,
            "Mara: *looks up* You again.\nTobin: Hm?",
            Vec::new(),
        );
        let speakers = speakers(&book, &book.pieces[0], "");
        book.piece_mut(0).unwrap().speakers = speakers;
        let told: Vec<(String, String)> = parts(&book.pieces[0])
            .into_iter()
            .map(|part| (part.speaker, part.text))
            .collect();
        let wanted = [("", "looks up"), ("Mara", "You again."), ("Tobin", "Hm?")];
        let wanted = wanted.map(|(one, two)| (one.to_owned(), two.to_owned()));
        assert_eq!(told, wanted);
        book.add(By::Mate, "\"One,\" says Mara. It rains.", Vec::new());
        book.piece_mut(1).unwrap().speakers = vec!["Mara".into()];
        let told: Vec<String> = parts(&book.pieces[1])
            .into_iter()
            .map(|part| part.text)
            .collect();
        assert_eq!(told, ["\"One,\"", "says Mara. It rains."]);
    }
}
