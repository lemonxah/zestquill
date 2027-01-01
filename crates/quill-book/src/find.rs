use crate::book::{Book, Piece};
use crate::mark::{Run, kept};
use crate::pages::{Change, Edit, GAP, Pages, Para, Place};
use crate::quotes::plain;
use crate::words::short;
use std::ops::Range;

const MOST: usize = 5000;
const MOST_IN_TEXT: usize = 40;
const BEFORE: usize = 32;
const NEAR: usize = 20;
const LINE: usize = 110;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct How {
    pub is_exact: bool,
    pub is_whole: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum What {
    Chapter(u32),
    Text(Place, Place),
    Card(String),
    Note(u32),
    Point(u32),
    Thought(u32),
    Chat(u32, u32),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    pub what: What,
    pub title: String,
    pub line: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Hit {
    pub sheet: u32,
    pub before: String,
    pub word: String,
    pub after: String,
    pub is_off: bool,
}

impl Hit {
    fn is_like(&self, other: &Self) -> bool {
        let parts = |own: &Self| {
            (
                own.sheet,
                own.before.clone(),
                own.word.clone(),
                own.after.clone(),
            )
        };
        parts(self) == parts(other)
    }
}

pub fn keep_ticks(old: &[Hit], new: &mut [Hit]) {
    let most = old.len().min(new.len());
    let first = (0..most)
        .take_while(|at| old[*at].is_like(&new[*at]))
        .count();
    let last =
        (1..=most - first).take_while(|back| old[old.len() - back].is_like(&new[new.len() - back]));
    let last = last.count();
    for at in 0..first {
        new[at].is_off = old[at].is_off;
    }
    for back in 1..=last {
        let at = new.len() - back;
        new[at].is_off = old[old.len() - back].is_off;
    }
    if old.len() == new.len() {
        for at in first..new.len() - last {
            new[at].is_off = old[at].is_off;
        }
    }
}

fn is_letter(letter: Option<char>) -> bool {
    letter.is_some_and(char::is_alphanumeric)
}

fn match_at(text: &str, needle: &[char], is_exact: bool) -> Option<usize> {
    let mut needle = needle.iter().copied().peekable();
    for (at, letter) in text.char_indices() {
        if needle.peek().is_none() {
            return Some(at);
        }
        let letter = plain(letter);
        let is_same = if is_exact {
            needle.next() == Some(letter)
        } else {
            letter
                .to_lowercase()
                .all(|letter| needle.next() == Some(letter))
        };
        if !is_same {
            return None;
        }
    }
    needle.peek().is_none().then_some(text.len())
}

pub fn matches(text: &str, words: &str, how: How) -> Vec<Range<usize>> {
    let needle: Vec<char> = if how.is_exact {
        words.chars().map(plain).collect()
    } else {
        words.to_lowercase().chars().map(plain).collect()
    };
    let mut found = Vec::new();
    if needle.is_empty() {
        return found;
    }
    let mut from = 0;
    let mut before = None;
    for (at, letter) in text.char_indices() {
        let is_free = at >= from;
        let last = before.replace(letter);
        if !is_free {
            continue;
        }
        let Some(length) = match_at(&text[at..], &needle, how.is_exact) else {
            continue;
        };
        let end = at + length;
        let is_whole = !is_letter(last) && !is_letter(text[end..].chars().next());
        if how.is_whole && !is_whole {
            continue;
        }
        found.push(at..end);
        from = end;
    }
    found
}

fn start_of_line(text: &str, at: usize, most: usize) -> usize {
    let mut from = at.saturating_sub(most);
    while !text.is_char_boundary(from) {
        from -= 1;
    }
    if from == 0 {
        return 0;
    }
    let space = text[from..at].find(' ');
    space.map_or(from, |space| from + space + 1)
}

fn around(text: &str, range: &Range<usize>) -> String {
    let from = start_of_line(text, range.start, BEFORE);
    let start = if from > 0 { "\u{2026}" } else { "" };
    let line = text[from..].replace('\n', " ");
    format!("{start}{}", short(&line, LINE))
}

fn replaced(para: &Para, ranges: &[Range<usize>], new: &str) -> String {
    let mut runs = Vec::new();
    let mut raw = String::new();
    let mut from = 0;
    for range in ranges {
        runs.extend(para.shown.part(from..range.start));
        runs.push(Run {
            text: new.to_owned(),
            look: para.shown.look(range.start + 1),
        });
        raw.push_str(&para.shown.text[from..range.start]);
        raw.push_str(new);
        from = range.end;
    }
    runs.extend(para.shown.part(from..para.shown.text.len()));
    raw.push_str(&para.shown.text[from..]);
    kept(para.shown.is_plain().then_some(raw), &runs)
}

impl Pages {
    pub fn hit(&self, from: Place, until: Place) -> Option<Hit> {
        let spot = self.spot(from);
        let sheet = self.sheets.get(spot.sheet)?;
        let para = sheet.paras.get(spot.para)?;
        let text = para.shown.text.as_str();
        let range = spot.shown..para.shown.place(until.at.checked_sub(para.from)?);
        let start = start_of_line(text, range.start, NEAR);
        let sign = if start > 0 { "\u{2026}" } else { "" };
        let after = text.get(range.end..)?;
        Some(Hit {
            sheet: sheet.id,
            before: format!("{sign}{}", text.get(start..range.start)?),
            word: text.get(range)?.to_owned(),
            after: after.chars().take(LINE).collect(),
            is_off: false,
        })
    }

    pub fn find(&self, words: &str, how: How) -> Vec<(Place, Place)> {
        let mut found = Vec::new();
        for (sheet, own) in self.sheets.iter().enumerate() {
            for para in own.paras.iter().filter(|para| !para.is_break) {
                let place = |shown: usize| Place {
                    sheet,
                    at: para.from + para.shown.source(shown),
                };
                let hits = matches(&para.shown.text, words, how).into_iter();
                found.extend(hits.map(|hit| (place(hit.start), place(hit.end))));
                if found.len() >= MOST {
                    return found;
                }
            }
        }
        found
    }

    pub fn replace(&self, hits: &[(Place, Place)], new: &str) -> Edit {
        let new = new.replace('\n', " ");
        let mut edit = Edit {
            changes: Vec::new(),
            at: hits.first().map_or(Place::default(), |hit| hit.0),
        };
        for (place, sheet) in self.sheets.iter().enumerate() {
            let own: Vec<_> = hits
                .iter()
                .filter(|(from, _)| from.sheet == place)
                .collect();
            if own.is_empty() {
                continue;
            }
            let mut paras = Vec::with_capacity(sheet.paras.len());
            for (number, para) in sheet.paras.iter().enumerate() {
                let inside = own
                    .iter()
                    .filter(|(from, until)| from.at >= para.from && until.at <= para.end());
                let ranges: Vec<Range<usize>> = inside
                    .map(|(from, until)| {
                        let shown = |at: usize| para.shown.place(at - para.from);
                        shown(from.at)..shown(until.at)
                    })
                    .collect();
                let text = if ranges.is_empty() {
                    para.source.clone()
                } else if number == 0 {
                    let mut text = para.source.clone();
                    for range in ranges.iter().rev() {
                        text.replace_range(range.clone(), &new);
                    }
                    text
                } else {
                    replaced(para, &ranges, &new)
                };
                paras.push(text);
            }
            if paras[0] != sheet.title() {
                edit.changes.push(Change::Title(sheet.id, paras[0].clone()));
            }
            let body = paras[1..].join(GAP);
            if body != sheet.text()[sheet.body().min(sheet.end())..] {
                edit.changes.push(Change::Text(sheet.id, body));
            }
        }
        edit
    }
}

struct Seeker {
    words: Vec<String>,
    named: Vec<Found>,
    told: Vec<Found>,
}

impl Seeker {
    fn has_all(&self, text: &str) -> bool {
        let mut words = self.words.iter();
        words.all(|word| !matches(text, word, How::default()).is_empty())
    }

    fn look(&mut self, what: What, title: &str, line: &str, more: &str) {
        let found = |line: String| Found {
            what: what.clone(),
            title: title.to_owned(),
            line,
        };
        if self.has_all(title) {
            self.named.push(found(short(line, LINE)));
            return;
        }
        if !self.has_all(&format!("{title}\n{line}\n{more}")) {
            return;
        }
        let first = self.words.first().map_or("", String::as_str);
        let shown = [line, more].into_iter().find_map(|text| {
            let hits = matches(text, first, How::default());
            Some(around(text, hits.first()?))
        });
        self.told
            .push(found(shown.unwrap_or_else(|| short(line, LINE))));
    }
}

fn chat_line(piece: &Piece, words: &[String]) -> Option<String> {
    let first = matches(&piece.text, words.first()?, How::default());
    let has_all = words
        .iter()
        .all(|word| !matches(&piece.text, word, How::default()).is_empty());
    has_all.then(|| around(&piece.text, &first[0]))
}

impl Book {
    pub fn find(&self, pages: &Pages, words: &str) -> Vec<Found> {
        let mut seeker = Seeker {
            words: words.split_whitespace().map(str::to_owned).collect(),
            named: Vec::new(),
            told: Vec::new(),
        };
        if seeker.words.is_empty() {
            return Vec::new();
        }
        for chapter in &self.chapters {
            let line = self.summary(chapter.id);
            seeker.look(
                What::Chapter(chapter.id),
                &self.heading(chapter.id),
                &line,
                "",
            );
        }
        for card in &self.stage.cast {
            let fields = crate::Field::ALL.map(|field| card.field(field)).join("\n");
            let steps = card.steps.iter().map(|own| own.text.as_str());
            let ties = card.relations.iter().map(|own| own.text.as_str());
            let steps = steps.chain(ties).collect::<Vec<_>>().join("\n");
            let more = format!("{fields}\n{}\n{steps}", card.page);
            seeker.look(What::Card(card.name.clone()), &card.name, &card.who, &more);
        }
        for note in self.notes.iter().filter(|note| !note.is_empty()) {
            let extra: Vec<&str> = note.extra.iter().map(|(_, text)| text.as_str()).collect();
            let steps: Vec<&str> = note.steps.iter().map(|own| own.text.as_str()).collect();
            let more = format!("{}\n{}\n{}", extra.join("\n"), note.page, steps.join("\n"));
            seeker.look(What::Note(note.id), &note.name, &note.text, &more);
        }
        for (_, point) in crate::points::walk(&self.points) {
            seeker.look(What::Point(point.id), "Storyline", &point.text, "");
        }
        for thought in &self.thoughts {
            seeker.look(What::Thought(thought.id), "Idea", &thought.text, "");
        }
        for chat in &self.chats {
            for piece in &chat.pieces {
                if let Some(line) = chat_line(piece, &seeker.words) {
                    let title = chat.title.clone();
                    let what = What::Chat(chat.id, piece.id);
                    seeker.told.push(Found { what, title, line });
                }
            }
        }
        let mut found = seeker.named;
        found.append(&mut seeker.told);
        let hits = pages.find(words.trim(), How::default());
        for (from, until) in hits.into_iter().take(MOST_IN_TEXT) {
            let spot = pages.spot(from);
            let sheet = &pages.sheets[spot.sheet];
            let para = &sheet.paras[spot.para];
            if spot.para > 0 {
                let range = spot.shown..para.shown.place(until.at - para.from);
                found.push(Found {
                    what: What::Text(from, until),
                    title: self.heading(sheet.id),
                    line: around(&para.shown.text, &range),
                });
            }
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::notes::{Kind, Note};

    fn book() -> Book {
        let mut book = crate::samples::book();
        let id = book.new_chapter("The Mill");
        book.rewrite(
            id,
            "The *old mill* turns. Nobody mills here.\n\nOLD MILL, said Jem.",
        );
        book.note(Note::new(Kind::Place, "Mill", "Stands at the \u{c4}hre."));
        book.think("What if the mill is a clock?");
        book.add_point(None, "Jem finds the mill");
        book
    }

    #[test]
    fn words_are_found_in_any_case_and_as_whole_words() {
        let any = How::default();
        assert_eq!(matches("Old OLD bold", "old", any), [0..3, 4..7, 9..12]);
        let whole = How {
            is_whole: true,
            ..any
        };
        assert_eq!(matches("Old OLD bold", "old", whole), [0..3, 4..7]);
        let exact = How {
            is_exact: true,
            ..any
        };
        assert_eq!(
            matches("Old OLD bold", "old", exact).first(),
            Some(&(9..12))
        );
        assert_eq!(
            matches("an der \u{c4}hre", "\u{e4}hre", any).first(),
            Some(&(7..12))
        );
        assert_eq!(matches("aaaa", "aa", any), [0..2, 2..4]);
        assert!(matches("\u{130}x", "", any).is_empty());
        assert_eq!(matches("a \u{130}x", "x", any).len(), 1);
        assert_eq!(
            matches("I don\u{2019}t", "don't", exact).first(),
            Some(&(2..9))
        );
        let quoted = matches("\"No,\" she", "\u{201c}no,\u{201d}", any);
        assert_eq!(quoted.first(), Some(&(0..5)));
    }

    #[test]
    fn hits_in_the_text_can_be_replaced_with_their_look() {
        let mut book = book();
        let pages = Pages::of(&book);
        let hits = pages.find("old mill", How::default());
        assert_eq!(hits.len(), 2);
        let edit = pages.replace(&hits, "new inn");
        book.apply(&edit.changes);
        let id = book.chapters.last().unwrap().id;
        let wanted = "The *new inn* turns. Nobody mills here.\n\nnew inn, said Jem.";
        assert_eq!(book.text(id), wanted);
        let pages = Pages::of(&book);
        let edit = pages.replace(&pages.find("mill", How::default()), "tower");
        book.apply(&edit.changes);
        assert_eq!(book.chapter(id).unwrap().title, "The tower");
        assert!(book.text(id).contains("Nobody towers here"));
    }

    #[test]
    fn a_hit_is_told_with_the_words_around_it_and_keeps_its_tick() {
        let mut book = book();
        let id = book.chapters.last().unwrap().id;
        let told = |book: &Book, words: &str| -> Vec<Hit> {
            let pages = Pages::of(book);
            let hits = pages.find(words, How::default()).into_iter();
            hits.filter_map(|(from, until)| pages.hit(from, until))
                .collect()
        };
        let mut old = told(&book, "mill");
        assert_eq!(old.len(), 4);
        let parts = |own: &Hit| [own.before.clone(), own.word.clone(), own.after.clone()];
        assert_eq!(
            parts(&old[1]),
            ["The old ", "mill", " turns. Nobody mills here."]
        );
        assert_eq!(
            parts(&old[2]),
            ["\u{2026}mill turns. Nobody ", "mill", "s here."]
        );
        assert_eq!((old[2].sheet, parts(&old[3])[1].as_str()), (id, "MILL"));
        (old[1].is_off, old[3].is_off) = (true, true);
        let ticks = |hits: &[Hit]| hits.iter().map(|own| !own.is_off).collect::<Vec<_>>();
        book.rewrite(
            id,
            "The old mill turns. The mill sleeps. Nobody mills here.\n\nOLD MILL, said Jem.",
        );
        let mut new = told(&book, "mill");
        keep_ticks(&old, &mut new);
        assert_eq!(ticks(&new), [true, true, true, true, false]);
        book.rewrite(
            id,
            "The old mill turns. Nobody mills now.\n\nOLD MILL, said Jem.",
        );
        let mut new = told(&book, "mill");
        keep_ticks(&old, &mut new);
        assert_eq!(ticks(&new), [true, false, true, false]);
        keep_ticks(&old, &mut []);
        keep_ticks(&[], &mut new);
    }

    #[test]
    fn names_come_first_and_every_kind_is_found() {
        let book = book();
        let found = book.find(&Pages::of(&book), "mill");
        let titles: Vec<&str> = found.iter().map(|found| found.title.as_str()).collect();
        assert!(titles[0].ends_with("The Mill"), "{titles:?}");
        assert_eq!(titles[1..4], ["Mill", "Storyline", "Idea"]);
        assert!(matches!(found[4].what, What::Text(..)));
        assert_eq!(found[2].line, "Jem finds the mill");
        assert!(book.find(&Pages::of(&book), "  ").is_empty());
    }

    #[test]
    fn a_long_book_is_searched_quickly() {
        let mut book = Book::new("a");
        let page = "Jem goes on through the rain and looks for the door again. ".repeat(40);
        for count in 0..34 {
            let id = book.new_chapter(&format!("Part {count}"));
            book.rewrite(id, &[page.trim(); 7].join("\n\n"));
        }
        let pages = Pages::of(&book);
        let start = std::time::Instant::now();
        assert!(book.find(&pages, "nowhere to be found").is_empty());
        println!("searched {} words in {:?}", book.words(), start.elapsed());
        assert_eq!(pages.find("door", How::default()).len(), MOST);
    }
}
