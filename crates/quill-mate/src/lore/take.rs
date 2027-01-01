use super::found::{Choice, Filled, Found};
use super::known::{Known, Target};
use super::names::{bare, persons_in};
use super::sort::{Slot, Sort};
use super::text::{Source, Spot, spoken, told};
use quill_book::cast::Owner;
use quill_book::idea::Part;
use quill_book::words::{is_alike, plain, sentences};
use quill_book::{Book, Card, Entry, Kind, Note, Pronoun, Relation, Stand};
use std::collections::HashMap;

const GENRES: usize = 2;
const OTHERS: &str = "Other names";

type Names = HashMap<String, String>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clash {
    pub slot: Slot,
    pub to: String,
    pub book: String,
    pub text: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Taken {
    pub new: usize,
    pub filled: usize,
    pub open: usize,
}

fn is_told_in(old: &str, new: &str) -> bool {
    let old: Vec<Vec<String>> = sentences(old).iter().map(|own| plain(own)).collect();
    let new = sentences(new);
    let mut new = new.iter().map(|own| plain(own));
    new.all(|own| old.contains(&own))
}

pub fn is_refused(book: &Book, found: &Found) -> bool {
    let Some(kind) = found.sort.kind() else {
        return false;
    };
    let words = Note::new(kind, &found.name, found.text(Slot::What)).words();
    let mut refused = book.refused.iter();
    refused.any(|own| *own == words || is_alike(own, &words))
}

fn in_card(card: &Card, slot: Slot, to: &str) -> String {
    match slot {
        Slot::Pronoun if card.pronoun == Pronoun::Unknown => String::new(),
        Slot::Pronoun => card.pronoun.word().to_owned(),
        Slot::Age => card.age.map(|age| age.to_string()).unwrap_or_default(),
        Slot::Look => card.look.clone(),
        Slot::Speech => card.speech.clone(),
        Slot::Wants => card.wants.clone(),
        Slot::Hides => card.hides.clone(),
        Slot::History => card.history.clone(),
        Slot::Arc => card.arc.clone(),
        Slot::Tie => {
            let own = card.relations.iter().find(|own| own.to == to);
            own.map(|own| own.text.clone()).unwrap_or_default()
        }
        _ => card.who.clone(),
    }
}

fn into_card(card: &mut Card, slot: Slot, to: &str, text: &str) {
    let field = match slot {
        Slot::Pronoun => {
            let known = Pronoun::ALL.iter().find(|(word, _)| *word == text);
            card.pronoun = known.map_or(card.pronoun, |(_, own)| *own);
            return;
        }
        Slot::Age => {
            card.age = text.parse().ok().or(card.age);
            return;
        }
        Slot::Tie => {
            if let Some(own) = card.relations.iter_mut().find(|own| own.to == to) {
                text.clone_into(&mut own.text);
                own.is_found = false;
            } else {
                card.relations.push(Relation {
                    to: to.to_owned(),
                    text: text.to_owned(),
                    ..Relation::default()
                });
            }
            return;
        }
        Slot::Look => &mut card.look,
        Slot::Speech => &mut card.speech,
        Slot::Wants => &mut card.wants,
        Slot::Hides => &mut card.hides,
        Slot::History => &mut card.history,
        Slot::Arc => &mut card.arc,
        _ => &mut card.who,
    };
    text.clone_into(field);
}

fn in_note(note: &Note, slot: Slot, sort: Sort) -> String {
    match slot {
        Slot::What => note.text.clone(),
        Slot::When => note.when.clone(),
        slot => {
            let name = slot.name(sort);
            let own = note.extra.iter().find(|(own, _)| own == name);
            own.map(|(_, text)| text.clone()).unwrap_or_default()
        }
    }
}

fn into_note(note: &mut Note, slot: Slot, sort: Sort, text: &str) {
    match slot {
        Slot::What => text.clone_into(&mut note.text),
        Slot::When => text.clone_into(&mut note.when),
        slot => {
            let name = slot.name(sort);
            match note.extra.iter_mut().find(|(own, _)| own == name) {
                Some((_, own)) => text.clone_into(own),
                None => note.extra.push((name.to_owned(), text.to_owned())),
            }
        }
    }
}

fn in_book(book: &Book, target: &Target, found: &Found, field: &Filled, to: &str) -> String {
    match target {
        Target::Card(name) => {
            let card = book.stage.cast.iter().find(|card| card.name == *name);
            card.map(|card| in_card(card, field.slot, to))
        }
        Target::Note(id) => {
            let note = book.notes.iter().find(|note| note.id == *id);
            note.map(|note| in_note(note, field.slot, found.sort))
        }
        Target::Part(part) => Some(book.idea.part(*part).to_owned()),
        Target::Genre => Some(book.genre.names().join(", ")),
        Target::New | Target::There => None,
    }
    .unwrap_or_default()
}

fn chosen(field: &Filled, old: &str) -> Option<String> {
    let new = field.text.clone();
    if new.is_empty() || field.is_out {
        return None;
    }
    if old.trim().is_empty() {
        return Some(new);
    }
    match field.choice {
        Choice::Book => None,
        Choice::Text => Some(new),
        Choice::Both if field.slot.is_one() => None,
        Choice::Both => Some(format!("{} {new}", old.trim_end())),
    }
}

pub struct Taker<'a> {
    pub sources: &'a [Source],
    pub found: &'a [Found],
    pub taken: Taken,
    names: Names,
    known: Known,
    pages: Vec<u32>,
}

pub struct View<'a> {
    book: &'a Book,
    known: Known,
    names: Names,
}

impl<'a> View<'a> {
    pub fn new(book: &'a Book, all: &[Found]) -> Self {
        let known = Known::of(book);
        let names = named(book, &known, all);
        Self { book, known, names }
    }

    pub fn look(&self, found: &Found) -> (Target, Vec<Clash>) {
        let target = self.known.target(self.book, found);
        let clashes = clashes(self.book, &target, &self.names, found);
        (target, clashes)
    }
}

fn clashes(book: &Book, target: &Target, names: &Names, found: &Found) -> Vec<Clash> {
    let clashes = found.fields.iter().filter_map(|field| {
        let to = name_of(names, &field.to);
        let old = in_book(book, target, found, field, &to);
        let text = field.text.clone();
        let is_same = !text.is_empty() && is_told_in(&old, &text);
        let is_same = is_same || text.is_empty() && !field.is_open();
        (!old.trim().is_empty() && !is_same).then(|| Clash {
            slot: field.slot,
            to: field.to.clone(),
            book: old,
            text,
        })
    });
    clashes.collect()
}

fn named(book: &Book, known: &Known, all: &[Found]) -> Names {
    let persons = all.iter().filter(|found| found.sort == Sort::Person);
    let names = persons.filter_map(|found| {
        let card = book.stage.cast.get(known.card_of(found)?)?;
        Some((found.name.clone(), card.name.clone()))
    });
    names.collect()
}

fn name_of(names: &Names, own: &str) -> String {
    names.get(own).map_or(own, String::as_str).to_owned()
}

impl<'a> Taker<'a> {
    pub fn new(sources: &'a [Source], found: &'a [Found]) -> Self {
        Self {
            sources,
            found,
            taken: Taken::default(),
            names: Names::new(),
            known: Known::default(),
            pages: Vec::new(),
        }
    }

    pub fn take_over(mut self, book: &mut Book) -> Taken {
        self.known = Known::of(book);
        self.names = named(book, &self.known, self.found);
        self.pages = self.sources.iter().map(|own| page(book, own)).collect();
        for found in self.found.iter().filter(|found| !found.is_out) {
            self.take(book, found);
        }
        self.taken
    }

    fn take(&mut self, book: &mut Book, found: &Found) {
        let target = self.known.target(book, found);
        let entry = match (&target, found.sort) {
            (Target::There, _) => return,
            (Target::Part(part), _) => {
                self.part(book, *part, found);
                return;
            }
            (Target::Genre, _) => {
                self.genre(book, found);
                return;
            }
            (Target::New, Sort::Point) => self.point(book, found),
            (Target::New, Sort::Thought) => {
                let text = whole(found);
                let is_new = book.think(&text).is_some();
                self.known.thought(&text);
                self.taken.new += usize::from(is_new);
                return;
            }
            (Target::Card(_) | Target::New, Sort::Person) => Some(self.card(book, found, &target)),
            _ => Some(self.note(book, found, &target)),
        };
        let Some(entry) = entry else {
            return;
        };
        self.questions(book, found);
        for spot in found.spots() {
            self.origin(book, &entry, spot);
        }
    }

    fn origin(&self, book: &mut Book, entry: &Entry, spot: Spot) {
        let source = self.sources.get(spot.source);
        let quote = source.and_then(|own| own.text.get(spot.from..spot.until));
        if let (Some(quote), Some(page)) = (quote, self.pages.get(spot.source)) {
            book.add_origin(entry, *page, spot.from, quote);
        }
    }

    fn card(&mut self, book: &mut Book, found: &Found, target: &Target) -> Entry {
        let known = match target {
            Target::Card(name) => book.stage.cast.iter().position(|card| card.name == *name),
            _ => None,
        };
        let place = known.unwrap_or_else(|| {
            let mut card = Card::new(&found.name, Owner::Shared);
            (card.is_kept, card.is_here) = (true, false);
            card.shade = book.stage.free_shade();
            book.stage.cast.push(card);
            self.taken.new += 1;
            book.stage.cast.len() - 1
        });
        let fields = found.fields.iter().filter_map(|field| {
            let to = name_of(&self.names, &field.to);
            let old = in_card(&book.stage.cast[place], field.slot, &to);
            Some((field.slot, to, chosen(field, &old)?))
        });
        let fields: Vec<(Slot, String, String)> = fields.collect();
        let card = &mut book.stage.cast[place];
        for name in found.names() {
            let mut names = std::iter::once(&card.name).chain(&card.others);
            if !names.any(|own| bare(own) == bare(name)) {
                card.others.push(name.clone());
            }
        }
        for (slot, to, text) in &fields {
            into_card(card, *slot, to, text);
        }
        self.taken.filled += usize::from(known.is_some() && !fields.is_empty());
        let name = card.name.clone();
        *card = std::mem::take(card).checked();
        if known.is_none() {
            self.known.card(card);
        }
        Entry::Card(name)
    }

    fn note(&mut self, book: &mut Book, found: &Found, target: &Target) -> Entry {
        let id = if let Target::Note(id) = target {
            *id
        } else {
            let kind = found.sort.kind().unwrap_or(Kind::Research);
            let mut note = Note::new(kind, &found.name, "");
            note.is_own = true;
            if !found.others.is_empty() {
                let others = found.others.join(", ");
                note.extra.push((OTHERS.to_owned(), others));
            }
            self.taken.new += 1;
            let id = book.note(note.clone());
            self.known.note(&Note { id, ..note });
            id
        };
        let Some(note) = book.notes.iter_mut().find(|note| note.id == id) else {
            return Entry::Note(id);
        };
        let mut is_filled = false;
        for field in &found.fields {
            let old = in_note(note, field.slot, found.sort);
            if let Some(text) = chosen(field, &old) {
                into_note(note, field.slot, found.sort, &text);
                is_filled = true;
            }
        }
        note.is_own |= is_filled;
        self.taken.filled += usize::from(is_filled && *target != Target::New);
        Entry::Note(id)
    }

    fn part(&mut self, book: &mut Book, part: Part, found: &Found) {
        let Some(field) = found.field(Slot::What) else {
            return;
        };
        let old = book.idea.part(part).to_owned();
        if let Some(text) = chosen(field, &old) {
            book.idea.set(part, &text);
            self.count(&old);
        }
    }

    fn genre(&mut self, book: &mut Book, found: &Found) {
        let Some(field) = found.field(Slot::What) else {
            return;
        };
        let old = book.genre.names().join(", ");
        let Some(text) = chosen(field, &old) else {
            return;
        };
        let text = if field.choice == Choice::Both && !old.is_empty() {
            format!("{old}, {}", field.text)
        } else {
            text
        };
        let bare = |name: &str| told(name).trim_end_matches('.').to_lowercase();
        let mut names = text.split(',').map(bare);
        book.genre.main = names.next().unwrap_or_default();
        book.genre.more = names.take(GENRES).collect();
        book.genre = std::mem::take(&mut book.genre).checked();
        self.count(&old);
    }

    fn count(&mut self, old: &str) {
        let is_new = old.trim().is_empty();
        self.taken.new += usize::from(is_new);
        self.taken.filled += usize::from(!is_new);
    }

    fn point(&mut self, book: &mut Book, found: &Found) -> Option<Entry> {
        let text = whole(found);
        let last = book.points.last().map(|point| point.id);
        let id = book.add_point(last, &text)?;
        self.known.point(&text);
        let persons = persons_in(&text, self.found).into_iter();
        let cards = persons.filter(|place| !self.found[*place].is_out);
        let cards = cards.map(|place| name_of(&self.names, &self.found[place].name));
        let cards: Vec<String> = cards.collect();
        if let Some(point) = book.point_mut(id) {
            (point.stand, point.cards) = (Stand::Planned, cards);
        }
        self.taken.new += 1;
        Some(Entry::Point(id))
    }

    fn questions(&mut self, book: &mut Book, found: &Found) {
        for field in found
            .fields
            .iter()
            .filter(|field| field.is_open() && !field.is_out)
        {
            let ways: Vec<String> = field
                .ways
                .iter()
                .map(|way| format!("\u{201c}{}\u{201d}", spoken(way.spot, self.sources)))
                .collect();
            let name = field.slot.name(found.sort);
            let text = format!(
                "{}, {}: which one is right? {}",
                found.title(),
                name.to_lowercase(),
                ways.join(" or ")
            );
            let mut note = Note::open(&text);
            note.is_own = true;
            let is_known = book.notes.iter().any(|own| own.text == note.text);
            if !is_known {
                let id = book.note(note);
                self.taken.open += 1;
                for way in &field.ways {
                    self.origin(book, &Entry::Note(id), way.spot);
                }
            }
        }
    }
}

fn whole(found: &Found) -> String {
    let texts = found.fields.iter().filter(|field| !field.is_out);
    let texts: Vec<&str> = texts.map(|field| field.text.as_str()).collect();
    let text = texts.join(" ").trim().to_owned();
    if text.contains(&found.name) {
        text
    } else {
        format!("{}: {text}", found.name)
    }
}

fn page(book: &mut Book, source: &Source) -> u32 {
    let is_own = |note: &&Note| note.kind == Kind::Research && note.page == source.text;
    if let Some(note) = book.notes.iter().find(is_own) {
        return note.id;
    }
    let mut note = Note::new(Kind::Research, &source.name, "");
    note.is_own = true;
    note.page.clone_from(&source.text);
    book.note(note)
}

#[cfg(test)]
mod tests {
    use super::super::found::{Fact, Pick};
    use super::*;

    const TEXT: &str = "Ilse Marrow is thin. Ilse is 34. Ilse is 31. Corin trusts Ilse. \
The bell costs a memory. The coast follows her map. Ilse burns the map. A quiet fantasy.";

    fn sources() -> Vec<Source> {
        vec![Source {
            name: "Lore".into(),
            text: TEXT.into(),
        }]
    }

    fn fact(text: &str, quote: &str) -> Fact {
        let from = TEXT.find(quote).unwrap();
        Fact {
            text: text.into(),
            spot: Spot {
                source: 0,
                from,
                until: from + quote.len(),
            },
        }
    }

    fn all() -> Vec<Found> {
        let mut ilse = Found::new(Sort::Person, "Ilse Marrow");
        ilse.others.push("Ilse".into());
        ilse.add(Slot::Look, "", fact("thin", "Ilse Marrow is thin."));
        ilse.fields.push(Filled {
            slot: Slot::Age,
            ways: vec![fact("34", "Ilse is 34."), fact("31", "Ilse is 31.")],
            ..Filled::default()
        });
        let mut corin = Found::new(Sort::Person, "Corin");
        corin.add(
            Slot::Tie,
            "Ilse Marrow",
            fact("trusts Ilse", "Corin trusts Ilse."),
        );
        let mut bell = Found::new(Sort::Magic, "The bell");
        bell.add(
            Slot::Cost,
            "",
            fact("costs a memory", "The bell costs a memory."),
        );
        let mut idea = Found::new(Sort::Idea, "");
        let premise = "The coast follows her map.";
        idea.add(Slot::What, "", fact(premise, premise));
        let mut point = Found::new(Sort::Point, "");
        point.add(
            Slot::What,
            "",
            fact("Ilse burns the map.", "Ilse burns the map."),
        );
        let mut genre = Found::new(Sort::Genre, "");
        genre.add(Slot::What, "", fact("fantasy, mystery", "A quiet fantasy."));
        vec![ilse, corin, bell, idea, point, genre]
    }

    fn taken(book: &mut Book, all: &[Found]) -> Taken {
        Taker::new(&sources(), all).take_over(book)
    }

    #[test]
    fn everything_finds_its_page_in_an_empty_book() {
        let mut book = Book::new("a");
        let count = taken(&mut book, &all());
        assert_eq!((count.new, count.filled, count.open), (6, 0, 1));
        let ilse = book.stage.card("Ilse Marrow").unwrap();
        assert_eq!((ilse.look.as_str(), ilse.age), ("Thin.", None));
        assert!(ilse.is_kept && !ilse.is_here && ilse.others == ["Ilse"]);
        let corin = book.stage.card("Corin").unwrap();
        assert_eq!(corin.relations[0].to, "Ilse Marrow");
        let bell = book.notes.iter().find(|note| note.name == "The bell");
        let bell = bell.unwrap();
        assert_eq!(
            bell.extra,
            [("What it costs".into(), "Costs a memory.".into())]
        );
        assert_eq!(book.idea.idea, "The coast follows her map.");
        assert_eq!(book.points[0].stand, Stand::Planned);
        assert_eq!(book.points[0].cards, ["Ilse Marrow"]);
        assert_eq!(
            (book.genre.main.as_str(), &book.genre.more[..]),
            ("fantasy", &["mystery".to_owned()][..])
        );
        let page = book.notes.iter().find(|note| note.kind == Kind::Research);
        assert_eq!(page.unwrap().page, TEXT);
        let open = book.notes.iter().find(|note| note.kind == Kind::Promise);
        assert!(
            open.unwrap()
                .text
                .contains("\u{201c}Ilse is 34.\u{201d} or \u{201c}Ilse is 31.\u{201d}")
        );
        let bell = Entry::Note(bell.id);
        let origin = book.origins_of(&bell).next().unwrap();
        assert_eq!(origin.quote, "The bell costs a memory.");
        assert!(book.origin_at(origin).is_some());
    }

    #[test]
    fn a_second_time_nothing_is_doubled() {
        let mut book = Book::new("a");
        taken(&mut book, &all());
        let before = book.clone();
        let count = taken(&mut book, &all());
        assert_eq!(count, Taken::default());
        assert_eq!(book, before);
    }

    #[test]
    fn a_known_card_gets_only_what_is_empty() {
        let mut book = Book::new("a");
        let mut card = Card::new("Ilse", Owner::Writer);
        card.look = "Tall.".into();
        book.stage.cast.push(card);
        let mut all = all();
        assert_eq!(
            View::new(&book, &all).look(&all[0]).0,
            Target::Card("Ilse".into())
        );
        let clash = &View::new(&book, &all).look(&all[0]).1[0];
        assert_eq!(
            (clash.book.as_str(), clash.text.as_str()),
            ("Tall.", "Thin.")
        );
        all[0].fields[1].choose(Pick::One(1));
        let mut first = book.clone();
        taken(&mut first, &all);
        let ilse = first.stage.card("Ilse").unwrap();
        assert_eq!((ilse.look.as_str(), ilse.age), ("Tall.", Some(31)));
        assert_eq!(ilse.others, ["Ilse Marrow"]);
        assert_eq!(first.stage.card("Corin").unwrap().relations[0].to, "Ilse");
        assert_eq!(first.stage.cast.len(), 2);
        all[0].fields[0].choice = Choice::Both;
        taken(&mut book, &all);
        assert_eq!(book.stage.card("Ilse").unwrap().look, "Tall. Thin.");
    }

    #[test]
    fn what_the_card_says_already_is_no_difference() {
        let old = "Keeps the inn at the well. 51 years old.";
        assert!(is_told_in(old, "Keeps the inn at the well"));
        assert!(is_told_in(old, "51 years old. Keeps the inn at the well."));
        assert!(!is_told_in(old, "Keeps the inn."));
        assert!(!is_told_in("Not tall.", "Tall."));
    }

    #[test]
    fn a_page_made_from_the_text_is_filled_and_not_doubled() {
        let mut book = Book::new("a");
        let mut note = Note::new(Kind::Magic, "the great Bell", "It rings.");
        note.from = Some(1);
        let id = book.note(note);
        let all = all();
        assert_eq!(View::new(&book, &all).look(&all[2]).0, Target::Note(id));
        taken(&mut book, &all);
        let bells = book.notes.iter().filter(|note| note.kind == Kind::Magic);
        let [bell] = bells.collect::<Vec<_>>()[..] else {
            panic!("{:?}", book.notes);
        };
        assert_eq!(bell.text, "It rings.");
        assert!(bell.is_own && bell.extra.len() == 1);
        book.remove_note(id);
        assert!(!is_refused(&book, &all[2]));
        let mut again = Found::new(Sort::Magic, "the great Bell");
        again.add(Slot::What, "", fact("It rings", "The bell costs a memory."));
        assert!(is_refused(&book, &again));
    }

    #[test]
    fn what_is_not_ticked_stays_out() {
        let mut book = Book::new("a");
        let mut all = all();
        all[0].is_out = true;
        all[2].fields[0].is_out = true;
        taken(&mut book, &all);
        assert!(book.stage.card("Ilse Marrow").is_none());
        let bell = book.notes.iter().find(|note| note.name == "The bell");
        assert!(bell.unwrap().extra.is_empty());
        assert!(book.points[0].cards.is_empty());
    }
}
