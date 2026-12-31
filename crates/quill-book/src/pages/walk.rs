use super::{Pages, Place, Spot};
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Left,
    Right,
    WordLeft,
    WordRight,
    ParaUp,
    ParaDown,
    Start,
    End,
}

fn before(text: &str, at: usize) -> usize {
    let mut letters = text.grapheme_indices(true).map(|(at, _)| at);
    letters.rfind(|place| *place < at).unwrap_or(0)
}

fn after(text: &str, at: usize) -> usize {
    let mut letters = text.grapheme_indices(true).map(|(at, _)| at);
    letters.find(|place| *place > at).unwrap_or(text.len())
}

fn word_before(text: &str, at: usize) -> usize {
    let mut words = text.unicode_word_indices().map(|(at, _)| at);
    words.rfind(|place| *place < at).unwrap_or(0)
}

fn word_after(text: &str, at: usize) -> usize {
    let mut words = text
        .unicode_word_indices()
        .map(|(at, word)| at + word.len());
    words.find(|place| *place > at).unwrap_or(text.len())
}

impl Pages {
    fn length(&self, spot: Spot) -> usize {
        self.para(spot.sheet, spot.para)
            .map_or(0, |para| para.shown.text.len())
    }

    fn back(&self, spot: Spot) -> Option<Spot> {
        let spot = match (spot.para, spot.sheet) {
            (0, 0) => return None,
            (0, sheet) => Spot {
                sheet: sheet - 1,
                para: self.sheets[sheet - 1].paras.len() - 1,
                shown: 0,
            },
            (para, _) => Spot {
                para: para - 1,
                shown: 0,
                ..spot
            },
        };
        let shown = self.length(spot);
        Some(Spot { shown, ..spot })
    }

    fn ahead(&self, spot: Spot) -> Option<Spot> {
        let Spot { sheet, para, .. } = spot;
        if para + 1 < self.sheets.get(sheet)?.paras.len() {
            let para = para + 1;
            return Some(Spot {
                sheet,
                para,
                shown: 0,
            });
        }
        let sheet = sheet + 1;
        let is_there = sheet < self.sheets.len();
        is_there.then_some(Spot {
            sheet,
            para: 0,
            shown: 0,
        })
    }

    pub fn walk(&self, place: Place, step: Step) -> Place {
        let spot = self.spot(place);
        let Some(para) = self.para(spot.sheet, spot.para) else {
            return Place::default();
        };
        let text = para.shown.text.as_str();
        let at = spot.shown;
        let inside = |shown: usize| Spot { shown, ..spot };
        let new = match step {
            Step::Left | Step::WordLeft if at == 0 => self.back(spot).unwrap_or(spot),
            Step::Right | Step::WordRight if at == text.len() => self.ahead(spot).unwrap_or(spot),
            Step::Left | Step::WordLeft if para.is_break => inside(0),
            Step::Right | Step::WordRight if para.is_break => inside(text.len()),
            Step::Left => inside(before(text, at)),
            Step::Right => inside(after(text, at)),
            Step::WordLeft => inside(word_before(text, at)),
            Step::WordRight => inside(word_after(text, at)),
            Step::ParaUp if at > 0 => inside(0),
            Step::ParaUp => self
                .back(spot)
                .map_or(spot, |spot| Spot { shown: 0, ..spot }),
            Step::ParaDown => self.ahead(spot).unwrap_or_else(|| inside(text.len())),
            Step::Start => Spot::default(),
            Step::End => {
                return self.clamp(Place {
                    sheet: self.sheets.len(),
                    at: 0,
                });
            }
        };
        self.place(new)
    }

    pub fn word(&self, place: Place) -> (Place, Place) {
        let spot = self.spot(place);
        let Some(para) = self.para(spot.sheet, spot.para) else {
            return (place, place);
        };
        let mut words = para.shown.text.split_word_bound_indices();
        let length = para.shown.text.len();
        let at = if spot.shown == length && length > 0 {
            before(&para.shown.text, length)
        } else {
            spot.shown
        };
        let word = words.find(|(from, word)| (*from..from + word.len()).contains(&at));
        let range = word.map_or(0..0, |(from, word)| from..from + word.len());
        let at = |shown: usize| self.place(Spot { shown, ..spot });
        (at(range.start), at(range.end))
    }

    pub fn paragraph(&self, place: Place) -> (Place, Place) {
        let spot = self.spot(place);
        let end = self.length(spot);
        let at = |shown: usize| self.place(Spot { shown, ..spot });
        (at(0), at(end))
    }

    pub fn whole_sheet(&self, place: Place) -> (Place, Place) {
        let sheet = place.sheet.min(self.sheets.len().saturating_sub(1));
        let own = self.sheets.get(sheet);
        let (body, end) = own.map_or((0, 0), |own| (own.body(), own.end()));
        let title = own.map_or(0, |own| own.title().len());
        let (from, until) = if place.at < body {
            (0, title)
        } else {
            (body, end)
        };
        (Place { sheet, at: from }, Place { sheet, at: until })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown(pages: &Pages, place: Place) -> (usize, usize, usize) {
        let spot = pages.spot(place);
        (spot.sheet, spot.para, spot.shown)
    }

    #[test]
    fn steps_go_over_marks_paragraphs_and_chapters() {
        let pages = Pages::of(&super::super::edit::tests::book());
        let mut place = Place::default();
        let mut seen = vec![place];
        loop {
            let next = pages.walk(place, Step::Right);
            if next == place {
                break;
            }
            assert!(next > place);
            place = next;
            seen.push(place);
        }
        assert_eq!(place, pages.walk(Place::default(), Step::End));
        for wanted in seen.iter().rev() {
            assert_eq!(shown(&pages, place), shown(&pages, *wanted));
            place = pages.walk(place, Step::Left);
        }
        assert_eq!(place, Place::default());
    }

    #[test]
    fn words_and_paragraphs_are_found() {
        let pages = Pages::of(&super::super::edit::tests::book());
        let at = |sheet, para, shown| pages.place(Spot { sheet, para, shown });
        let go = |place, step| shown(&pages, pages.walk(place, step));
        assert_eq!(go(at(0, 2, 0), Step::WordRight), (0, 2, 4));
        assert_eq!(go(at(0, 2, 4), Step::WordRight), (0, 2, 10));
        assert_eq!(go(at(0, 2, 10), Step::WordLeft), (0, 2, 5));
        assert_eq!(go(at(0, 2, 5), Step::ParaUp), (0, 2, 0));
        assert_eq!(go(at(0, 2, 0), Step::ParaUp), (0, 1, 0));
        assert_eq!(go(at(0, 2, 5), Step::ParaDown), (0, 3, 0));
        assert_eq!(go(at(0, 3, 0), Step::Right), (0, 3, 3));
        let (from, until) = pages.word(at(0, 2, 6));
        assert_eq!(pages.copied(from, until), "looks");
        let (from, until) = pages.word(at(0, 2, 14));
        assert_eq!(pages.copied(from, until), ".");
        let (from, until) = pages.paragraph(at(0, 2, 6));
        assert_eq!(pages.copied(from, until), "Mara looks up.");
        let empty = Pages::default();
        assert_eq!(empty.walk(Place::default(), Step::Right), Place::default());
        assert_eq!(
            empty.word(Place::default()),
            (Place::default(), Place::default())
        );
    }
}
