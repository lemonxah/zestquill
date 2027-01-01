use super::check;
use super::cues;
use super::found::{Fact, Found};
use super::gather::Gathered;
use super::names::{bare, is_subject};
use super::sort::{Slot, Sort};
use super::text::{Part, Row, Source, Spot, rows, sentences, spoken, told};
use quill_book::words::{count, has_words, plain};
use std::collections::HashMap;
use std::ops::Range;

const EARLY: usize = 3;
const MOST: usize = 3;
const LONG: usize = 60;
const WHOLE: usize = 12;
const TOLD: usize = 7;
const WISHES: [&str; 9] = [
    "would be nice",
    "would be good",
    "you could",
    "we could",
    "i could",
    "wäre schön",
    "wir könnten",
    "du könntest",
    "sou lekker",
];
const WANTED: [&str; 8] = [
    "would like",
    "i want",
    "should",
    "ich möchte",
    "sollte",
    "ek wil",
    "sou graag",
    "behoort",
];
const UNDECIDED: [&str; 10] = [
    "i do not know",
    "we do not know",
    "i don't know",
    "we don't know",
    "i am not sure",
    "we are not sure",
    "not decided",
    "ich weiß nicht",
    "ich weiß noch nicht",
    "ek weet nie",
];
const TONES: [&str; 13] = [
    "book should be",
    "book should feel",
    "book should sound",
    "book should read",
    "story should be",
    "story should feel",
    "story should sound",
    "story should read",
    "whole should be",
    "whole should feel",
    "buch soll",
    "geschichte soll",
    "boek moet",
];
const MADE: [&str; 6] = ["told", "written", "about", "set", "erzählt", "vertel"];
const OURS: [&str; 10] = [
    "i", "we", "my", "our", "ich", "wir", "mein", "ek", "ons", "my",
];

fn has(words: &[String], known: &[&str]) -> bool {
    known.iter().any(|own| has_words(words, &plain(own)))
}

fn is_wish(text: &str) -> bool {
    let words = plain(text);
    let is_wanted = || has(&words, &WANTED) && cues::is_about_book(text);
    words.len() <= LONG && (cues::is_maybe(text) || has(&words, &WISHES) || is_wanted())
}

fn is_tone(text: &str) -> bool {
    let words = plain(text);
    has(&words, &TONES) && !has(&words, &MADE)
}

fn is_undecided(text: &str) -> bool {
    count(text) >= TOLD && has(&plain(text), &UNDECIDED)
}

fn kind(text: &str) -> Option<Sort> {
    if is_undecided(text) {
        Some(Sort::Promise)
    } else {
        is_wish(text).then_some(Sort::Thought)
    }
}

fn split(spot: Spot, text: &str) -> Vec<Spot> {
    let all = sentences(text, &(spot.from..spot.until)).into_iter();
    let all = all.map(|at| Spot {
        from: at.start,
        until: at.end,
        ..spot
    });
    all.collect()
}

fn premise(row: &Row, text: &str) -> Option<Vec<Range<usize>>> {
    let names_genre = |own: &str| cues::is_about_book(own) && !check::genres(own).is_empty();
    let all = &row.sentences;
    let first = all.iter().position(|at| names_genre(&text[at.clone()]))?;
    let is_long = count(&text[all[first].clone()]) >= WHOLE;
    let fits = |own: &str| !own.ends_with('?') && !has(&plain(own), &OURS);
    let own = all[first + usize::from(!is_long)..].iter();
    let own = own.filter(|at| fits(&text[(*at).clone()])).take(MOST);
    let own: Vec<_> = own.cloned().collect();
    (!own.is_empty()).then_some(own)
}

impl Gathered {
    fn read_premise(&mut self, source: usize, text: &str) {
        let early = rows(text).into_iter().filter(|row| !row.is_head);
        let Some(all) = early.take(EARLY).find_map(|row| premise(&row, text)) else {
            return;
        };
        for at in all {
            let spot = Spot {
                source,
                from: at.start,
                until: at.end,
            };
            let text = told(&text[at]);
            self.single(Sort::Idea, Fact { text, spot });
        }
    }

    fn find_genre(&mut self, sources: &[Source]) {
        for (source, own) in sources.iter().enumerate() {
            let rows = rows(&own.text).into_iter().filter(|row| !row.is_head);
            let mut all = rows.flat_map(|row| row.sentences);
            let spot = |at: &Range<usize>| Spot {
                source,
                from: at.start,
                until: at.end,
            };
            if let Some(at) = all.find(|at| cues::says_genre(&own.text[at.clone()])) {
                let text = check::genres(&own.text[at.clone()]).join(", ");
                let spot = spot(&at);
                self.single(Sort::Genre, Fact { text, spot });
                return;
            }
        }
    }

    fn subjects(&self, parts: &[Part], sources: &[Source]) -> Vec<(u32, Fact)> {
        let points = self.points();
        let mut names: HashMap<String, Vec<(usize, &Found)>> = HashMap::new();
        for found in &self.found {
            for name in found.names().map(|name| bare(name)) {
                if let Some(first) = name.first() {
                    let own = names.entry(first.clone()).or_default();
                    own.push((name.len(), found));
                }
            }
        }
        let is_open = |found: &Found| found.sort != Sort::Person && found.fields.is_empty();
        let mut facts: Vec<(u32, Fact)> = Vec::new();
        for part in parts {
            let rows = part.rows.iter().filter(|row| !row.is_head);
            for at in rows.flat_map(|row| &row.sentences) {
                let spot = Spot {
                    source: part.source,
                    from: at.start,
                    until: at.end,
                };
                let text = spoken(spot, sources);
                let known = bare(&text).into_iter().next();
                let known = known.and_then(|first| names.get(&first));
                let own = known.into_iter().flatten();
                let own = own.filter(|(_, found)| is_subject(found, &text));
                let own = own.max_by_key(|(length, _)| *length);
                let own = own.filter(|(_, found)| is_open(found) && !points.contains(&spot));
                let Some(id) = own.map(|(_, found)| found.id) else {
                    continue;
                };
                if !facts.iter().any(|(known, _)| *known == id) {
                    facts.push((id, Fact { text, spot }));
                }
            }
        }
        facts
    }

    pub fn read_subjects(&mut self, parts: &[Part], sources: &[Source]) {
        for (id, fact) in self.subjects(parts, sources) {
            self.add(id, Slot::What, "", fact);
        }
    }

    fn read_remark(&mut self, spot: Spot, sources: &[Source]) {
        let all = split(spot, &sources[spot.source].text);
        let own = all.iter().map(|spot| (*spot, spoken(*spot, sources)));
        let tones: Vec<(Spot, String)> = own.filter(|(_, text)| is_tone(text)).collect();
        if !tones.is_empty() {
            for (spot, text) in tones {
                self.single(Sort::Tone, Fact { text, spot });
            }
            return;
        }
        let is_short = count(&spoken(spot, sources)) <= LONG;
        for spot in if is_short { vec![spot] } else { all } {
            let text = spoken(spot, sources);
            if let Some(sort) = kind(&text) {
                self.story(sort, "", vec![(spot, text)]);
            }
        }
    }

    pub fn read_remarks(&mut self, open: &[Spot], sources: &[Source]) {
        for spot in open {
            self.read_remark(*spot, sources);
        }
        if !self.found.iter().any(|found| found.sort == Sort::Genre) {
            self.find_genre(sources);
        }
        let has_premise = self.found.iter().any(|found| found.sort == Sort::Idea);
        if let Some(first) = sources.first().filter(|_| !has_premise) {
            self.read_premise(0, &first.text);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wish_for_the_book_is_known() {
        assert!(is_wish("And maybe every chapter begins with a knot."));
        assert!(is_wish("It would be nice to see the harbour from above."));
        assert!(is_wish("I want that nobody in this story shouts."));
        assert!(!is_wish("I want that nobody shouts."));
        assert!(!is_wish("The harbour is small."));
        assert!(!is_wish("Nobody knows whether Greta may be there."));
    }

    #[test]
    fn a_remark_of_the_author_is_sorted_by_its_words() {
        let text = "I do not know who ties the knots. Emil says nobody.";
        assert_eq!(kind(text), Some(Sort::Promise));
        assert_eq!(kind("I do not know yet."), None);
        assert_eq!(kind("The monks do not know who ties the knots."), None);
        assert!(is_tone("The book should be quiet, with dry humour."));
        assert!(!is_tone("The book should be told by the dog."));
        assert_eq!(
            kind("The book should be told by the dog."),
            Some(Sort::Thought)
        );
    }

    #[test]
    fn a_remark_inside_a_paragraph_is_found() {
        let text = "Greta mends nets. She is forty. The book should be quiet, with dry humour.";
        let source = Source {
            name: String::new(),
            text: text.into(),
        };
        let from = text.find("The book").unwrap();
        let open = Spot {
            source: 0,
            from,
            until: text.len(),
        };
        let mut all = Gathered::default();
        all.read_remarks(&[open], &[source]);
        assert_eq!(all.found[0].sort, Sort::Tone);
        assert_eq!(all.found[0].fields[0].facts[0].spot, open);
    }

    #[test]
    fn the_idea_at_the_start_is_the_premise() {
        let text = "Here it is.\n\nIt is a detective story for children. Somebody steals nets. I like that. Each net comes back mended.\n\nGreta is forty.";
        let mut all = Gathered::default();
        all.read_remarks(
            &[],
            &[Source {
                name: String::new(),
                text: text.into(),
            }],
        );
        let [genre, one] = &all.found[..] else {
            panic!("{:?}", all.found);
        };
        assert_eq!((genre.sort, one.sort), (Sort::Genre, Sort::Idea));
        let texts = one.fields[0].facts.iter().map(|fact| fact.text.as_str());
        let texts: Vec<&str> = texts.collect();
        assert_eq!(
            texts,
            ["Somebody steals nets.", "Each net comes back mended."]
        );
    }
}
