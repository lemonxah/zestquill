use super::Lore;
use super::check;
use super::found::Found;
use super::heads;
use super::sort::Slot;
use super::text::{Row, Source, Spot, rows, told};
use quill_book::words::count;
use std::ops::Range;

const FEWEST: usize = 5;
const SPARE: usize = 3;
const NEAR: usize = 8000;
const GAP: &str = "\n\n";

struct Told<'a> {
    spot: Spot,
    text: &'a str,
    found: &'a Found,
}

fn told_in(found: &[Found]) -> Vec<Told<'_>> {
    let mut all = Vec::new();
    for found in found {
        let fields = found.fields.iter();
        let fields = fields.filter(|field| field.slot != Slot::Pronoun);
        let facts = fields.flat_map(|field| field.facts.iter().chain(&field.ways));
        all.extend(facts.map(|fact| Told {
            spot: fact.spot,
            text: &fact.text,
            found,
        }));
    }
    all.sort_by_key(|own| own.spot);
    all
}

fn within<'a>(all: &'a [Told<'a>], source: usize, row: &Row) -> &'a [Told<'a>] {
    let place =
        |at: usize| all.partition_point(|own| (own.spot.source, own.spot.from) < (source, at));
    &all[place(row.at.start)..place(row.at.end)]
}

fn is_told(text: &str, at: &Range<usize>, own: &[&Told]) -> bool {
    if own.iter().any(|own| own.text.len() * 2 > at.len()) {
        return true;
    }
    let words = own.iter().flat_map(|own| {
        let names = own.found.names().map(String::as_str);
        names.chain(std::iter::once(own.text))
    });
    let words: Vec<&str> = words.collect();
    let words = words.join(" ");
    let rest = heads::split_label(text, at.clone()).map(|(_, rest)| rest);
    let is_left = |at: Range<usize>| check::left(&words, &text[at], SPARE);
    !own.is_empty() && (!is_left(at.clone()) || rest.is_some_and(|rest| !is_left(rest)))
}

fn open_in(row: &Row, own: &[Told], text: &str) -> Vec<Range<usize>> {
    if own.is_empty() {
        return vec![row.at.clone()];
    }
    let mut runs: Vec<Range<usize>> = Vec::new();
    let mut is_joined = false;
    for at in &row.sentences {
        let own = own
            .iter()
            .filter(|own| own.spot.from < at.end && at.start < own.spot.until);
        let own: Vec<&Told> = own.collect();
        let is_told = is_told(text, at, &own);
        match runs.last_mut() {
            _ if is_told => {}
            Some(last) if is_joined => last.end = at.end,
            _ => runs.push(at.clone()),
        }
        is_joined = !is_told;
    }
    runs.retain(|at| count(&text[at.clone()]) >= FEWEST);
    runs
}

impl Lore {
    pub fn unsorted(&self, found: &[Found]) -> Vec<Spot> {
        let told = told_in(found);
        let mut open = Vec::new();
        for (source, own) in self.sources.iter().enumerate() {
            for row in rows(&own.text).into_iter().filter(|row| !row.is_head) {
                let all = open_in(&row, within(&told, source, &row), &own.text);
                open.extend(all.into_iter().map(|at| Spot {
                    source,
                    from: at.start,
                    until: at.end,
                }));
            }
        }
        open
    }
}

fn window(text: &str, spot: Spot) -> Range<usize> {
    let mut from = spot.from.saturating_sub(NEAR);
    let mut until = (spot.until + NEAR).min(text.len());
    while !text.is_char_boundary(from) {
        from -= 1;
    }
    while !text.is_char_boundary(until) {
        until += 1;
    }
    let before = text[from..spot.from].rfind(GAP);
    let after = text[spot.until..until].find(GAP);
    before.map_or(from, |at| from + at)..after.map_or(until, |at| spot.until + at)
}

pub fn around(spot: Spot, sources: &[Source]) -> Option<String> {
    let text = &sources.get(spot.source)?.text;
    text.get(spot.from..spot.until)?;
    let near = window(text, spot);
    let (from, until) = (spot.from - near.start, spot.until - near.start);
    let text = &text[near];
    let mut rows = rows(text).into_iter();
    let row = rows.find(|row| row.at.start <= from && until <= row.at.end)?;
    (row.at != (from..until)).then(|| told(&text[row.at]))
}

#[cfg(test)]
mod tests {
    use super::super::found::Fact;
    use super::super::text::spoken;
    use super::*;
    use crate::lore::Sort;

    const TEXT: &str = "Greta mends nets. She sings while the boats come in. She is never \
late. The book should be quiet, with dry humour. She is forty. Ah well.

The harbour is small.";

    fn open(facts: &[(&str, Slot)]) -> Vec<String> {
        let sources = vec![Source {
            name: String::new(),
            text: TEXT.into(),
        }];
        let lore = Lore {
            sources,
            ..Lore::default()
        };
        let mut greta = Found::new(Sort::Person, "Greta");
        for (own, slot) in facts {
            let from = TEXT.find(own).unwrap();
            let spot = Spot {
                source: 0,
                from,
                until: from + own.len(),
            };
            let text = (*own).to_owned();
            greta.add(*slot, "", Fact { text, spot });
        }
        let open = lore.unsorted(&[greta]).into_iter();
        open.map(|spot| spoken(spot, &lore.sources)).collect()
    }

    #[test]
    fn a_sentence_that_led_to_nothing_is_listed() {
        let facts = [("Greta mends nets.", Slot::What), ("forty", Slot::Age)];
        assert_eq!(
            open(&facts),
            [
                "She sings while the boats come in. She is never late. The book should be quiet, \
with dry humour.",
                "The harbour is small."
            ]
        );
        let more = [facts[0], facts[1], ("She is never late.", Slot::What)];
        assert_eq!(
            open(&more),
            [
                "She sings while the boats come in.",
                "The book should be quiet, with dry humour.",
                "The harbour is small."
            ]
        );
    }

    #[test]
    fn a_paragraph_that_led_to_nothing_is_one_line() {
        let all = open(&[("The harbour is small.", Slot::What)]);
        assert_eq!(all.len(), 1);
        assert!(all[0].starts_with("Greta mends") && all[0].ends_with("Ah well."));
    }

    #[test]
    fn a_pronoun_alone_does_not_make_a_sentence_known() {
        let facts = [
            ("Greta mends nets.", Slot::What),
            ("The book should be quiet, with dry humour.", Slot::Pronoun),
        ];
        assert!(open(&facts)[0].contains("dry humour"));
    }

    #[test]
    fn a_sentence_of_which_little_was_taken_is_listed() {
        let text = "Greta is forty, polite, never raises her voice and hates the harbour. \
She mends nets.";
        let spot = Spot {
            source: 0,
            from: 0,
            until: text.find(" She").unwrap(),
        };
        let lore = Lore {
            sources: vec![Source {
                name: String::new(),
                text: text.into(),
            }],
            ..Lore::default()
        };
        let mut greta = Found::new(Sort::Person, "Greta");
        let fact = |text: &str, spot: Spot| Fact {
            text: text.into(),
            spot,
        };
        let nets = Spot {
            source: 0,
            from: spot.until + 1,
            until: text.len(),
        };
        greta.add(Slot::What, "", fact("Mends nets.", nets));
        greta.add(Slot::Age, "", fact("forty", spot));
        assert_eq!(lore.unsorted(std::slice::from_ref(&greta)), [spot]);
        greta.add(
            Slot::Speech,
            "",
            fact("never raises her voice, polite", spot),
        );
        assert_eq!(lore.unsorted(&[greta]), []);
    }

    #[test]
    fn a_sentence_knows_its_paragraph() {
        let sources = [Source {
            name: String::new(),
            text: TEXT.into(),
        }];
        let from = TEXT.find("She is never").unwrap();
        let spot = Spot {
            source: 0,
            from,
            until: from + 18,
        };
        let whole = around(spot, &sources).unwrap();
        assert!(whole.starts_with("Greta mends") && whole.ends_with("Ah well."));
        let from = TEXT.find("The harbour").unwrap();
        let alone = Spot {
            source: 0,
            from,
            until: TEXT.len(),
        };
        assert_eq!(around(alone, &sources), None);
    }
}
