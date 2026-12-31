use super::{GAP, Pages, Para, Place, Sheet, Spot, Step};
use crate::book::Book;
use crate::mark::{BREAK, Look, Run, Shown, kept, without, written};
use std::ops::Range;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    Title(u32, String),
    Text(u32, String),
    Gone(u32),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Edit {
    pub changes: Vec<Change>,
    pub at: Place,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    Italic,
    Bold,
}

struct Draft {
    sheet: usize,
    id: u32,
    paras: Vec<String>,
}

impl Draft {
    fn of(sheet: usize, own: &Sheet) -> Self {
        let paras = own.paras.iter().map(|para| para.source.clone());
        Self {
            sheet,
            id: own.id,
            paras: paras.collect(),
        }
    }

    fn changes(&self, old: &Sheet) -> Vec<Change> {
        let is_old = |range: Range<usize>| {
            let old = old.paras.get(range.clone()).unwrap_or(&[]).iter();
            old.map(|para| &para.source).eq(&self.paras[range])
        };
        let mut changes = Vec::new();
        if !is_old(0..1) {
            changes.push(Change::Title(self.id, self.paras[0].clone()));
        }
        if self.paras.len() != old.paras.len() || !is_old(1..self.paras.len()) {
            changes.push(Change::Text(self.id, self.paras[1..].join(GAP)));
        }
        changes
    }

    fn place(&self, para: usize, at: usize) -> Place {
        let before = self.paras[..para].iter();
        let from: usize = before.map(|para| para.len() + GAP.len()).sum();
        let sheet = self.sheet;
        Place {
            sheet,
            at: from + at,
        }
    }
}

fn halves(para: &Para, shown: usize) -> (String, String) {
    let length = para.shown.text.len();
    let half = |range: Range<usize>| {
        let raw = para
            .shown
            .is_plain()
            .then(|| para.shown.text[range.clone()].to_owned());
        kept(raw, &para.shown.part(range))
    };
    (half(0..shown), half(shown..length))
}

fn glued(left: &str, right: &str) -> (String, usize) {
    let (one, two) = (Shown::of(left), Shown::of(right));
    let shown = one.text.len();
    let is_plain = one.is_plain() && two.is_plain();
    let mut runs: Vec<Run> = one.pieces();
    runs.extend(two.pieces());
    let raw = is_plain.then(|| format!("{left}{right}"));
    (kept(raw, &runs), shown)
}

fn tidy(text: &str) -> String {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let is_kept = |letter: char| letter == '\n' || letter == '\t' || !letter.is_control();
    text.chars().filter(|letter| is_kept(*letter)).collect()
}

pub fn pasted(text: &str) -> String {
    let text = tidy(text);
    let text = text.trim_end_matches('\n');
    if text.contains(GAP) || !text.contains('\n') {
        return text.to_owned();
    }
    text.replace('\n', GAP)
}

impl Pages {
    fn cut(&self, from: Spot, until: Spot) -> (Vec<Draft>, Vec<Change>, usize) {
        let first = &self.sheets[from.sheet];
        let mut draft = Draft::of(from.sheet, first);
        let source = |shown: &str, at: usize| Shown::of(shown).source(at);
        if from == until {
            let para = &first.paras[from.para];
            return (vec![draft], Vec::new(), para.shown.source(from.shown));
        }
        let own = &first.paras[from.para];
        if (from.sheet, from.para) == (until.sheet, until.para) {
            let gone = from.shown..until.shown;
            let new = if from.para == 0 || own.is_break {
                [&own.source[..gone.start], &own.source[gone.end..]].concat()
            } else {
                without(&own.source, gone)
            };
            let at = if from.para == 0 {
                from.shown
            } else {
                source(&new, from.shown)
            };
            draft.paras[from.para] = new;
            return (vec![draft], Vec::new(), at);
        }
        let (left, _) = halves(own, from.shown);
        let last = &self.sheets[until.sheet];
        let (_, right) = halves(&last.paras[until.para], until.shown);
        if from.sheet == until.sheet {
            let at;
            if from.para == 0 {
                at = left.len();
                draft.paras.splice(0..until.para + 1, [left, right]);
            } else {
                let (new, shown) = glued(&left, &right);
                at = source(&new, shown);
                draft.paras.splice(from.para..until.para + 1, [new]);
            }
            return (vec![draft], Vec::new(), at);
        }
        let at = left.len();
        draft.paras.truncate(from.para);
        draft.paras.push(left);
        if from.para == 0 {
            draft.paras.push(String::new());
        }
        let mut end = Draft::of(until.sheet, last);
        if until.para == 0 {
            end.paras[0] = right;
        } else {
            end.paras.splice(0..until.para + 1, [String::new(), right]);
        }
        let between = &self.sheets[from.sheet + 1..until.sheet];
        let gone = between.iter().map(|sheet| Change::Gone(sheet.id)).collect();
        (vec![draft, end], gone, at)
    }

    fn done(&self, drafts: &[Draft], mut changes: Vec<Change>, at: Place) -> Edit {
        for draft in drafts {
            changes.extend(draft.changes(&self.sheets[draft.sheet]));
        }
        Edit { changes, at }
    }

    pub fn put(&self, from: Place, until: Place, text: &str, look: Option<Look>) -> Edit {
        let text = tidy(text);
        if self.is_empty() {
            return Edit::default();
        }
        let raw = self.clamp(from.min(until));
        let (from, until) = (self.spot(raw), self.spot(from.max(until)));
        let (mut drafts, changes, mut at) = self.cut(from, until);
        let draft = &mut drafts[0];
        let para = from.para;
        let own = &self.sheets[from.sheet].paras[para];
        if from == until {
            at = raw.at - own.from;
        }
        if text.is_empty() {
            let at = draft.place(para, at);
            return self.done(&drafts, changes, at);
        }
        if para == 0 {
            if text == GAP || text == "\n" {
                let at = draft.place(1, 0);
                return self.done(&drafts, changes, at);
            }
            let line: Vec<&str> = text.split('\n').filter(|part| !part.is_empty()).collect();
            let line = line.join(" ");
            draft.paras[0].insert_str(at, &line);
            let at = draft.place(0, at + line.len());
            return self.done(&drafts, changes, at);
        }
        let source = draft.paras[para].clone();
        if crate::mark::is_break(&source) {
            let mut new: Vec<String> = text.split(GAP).map(str::to_owned).collect();
            let count = new.len();
            let (place, is_after) = if at == 0 { (para, 0) } else { (para + 1, 1) };
            let last = new.last().map_or(0, String::len);
            draft.paras.splice(place..place, std::mem::take(&mut new));
            let at = draft.place(para + is_after + count - 1, last);
            return self.done(&drafts, changes, at);
        }
        let shown = Shown::of(&source);
        let place = shown.place(at);
        if text.contains(GAP) {
            let whole = Para {
                from: 0,
                source,
                shown,
                is_break: false,
                key: 0,
            };
            let (left, right) = halves(&whole, place);
            let right = right.trim_start().to_owned();
            let parts: Vec<&str> = text.split(GAP).collect();
            let last = parts.len() - 1;
            let mut new: Vec<String> = parts.into_iter().map(str::to_owned).collect();
            let left = if new[0].is_empty() {
                left.trim_end_matches(' ')
            } else {
                left.as_str()
            };
            new[0].insert_str(0, left);
            let at = new[last].len();
            new[last].push_str(&right);
            draft.paras.splice(para..para + 1, new);
            let at = draft.place(para + last, at);
            return self.done(&drafts, changes, at);
        }
        let is_other = look.is_some_and(|look| look != shown.look(place));
        let (new, at) = if is_other {
            let mut runs = shown.part(0..place);
            runs.push(Run {
                text: text.clone(),
                look: look.unwrap_or_default(),
            });
            runs.extend(shown.part(place..shown.text.len()));
            let new = written(&runs);
            let at = Shown::of(&new).source(place + text.len());
            (new, at)
        } else {
            let new = format!("{}{text}{}", &source[..at], &source[at..]);
            (new, at + text.len())
        };
        draft.paras[para] = new;
        let at = draft.place(para, at);
        self.done(&drafts, changes, at)
    }

    pub fn back_to(&self, at: Place, step: Step) -> Edit {
        let (from, until) = (self.walk(at, step), at);
        let (one, two) = (self.spot(from.min(until)), self.spot(from.max(until)));
        if one.sheet != two.sheet || one == two {
            return Edit {
                changes: Vec::new(),
                at,
            };
        }
        if one.para == 0 && two.para > 0 {
            return Edit {
                changes: Vec::new(),
                at: from,
            };
        }
        let paras = &self.sheets[one.sheet].paras;
        let is_over = one.para != two.para;
        if !is_over || !paras[one.para].is_break && !paras[two.para].is_break {
            return self.put(from, until, "", None);
        }
        let mut draft = Draft::of(one.sheet, &self.sheets[one.sheet]);
        let (gone, place) = if paras[one.para].is_break {
            (one.para, draft.place(one.para, 0))
        } else {
            (two.para, self.place(one))
        };
        draft.paras.remove(gone);
        self.done(&[draft], Vec::new(), place)
    }

    pub fn scene(&self, from: Place, until: Place) -> Edit {
        let spot = self.spot(from.min(until));
        let is_blank = |spot: Spot| {
            let para = self.para(spot.sheet, spot.para);
            para.is_some_and(|para| para.source.trim().is_empty())
        };
        if spot.para == 0 {
            return Edit {
                changes: Vec::new(),
                at: until,
            };
        }
        let text = if is_blank(spot) && from == until {
            format!("{BREAK}{GAP}")
        } else {
            format!("{GAP}{BREAK}{GAP}")
        };
        self.put(from, until, &text, None)
    }

    pub fn has_look(&self, from: Place, until: Place, pick: Pick) -> bool {
        let is_set = |look: &Look| match pick {
            Pick::Italic => look.is_italic,
            Pick::Bold => look.is_bold,
        };
        let parts = self.parts(from, until).into_iter();
        let mut runs = parts
            .filter(|(_, para, _)| *para > 0)
            .flat_map(|(sheet, para, range)| self.sheets[sheet].paras[para].shown.part(range));
        runs.all(|run| run.text.trim().is_empty() || is_set(&run.look))
    }

    pub fn set_look(&self, from: Place, until: Place, pick: Pick) -> (Edit, Place) {
        let is_on = !self.has_look(from, until, pick);
        let (from, until) = (from.min(until), from.max(until));
        let (one, two) = (self.spot(from), self.spot(until));
        let mut drafts: Vec<Draft> = Vec::new();
        for (sheet, para, range) in self.parts(from, until) {
            let own = &self.sheets[sheet].paras[para];
            if para == 0 || own.is_break || range.is_empty() {
                continue;
            }
            let mut runs = own.shown.part(0..range.start);
            runs.extend(own.shown.part(range.clone()).into_iter().map(|mut run| {
                match pick {
                    Pick::Italic => run.look.is_italic = is_on,
                    Pick::Bold => run.look.is_bold = is_on,
                }
                run
            }));
            runs.extend(own.shown.part(range.end..own.shown.text.len()));
            if drafts.last().is_none_or(|draft| draft.sheet != sheet) {
                drafts.push(Draft::of(sheet, &self.sheets[sheet]));
            }
            if let Some(draft) = drafts.last_mut() {
                draft.paras[para] = written(&runs);
            }
        }
        let find = |spot: Spot| {
            let draft = drafts.iter().find(|draft| draft.sheet == spot.sheet);
            draft.map_or(self.place(spot), |draft| {
                let shown = Shown::of(&draft.paras[spot.para]);
                draft.place(spot.para, shown.source(spot.shown))
            })
        };
        let (start, at) = (find(one), find(two));
        (self.done(&drafts, Vec::new(), at), start)
    }
}

impl Book {
    pub fn apply(&mut self, changes: &[Change]) -> bool {
        let mut is_changed = false;
        for change in changes {
            is_changed |= match change {
                Change::Title(id, title) => self.set_title(*id, title),
                Change::Text(id, text) => self.rewrite(*id, text),
                Change::Gone(id) => self.remove_chapter(*id),
            };
        }
        is_changed
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::chance::Chance;
    use crate::samples;

    pub fn book() -> Book {
        let mut book = samples::book();
        let id = book.now;
        book.set_title(id, "The Inn");
        book.rewrite(id, "Jem opens the door.\n\nMara *looks* up.\n\n***");
        let id = book.new_chapter("Rain");
        book.rewrite(id, "It rains.");
        book
    }

    struct Desk {
        book: Book,
        pages: Pages,
        at: Place,
    }

    impl Desk {
        fn new() -> Self {
            let book = book();
            Self {
                pages: Pages::of(&book),
                book,
                at: Place::default(),
            }
        }

        fn at(&mut self, sheet: usize, para: usize, shown: usize) -> Place {
            self.at = self.pages.place(Spot { sheet, para, shown });
            self.at
        }

        fn take(&mut self, edit: Edit) {
            self.book.apply(&edit.changes);
            self.pages.sync(&self.book);
            self.at = self.pages.clamp(edit.at);
        }

        fn put(&mut self, text: &str) {
            let edit = self.pages.put(self.at, self.at, text, None);
            self.take(edit);
        }

        fn text(&self, sheet: usize) -> String {
            self.pages.sheets[sheet].text()
        }
    }

    #[test]
    fn typing_goes_on_where_the_caret_is() {
        let mut desk = Desk::new();
        desk.at(0, 1, 19);
        for letter in [
            " ", "I", "t", " ", "i", "s", " ", "*", "o", "l", "d", "*", ".",
        ] {
            desk.put(letter);
        }
        assert!(
            desk.text(0)
                .starts_with("The Inn\n\nJem opens the door. It is *old*.\n\nMara")
        );
        desk.at(0, 2, 10);
        desk.put(" slowly");
        assert!(desk.text(0).contains("Mara *looks slowly* up."));
        let at = desk.at;
        let look = Some(Look::default());
        desk.take(desk.pages.put(at, at, "!", look));
        assert!(desk.text(0).contains("Mara *looks slowly*! up."));
    }

    #[test]
    fn enter_parts_a_paragraph_and_keeps_the_looks() {
        let mut desk = Desk::new();
        desk.at(0, 2, 7);
        desk.put(GAP);
        assert!(desk.text(0).contains("Mara *lo*\n\n*oks* up."));
        assert_eq!(
            desk.pages.spot(desk.at),
            Spot {
                sheet: 0,
                para: 3,
                shown: 0
            }
        );
        let edit = desk.pages.back_to(desk.at, Step::Left);
        desk.take(edit);
        assert!(desk.text(0).contains("Mara *looks* up."));
        desk.at(0, 0, 7);
        desk.put(GAP);
        assert_eq!(
            desk.pages.spot(desk.at),
            Spot {
                sheet: 0,
                para: 1,
                shown: 0
            }
        );
        desk.at(0, 0, 7);
        desk.put(" of\n\nMara");
        assert!(desk.text(0).starts_with("The Inn of Mara\n\nJem"));
    }

    #[test]
    fn a_scene_break_is_one_thing() {
        let mut desk = Desk::new();
        desk.at(0, 1, 19);
        let edit = desk.pages.scene(desk.at, desk.at);
        desk.take(edit);
        assert!(desk.text(0).contains("door.\n\n***\n\n\n\nMara"));
        desk.put("Later");
        assert!(desk.text(0).contains("door.\n\n***\n\nLater\n\nMara"));
        desk.at(0, 3, 0);
        let edit = desk.pages.back_to(desk.at, Step::Left);
        desk.take(edit);
        assert!(desk.text(0).contains("door.\n\nLater\n\nMara"));
        desk.at(0, 4, 3);
        desk.put("On");
        assert!(desk.text(0).ends_with("***\n\nOn"));
        let edit = desk
            .pages
            .scene(desk.pages.place(Spot::default()), Place::default());
        assert!(edit.changes.is_empty());
    }

    #[test]
    fn a_selection_over_chapters_is_deleted_and_the_chapters_stay() {
        let mut desk = Desk::new();
        let id = desk.book.new_chapter("Sun");
        desk.book.rewrite(id, "The sun comes.\n\nJem sleeps.");
        desk.pages.sync(&desk.book);
        let from = desk.at(0, 2, 5);
        let until = desk.at(2, 1, 4);
        let edit = desk.pages.put(until, from, "waits", None);
        assert_eq!(edit.changes.len(), 4);
        desk.take(edit);
        assert_eq!(desk.pages.sheets.len(), 2);
        assert!(desk.text(0).ends_with("door.\n\nMara waits"));
        assert_eq!(desk.text(1), "\n\nsun comes.\n\nJem sleeps.");
        let (from, until) = (Place::default(), desk.pages.walk(desk.at, Step::End));
        let edit = desk.pages.put(from, until, "", None);
        desk.take(edit);
        assert_eq!((desk.text(0).as_str(), desk.text(1).as_str()), (GAP, GAP));
        desk.at(1, 1, 0);
        let edit = desk.pages.back_to(desk.at, Step::Left);
        desk.take(edit);
        let edit = desk.pages.back_to(desk.at, Step::Left);
        desk.take(edit);
        assert_eq!(
            (desk.pages.sheets.len(), desk.at),
            (2, Place { sheet: 1, at: 0 })
        );
    }

    #[test]
    fn looks_are_set_over_paragraphs_and_taken_away_again() {
        let mut desk = Desk::new();
        let from = desk.at(0, 1, 10);
        let until = desk.at(0, 2, 10);
        let before = desk.text(0);
        assert!(!desk.pages.has_look(from, until, Pick::Italic));
        let (edit, start) = desk.pages.set_look(from, until, Pick::Italic);
        desk.take(edit);
        assert!(
            desk.text(0)
                .contains("Jem opens *the door.*\n\n*Mara looks* up.")
        );
        assert!(desk.pages.has_look(start, desk.at, Pick::Italic));
        let (edit, start) = desk.pages.set_look(start, desk.at, Pick::Bold);
        desk.take(edit);
        assert!(
            desk.text(0)
                .contains("Jem opens ***the door.***\n\n***Mara looks*** up.")
        );
        let (edit, start) = desk.pages.set_look(start, desk.at, Pick::Bold);
        desk.take(edit);
        let (edit, _) = desk.pages.set_look(start, desk.at, Pick::Italic);
        desk.take(edit);
        assert_eq!(desk.text(0), before.replace("*looks*", "looks"));
    }

    #[test]
    fn pasted_text_keeps_its_paragraphs() {
        assert_eq!(pasted("One.\r\nTwo.\r\n"), "One.\n\nTwo.");
        assert_eq!(pasted("One.\nline\n\nTwo.\u{7}"), "One.\nline\n\nTwo.");
        let mut desk = Desk::new();
        desk.at(1, 1, 3);
        let page = "The rain goes on. ".repeat(60);
        let text = vec![page.trim(); 25].join("\n");
        assert!(text.len() > 20_000);
        desk.put(&pasted(&text));
        assert_eq!(desk.pages.sheets[1].paras.len(), 26);
        assert!(desk.text(1).starts_with("Rain\n\nIt The rain"));
        assert!(desk.text(1).ends_with("goes on.rains."));
    }

    #[test]
    fn any_row_of_edits_leaves_pages_and_book_the_same() {
        let mut chance = Chance::from(5);
        let bits = [
            "a",
            " ",
            "*",
            "**",
            GAP,
            "\n",
            "\u{fc}",
            "word",
            "***",
            "\u{1f600}",
        ];
        for _ in 0..40 {
            let mut desk = Desk::new();
            let mut other = Place::default();
            for _ in 0..120 {
                let mut pick = |most: usize| chance.number() as usize % most;
                let place = Place {
                    sheet: pick(desk.pages.sheets.len()),
                    at: pick(90),
                };
                let edit = match pick(8) {
                    0 => {
                        desk.at = desk.pages.clamp(place);
                        continue;
                    }
                    1 => {
                        other = desk.pages.clamp(place);
                        desk.pages.set_look(desk.at, other, Pick::Italic).0
                    }
                    2 => desk.pages.back_to(desk.at, Step::Left),
                    3 => desk.pages.back_to(desk.at, Step::WordRight),
                    4 => desk
                        .pages
                        .put(desk.at, desk.pages.clamp(other), bits[pick(10)], None),
                    5 => desk.pages.scene(desk.at, desk.at),
                    _ => desk.pages.put(desk.at, desk.at, bits[pick(10)], None),
                };
                desk.take(edit);
                for (sheet, chapter) in desk.pages.sheets.iter().zip(&desk.book.chapters) {
                    let text = format!("{}{GAP}{}", chapter.title, desk.book.text(chapter.id));
                    assert_eq!(sheet.text(), text);
                }
            }
        }
    }
}
