use crate::book::Book;
use crate::cast::{Card, Field};
use crate::idea::Part;
use crate::notes::Note;
use crate::points::{Point, walk};
use std::ops::Range;

pub const SIGN: char = '@';

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    Card(String),
    Note(u32),
    Point(u32),
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Name {
    small: Vec<char>,
    shown: String,
    entry: Entry,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Names {
    all: Vec<Name>,
}

fn small(text: &str) -> Vec<char> {
    text.chars().flat_map(char::to_lowercase).collect()
}

fn long(text: &str, name: &[char]) -> Option<usize> {
    let mut wanted = name.iter();
    let mut letters = text.char_indices();
    while !wanted.as_slice().is_empty() {
        let (_, letter) = letters.next()?;
        for own in letter.to_lowercase() {
            if wanted.next() != Some(&own) {
                return None;
            }
        }
    }
    let end = letters.next();
    let is_whole = end.is_none_or(|(_, next)| !next.is_alphanumeric());
    is_whole.then(|| end.map_or(text.len(), |(at, _)| at))
}

fn signs(text: &str) -> impl Iterator<Item = usize> {
    let all = text.match_indices(SIGN).map(|(at, _)| at);
    all.filter(|at| !text[..*at].ends_with(char::is_alphanumeric))
}

impl Names {
    pub fn of(book: &Book) -> Self {
        let mut names = Self::default();
        for card in &book.stage.cast {
            let own = std::iter::once(&card.name).chain(&card.others);
            own.for_each(|name| names.add(name, Entry::Card(card.name.clone())));
        }
        let notes = book.notes.iter().filter(|note| note.over.is_none());
        notes.for_each(|note| names.add(&note.name, Entry::Note(note.id)));
        names.all.sort_by_key(|name| usize::MAX - name.small.len());
        names
    }

    fn add(&mut self, name: &str, entry: Entry) {
        let name = name.trim();
        if !name.is_empty() {
            self.all.push(Name {
                small: small(name),
                shown: name.to_owned(),
                entry,
            });
        }
    }

    pub fn find(&self, text: &str) -> Vec<(Range<usize>, &Entry)> {
        let found = signs(text).filter_map(|at| {
            let rest = &text[at + SIGN.len_utf8()..];
            let own = self.all.iter();
            own.filter_map(|name| Some((long(rest, &name.small)?, &name.entry)))
                .next()
                .map(|(long, entry)| (at..at + SIGN.len_utf8() + long, entry))
        });
        found.collect()
    }

    pub fn like(&self, start: &str, most: usize) -> Vec<String> {
        let start = small(start.trim_start());
        let is_first = |name: &&Name| name.small.starts_with(&start);
        let is_later = |name: &&Name| {
            let parts = name.small.split(|letter| !letter.is_alphanumeric());
            !is_first(name) && parts.skip(1).any(|part| part.starts_with(&start))
        };
        let of = |own: &dyn Fn(&&Name) -> bool| {
            let found = self.all.iter().filter(|name| own(name));
            let mut found: Vec<String> = found.map(|name| name.shown.clone()).collect();
            found.sort_by_key(|name| name.to_lowercase());
            found
        };
        let mut found = of(&is_first);
        found.append(&mut of(&is_later));
        found.dedup();
        found.truncate(most);
        found
    }
}

pub fn begun(before: &str) -> Option<&str> {
    let at = signs(before).last()?;
    let start = &before[at + SIGN.len_utf8()..];
    let is_name = |letter: char| letter.is_alphanumeric() || " -'\u{2019}.".contains(letter);
    let is_fine = start.chars().count() <= 40 && start.chars().all(is_name);
    (is_fine && !start.starts_with(' ')).then_some(start)
}

fn of_card(card: &mut Card) -> Vec<&mut String> {
    let mut texts = vec![
        &mut card.who,
        &mut card.look,
        &mut card.speech,
        &mut card.wants,
        &mut card.hides,
        &mut card.stands,
        &mut card.knows,
        &mut card.history,
        &mut card.arc,
        &mut card.page,
    ];
    for own in &mut card.relations {
        texts.push(&mut own.text);
        texts.extend(own.steps.iter_mut().map(|step| &mut step.text));
    }
    texts.extend(card.steps.iter_mut().map(|step| &mut step.text));
    texts
}

fn of_note(note: &mut Note) -> Vec<&mut String> {
    let mut texts = vec![&mut note.text, &mut note.page];
    texts.extend(note.extra.iter_mut().map(|(_, text)| text));
    texts.extend(note.steps.iter_mut().map(|step| &mut step.text));
    texts
}

fn change_points(points: &mut [Point], change: &mut impl FnMut(&mut String)) {
    for point in points {
        change(&mut point.text);
        change_points(&mut point.points, change);
    }
}

impl Book {
    fn words_of(&self, entry: &Entry) -> String {
        match entry {
            Entry::Card(name) => {
                let own = self.stage.cast.iter().find(|card| card.name == *name);
                own.map_or(String::new(), |card| {
                    let fields = Field::ALL.into_iter().skip(1).map(|own| card.field(own));
                    let ties = card.relations.iter().map(|own| own.text.clone());
                    let page = std::iter::once(card.page.clone());
                    let steps = card.steps.iter().map(|own| own.text.clone());
                    fields
                        .chain(ties)
                        .chain(steps)
                        .chain(page)
                        .collect::<Vec<_>>()
                        .join("\n")
                })
            }
            Entry::Note(id) => {
                let own = self.notes.iter().find(|note| note.id == *id);
                own.map_or(String::new(), |note| {
                    let more = note.extra.iter().map(|(_, text)| text.as_str());
                    let own = [note.text.as_str(), note.page.as_str()].into_iter();
                    let steps = note.steps.iter().map(|own| own.text.as_str());
                    own.chain(more).chain(steps).collect::<Vec<_>>().join("\n")
                })
            }
            Entry::Point(id) => self
                .point(*id)
                .map_or(String::new(), |own| own.text.clone()),
        }
    }

    pub fn entry_name(&self, entry: &Entry) -> String {
        match entry {
            Entry::Card(name) => name.clone(),
            Entry::Note(id) => {
                let own = self.notes.iter().find(|note| note.id == *id);
                own.map(|note| crate::words::short(&note.words(), 60))
                    .unwrap_or_default()
            }
            Entry::Point(id) => {
                let own = self.point(*id).map(|own| own.text.as_str());
                crate::words::short(own.unwrap_or_default(), 60)
            }
        }
    }

    pub fn links_of(&self, entry: &Entry) -> Vec<Entry> {
        let text = self.words_of(entry);
        let mut links: Vec<Entry> = Vec::new();
        if !text.contains(SIGN) {
            return links;
        }
        for (_, found) in Names::of(self).find(&text) {
            if found != entry && !links.contains(found) {
                links.push(found.clone());
            }
        }
        links
    }

    pub fn named_by(&self, entry: &Entry) -> Vec<Entry> {
        let cards = self.stage.cast.iter();
        let cards = cards.map(|card| Entry::Card(card.name.clone()));
        let notes = self.notes.iter().map(|note| Entry::Note(note.id));
        let points = walk(&self.points).into_iter();
        let points = points.map(|(_, point)| Entry::Point(point.id));
        let all = cards.chain(notes).chain(points);
        let mut names = None;
        let named = all.filter(|other| {
            let text = self.words_of(other);
            if other == entry || !text.contains(SIGN) {
                return false;
            }
            let names = names.get_or_insert_with(|| Names::of(self));
            names.find(&text).iter().any(|(_, found)| *found == entry)
        });
        named.collect()
    }

    pub fn change_links(&mut self, old: &str, new: &str) -> bool {
        let mut is_changed = false;
        let mut names = Names::of(self);
        let own = Entry::Point(u32::MAX);
        names.all.retain(|name| name.small != small(old));
        names.add(old, own.clone());
        names.all.sort_by_key(|name| usize::MAX - name.small.len());
        let mut change = |text: &mut String| {
            if !text.contains(SIGN) {
                return;
            }
            for (range, found) in names.find(text).into_iter().rev() {
                if *found == own {
                    text.replace_range(range.start + SIGN.len_utf8()..range.end, new);
                    is_changed = true;
                }
            }
        };
        for card in &mut self.stage.cast {
            of_card(card).into_iter().for_each(&mut change);
        }
        for note in &mut self.notes {
            of_note(note).into_iter().for_each(&mut change);
        }
        for thought in &mut self.thoughts {
            change(&mut thought.text);
        }
        change_points(&mut self.points, &mut change);
        for part in Part::ALL {
            let mut text = self.idea.part(part).to_owned();
            change(&mut text);
            self.idea.set(part, &text);
        }
        is_changed
    }

    pub fn rename_card(&mut self, old: &str, new: &str) {
        self.change_links(old, new);
        self.change_cast(|stage| {
            for card in &mut stage.cast {
                if card.name == old {
                    new.clone_into(&mut card.name);
                    card.is_kept = true;
                }
                for relation in card.relations.iter_mut().filter(|own| own.to == old) {
                    new.clone_into(&mut relation.to);
                }
            }
        });
        self.rename(old, new);
        self.rename_origins(old, new);
        let swap = |names: &mut Vec<String>| {
            let own = names.iter_mut().filter(|name| *name == old);
            own.for_each(|name| new.clone_into(name));
        };
        self.each_point(|point| swap(&mut point.cards));
        self.notes.iter_mut().for_each(|note| swap(&mut note.knows));
    }

    pub fn drop_card(&mut self, name: &str) {
        self.change_cast(|stage| {
            stage.cast.retain(|card| card.name != name);
            for card in &mut stage.cast {
                card.relations.retain(|own| own.to != name);
            }
        });
        self.each_point(|point| point.cards.retain(|own| own != name));
        for note in &mut self.notes {
            note.knows.retain(|own| own != name);
        }
    }

    pub fn drop_note(&mut self, id: u32) {
        self.remove_note(id);
        self.each_point(|point| point.lines.retain(|own| *own != id));
        self.branches.forget(id);
    }

    fn each_point(&mut self, mut change: impl FnMut(&mut Point)) {
        fn go(points: &mut [Point], change: &mut impl FnMut(&mut Point)) {
            for point in points {
                change(point);
                go(&mut point.points, change);
            }
        }
        go(&mut self.points, &mut change);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cast::Owner;
    use crate::notes::Kind;

    fn book() -> (Book, u32, u32) {
        let mut book = Book::new("a");
        for name in ["Jem", "Jem Tarrow", "Mara"] {
            book.stage.cast.push(Card::new(name, Owner::Shared));
        }
        book.stage.cast[2].others = vec!["the woman with the lamp".into()];
        let inn = book.note(Note::new(Kind::Place, "The Inn", "Kept by @mara."));
        let point = book
            .add_point(None, "@Jem Tarrow comes to @the inn")
            .unwrap();
        (book, inn, point)
    }

    #[test]
    fn the_longest_name_counts_and_letters_may_be_large_or_small() {
        let (book, inn, point) = book();
        let names = Names::of(&book);
        let text = "@jem tarrow, @Jem; a@mara @Jemima (@THE WOMAN WITH THE LAMP) @ @";
        let found = names.find(text);
        let own: Vec<&str> = found
            .iter()
            .map(|(range, _)| &text[range.clone()])
            .collect();
        assert_eq!(own, ["@jem tarrow", "@Jem", "@THE WOMAN WITH THE LAMP"]);
        assert_eq!(*found[2].1, Entry::Card("Mara".into()));
        let links = book.links_of(&Entry::Point(point));
        assert_eq!(links, [Entry::Card("Jem Tarrow".into()), Entry::Note(inn)]);
        assert_eq!(book.named_by(&Entry::Note(inn)), [Entry::Point(point)]);
        let mara = Entry::Card("Mara".into());
        assert_eq!(book.named_by(&mara), [Entry::Note(inn)]);
        assert!(book.named_by(&Entry::Card("Jem".into())).is_empty());
    }

    #[test]
    fn links_follow_a_new_name() {
        let (mut book, inn, point) = book();
        book.stage.cast[0].who = "Sister of @Jem Tarrow, not @Jem.".into();
        book.point_mut(point).unwrap().cards = vec!["Jem Tarrow".into()];
        book.notes[0].knows = vec!["Mara".into(), "Jem Tarrow".into()];
        book.rename_card("Jem Tarrow", "Ilse");
        assert_eq!(book.stage.cast[0].who, "Sister of @Ilse, not @Jem.");
        let own = book.point(point).unwrap();
        assert_eq!(own.text, "@Ilse comes to @the inn");
        assert_eq!(own.cards, ["Ilse"]);
        assert_eq!(book.notes[0].knows, ["Mara", "Ilse"]);
        book.change_links("The Inn", "The Ford");
        assert_eq!(book.point(point).unwrap().text, "@Ilse comes to @The Ford");
        book.drop_card("Ilse");
        assert!(book.point(point).unwrap().cards.is_empty());
        book.point_mut(point).unwrap().lines = vec![inn];
        book.drop_note(inn);
        assert!(book.point(point).unwrap().lines.is_empty());
    }

    #[test]
    fn a_begun_name_is_completed() {
        let (book, ..) = book();
        let names = Names::of(&book);
        assert_eq!(begun("He met @Je"), Some("Je"));
        assert_eq!(begun("He met @"), Some(""));
        assert_eq!(begun("a@b"), None);
        assert_eq!(begun("He met @ "), None);
        assert_eq!(begun("He met @Jem, and"), None);
        assert_eq!(names.like("je", 5), ["Jem", "Jem Tarrow"]);
        assert_eq!(names.like("lam", 5), ["the woman with the lamp"]);
        assert_eq!(names.like("", 2).len(), 2);
        assert!(names.like("jem x", 5).is_empty());
    }
}
