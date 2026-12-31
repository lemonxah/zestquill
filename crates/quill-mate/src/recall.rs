use crate::known::{LASTING, entry, lasting, named, place_note};
use crate::stay::is_plot;
use quill_book::book::{Book, By, Card, Piece, Stage};
use quill_book::notes::{Kind, Note, roots};
use quill_book::words::{count, plain};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

const LOOKS_AT: usize = 3;
const LEAST: f32 = 1.5;
const NAMED: f32 = 6.0;
const LATER: f32 = 1.5;
const OPEN: f32 = 0.8;
const MAIN: f32 = 2.5;
const NEW: u32 = 30;
const BEFORE: f32 = 8.0;
const FEW: usize = 6;
const ENTRY: usize = 45;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Shared {
    pub title: String,
    pub stage: Stage,
    pub notes: Vec<Note>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Part {
    Before,
    Note(Kind),
    People,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Chosen {
    pub part: Part,
    pub text: String,
    pub why: String,
    pub score: f32,
}

struct Scene {
    words: BTreeMap<String, f32>,
    plain: Vec<String>,
}

struct Offer {
    part: Part,
    name: String,
    text: String,
    whole: String,
    is_pinned: bool,
    extra: (f32, &'static str),
}

impl Scene {
    fn of(book: &Book, pieces: &[Arc<Piece>]) -> Self {
        let mut words = BTreeMap::new();
        let mut all = Vec::new();
        for (place, piece) in pieces.iter().rev().enumerate() {
            let is_last = place < LOOKS_AT;
            let weight = match piece.by {
                By::Writer if is_last => 1.0,
                By::Mate if is_last => 0.7,
                _ => 0.3,
            };
            for word in roots(&piece.text) {
                let known = words.entry(word).or_insert(0.0_f32);
                *known = known.max(weight);
            }
            if is_last {
                all.extend(plain(&piece.text));
                all.push(".".into());
            }
        }
        for word in roots(&book.stage.place) {
            words.entry(word).or_insert(0.5);
        }
        all.extend(plain(&book.stage.place));
        Self { words, plain: all }
    }

    fn has(&self, name: &str) -> bool {
        let card = Card {
            name: name.to_owned(),
            ..Card::default()
        };
        !name.is_empty() && card.is_named(&self.plain)
    }
}

impl Part {
    pub fn title(self) -> &'static str {
        match self {
            Self::Before => "Earlier chapters",
            Self::Note(kind) => kind.name(),
            Self::People => "Others who are not there",
        }
    }

    pub fn is_plot(self) -> bool {
        matches!(self, Self::Note(kind) if is_plot(kind))
    }
}

fn whole(note: &Note) -> String {
    let fields = note.extra.iter().map(|(_, text)| text.as_str());
    let fields = fields.chain(note.steps.iter().map(|step| step.text.as_str()));
    let parts = [note.name.as_str(), &note.text, &note.todo, &note.page].into_iter();
    parts.chain(fields).collect::<Vec<_>>().join(" ")
}

fn person(card: &Card) -> String {
    let parts = [card.who.as_str(), &card.place];
    let parts = parts.into_iter().filter(|part| !part.is_empty());
    parts.collect::<Vec<_>>().join(", last seen: ")
}

fn offers(book: &Book, shared: &[Shared], skipped: &BTreeSet<u32>) -> Vec<Offer> {
    let mut offers = Vec::new();
    let note = |note: &Note| Offer {
        part: Part::Note(note.kind),
        name: note.name.clone(),
        text: entry(note, ENTRY),
        whole: whole(note),
        is_pinned: note.is_pinned || note.kind == Kind::Style,
        extra: match (note.kind, note.from) {
            (Kind::World, _) => (2.0, "world"),
            (Kind::Main, _) => (MAIN, "main line"),
            (Kind::Side, _) => (LATER, "side line"),
            (_, Some(from)) if from + NEW > book.next => (LATER, "new"),
            (Kind::Promise, _) => (OPEN, "still open"),
            _ => (0.0, ""),
        },
    };
    let is_open = |known: &&Note| !known.is_over() || known.is_pinned;
    let own = book.notes.iter().filter(is_open);
    offers.extend(own.filter(|own| !skipped.contains(&own.id)).map(note));
    let now = book.order(book.now);
    let is_young = book.range(book.now).len() < FEW;
    for (place, chapter) in book.chapters.iter().enumerate().take(now) {
        let text = book.summary(chapter.id);
        if text.is_empty() {
            continue;
        }
        let is_next_to = place + 1 == now;
        offers.push(Offer {
            part: Part::Before,
            whole: format!("{} {text}", chapter.title),
            name: book.heading(chapter.id),
            text,
            is_pinned: false,
            extra: match is_next_to {
                true if is_young => (BEFORE, "the chapter before"),
                true => (LEAST, "the chapter before"),
                false => (0.0, ""),
            },
        });
    }
    let away = |card: &Card, is_pinned| Offer {
        part: Part::People,
        name: card.name.clone(),
        text: person(card),
        whole: format!("{} {}", card.name, person(card)),
        is_pinned,
        extra: (0.0, ""),
    };
    let absent = book.stage.cast.iter().filter(|card| !card.is_here);
    offers.extend(absent.map(|card| away(card, card.is_pinned)));
    for other in shared {
        let is_new = |card: &&Card| book.stage.card(&card.name).is_none();
        let cards = other.stage.cast.iter().filter(is_new);
        offers.extend(cards.map(|card| away(card, false)));
        let is_free = |known: &&Note| !known.is_over() && known.kind != Kind::Style;
        let known = other.notes.iter().filter(is_free);
        offers.extend(known.map(|known| Offer {
            is_pinned: false,
            extra: (0.0, ""),
            ..note(known)
        }));
    }
    offers.retain(|offer| !offer.text.is_empty() || !offer.name.is_empty());
    offers
}

fn weights(offers: &[Offer]) -> BTreeMap<String, f32> {
    let mut found: BTreeMap<String, f32> = BTreeMap::new();
    for offer in offers {
        for word in roots(&offer.whole) {
            *found.entry(word).or_default() += 1.0;
        }
    }
    let all = offers.len() as f32;
    for value in found.values_mut() {
        *value = (1.0 + all / *value).ln().min(3.0);
    }
    found
}

fn judged(offer: Offer, scene: &Scene, weights: &BTreeMap<String, f32>) -> Chosen {
    let mut why = Vec::new();
    let mut score = offer.extra.0;
    if !offer.extra.1.is_empty() {
        why.push(offer.extra.1.to_owned());
    }
    if scene.has(&offer.name) {
        score += NAMED;
        why.push(format!("names {}", offer.name));
    }
    let names: BTreeSet<String> = roots(&offer.name);
    let mut shared = Vec::new();
    for word in roots(&offer.whole) {
        if let Some(known) = scene.words.get(&word) {
            let double = if names.contains(&word) { 2.0 } else { 1.0 };
            score += known * double * weights.get(&word).copied().unwrap_or(0.0);
            shared.push(word);
        }
    }
    if !shared.is_empty() {
        why.push(format!("shares {}", shared.join(", ")));
    }
    if offer.is_pinned {
        score = f32::INFINITY;
        why.insert(0, "pinned".into());
    }
    let text = named(&offer.name, &offer.text);
    Chosen {
        part: offer.part,
        text,
        why: why.join("; "),
        score,
    }
}

pub fn choose(book: &Book, shared: &[Shared], room: usize) -> Vec<Chosen> {
    let (_, mut skipped) = lasting(book, LASTING);
    skipped.extend(place_note(book).map(|note| note.id));
    choose_for(book, shared, room, book.latest(), &skipped)
}

pub fn choose_for(
    book: &Book,
    shared: &[Shared],
    room: usize,
    pieces: &[Arc<Piece>],
    skipped: &BTreeSet<u32>,
) -> Vec<Chosen> {
    let scene = Scene::of(book, pieces);
    let offers = offers(book, shared, skipped);
    let weights = weights(&offers);
    let judged = offers
        .into_iter()
        .map(|offer| judged(offer, &scene, &weights));
    let mut order: Vec<(usize, Chosen)> = judged.enumerate().collect();
    order.sort_by(|one, two| two.1.score.total_cmp(&one.1.score));
    let mut left = room;
    order.retain(|(_, chosen)| {
        let length = count(&chosen.text);
        let is_fine = chosen.score >= LEAST && length <= left;
        if is_fine {
            left -= length;
        }
        is_fine
    });
    order.sort_by_key(|(place, chosen)| (chosen.part, *place));
    order.into_iter().map(|(_, chosen)| chosen).collect()
}

pub fn told(chosen: &[Chosen]) -> String {
    let mut text = String::new();
    let mut last = None;
    for own in chosen {
        if last == Some(own.part) {
            text.push(' ');
        } else {
            if last.is_some() {
                text.push('\n');
            }
            text.push_str(own.part.title());
            text.push_str(": ");
        }
        text.push_str(&own.text);
        if !own.text.ends_with(['.', '!', '?']) {
            text.push('.');
        }
        last = Some(own.part);
    }
    if last.is_some() {
        text.push('\n');
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use quill_book::book::Owner;
    use quill_book::samples::book;

    fn known() -> Book {
        let mut book = book();
        for (kind, name, text) in [
            (Kind::Thing, "the silver key", "It opens the crypt."),
            (Kind::Thing, "the blue lamp", "It never goes out."),
            (
                Kind::Place,
                "the harbour",
                "Three ships lie there, one is burnt.",
            ),
            (Kind::Promise, "", "Who burnt the ship of Captain Rook?"),
            (
                Kind::Promise,
                "",
                "Tobin promised to pay his bill on Friday.",
            ),
            (Kind::Style, "", "Short sentences."),
        ] {
            book.note(Note::new(kind, name, text));
        }
        book.next += NEW;
        book
    }

    fn texts(book: &Book, room: usize) -> Vec<String> {
        let chosen = choose(book, &[], room).into_iter();
        chosen.map(|chosen| chosen.text).collect()
    }

    #[test]
    fn the_notes_that_fit_the_scene_are_taken() {
        let mut book = known();
        book.add(
            By::Writer,
            "Jem takes the silver key out of her pocket.",
            Vec::new(),
        );
        let found = choose(&book, &[], 200);
        let texts: Vec<&str> = found.iter().map(|chosen| chosen.text.as_str()).collect();
        assert_eq!(texts, ["the silver key: It opens the crypt."]);
        assert!(found[0].why.contains("names the silver key"), "{found:?}");
        book.add(By::Writer, "She walks to the burnt ship.", Vec::new());
        let texts = self::texts(&book, 200);
        assert!(
            texts.iter().any(|text| text.contains("harbour")),
            "{texts:?}"
        );
        assert!(texts.iter().any(|text| text.contains("Rook")), "{texts:?}");
        assert!(!texts.iter().any(|text| text.contains("lamp")), "{texts:?}");
    }

    #[test]
    fn what_is_told_anyway_is_not_told_twice() {
        let mut book = known();
        book.pin_note(book.notes[1].id, true);
        book.add(By::Writer, "Jem takes the silver key.", Vec::new());
        assert_eq!(texts(&book, 10), ["the silver key: It opens the crypt."]);
        assert!(texts(&book, 0).is_empty());
        book.stage.place = "the harbour".into();
        assert_eq!(texts(&book, 90), ["the silver key: It opens the crypt."]);
    }

    #[test]
    fn the_fields_and_the_page_of_a_note_are_searched_and_told() {
        let mut book = known();
        let mut bell = Note::new(Kind::Thing, "the bell", "Made of glass.");
        bell.extra = vec![("What it can do".into(), "It calls the drowned".into())];
        bell.page = "A fisherman hung it up.".into();
        book.note(bell);
        book.add(By::Writer, "Jem looks at the drowned.", Vec::new());
        let bell = "the bell: Made of glass. What it can do: It calls the drowned. A fisherman \
                    hung it up.";
        assert!(
            texts(&book, 90).contains(&bell.to_owned()),
            "{:?}",
            texts(&book, 90)
        );
    }

    #[test]
    fn earlier_chapters_and_people_who_are_away_are_remembered() {
        let mut book = known();
        book.stage.add(Card {
            who: "an old smuggler".into(),
            is_here: false,
            place: "the harbour".into(),
            ..Card::new("Odile", Owner::Shared)
        });
        book.add(By::Writer, "Jem hides the ring.", Vec::new());
        book.piece_mut(0).unwrap().happened = "Jem hid the ring in the well.".into();
        book.new_chapter("The Fair");
        for count in 0..FEW {
            book.add(By::Writer, &format!("Day {count} at the fair."), Vec::new());
        }
        book.new_chapter("The Road");
        for _ in 0..FEW {
            book.add(By::Writer, "It rains.", Vec::new());
        }
        assert!(texts(&book, 200).is_empty());
        book.add(
            By::Writer,
            "Odile asks Jem about the ring in the well.",
            Vec::new(),
        );
        let chosen = choose(&book, &[], 200);
        let told = told(&chosen);
        assert!(
            told.starts_with("Earlier chapters: Chapter 1: Jem hid"),
            "{told}"
        );
        let wanted = "Others who are not there: Odile: an old smuggler, last seen: the harbour.";
        assert!(told.contains(wanted), "{told}");
    }

    #[test]
    fn another_book_helps_only_where_it_fits() {
        let mut book = book();
        book.add(By::Writer, "Jem meets Corvin at the mill.", Vec::new());
        let mut other = known();
        other.stage.add(Card {
            who: "a miller with one eye".into(),
            ..Card::new("Corvin", Owner::Shared)
        });
        let shared = Shared {
            title: "Before".into(),
            stage: other.stage.clone(),
            notes: other.notes.clone(),
        };
        let found = choose(&book, &[shared], 200);
        let texts: Vec<&str> = found.iter().map(|chosen| chosen.text.as_str()).collect();
        assert_eq!(texts, ["Corvin: a miller with one eye"]);
    }

    #[test]
    fn a_book_of_a_hundred_thousand_words_is_searched_quickly() {
        let mut book = book();
        for count in 0..700 {
            let text = format!("Thing number {count} stands in the room {}.", count * 7);
            book.note(Note::new(Kind::Thing, &format!("relic {count}"), &text));
        }
        let page = "Jem goes on through the rain and looks for the relic 55 again. ".repeat(16);
        for _ in 0..40 {
            book.new_chapter("");
            for _ in 0..13 {
                book.add(By::Writer, page.trim(), Vec::new());
                let place = book.pieces.len() - 1;
                book.piece_mut(place).unwrap().happened = "Jem looked for the relic.".into();
            }
        }
        assert!(book.words() > 100_000);
        let start = std::time::Instant::now();
        let found = choose(&book, &[], 400);
        assert!(found.iter().any(|own| own.text.starts_with("relic 55:")));
        assert!(start.elapsed().as_millis() < 400, "{:?}", start.elapsed());
    }
}
