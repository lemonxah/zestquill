use super::cues;
use super::gather::{Gathered, Page, number, word};
use super::heads;
use super::sort::Sort;
use super::text::{Part, Row, Source, Spot, told};
use quill_book::words::{capital, has_words, plain};
use serde_json::Value;
use std::collections::BTreeSet;
use std::ops::Range;

const FEWEST: usize = 3;
const MOVES: usize = 2;
const SHORT: usize = 2;
const NEAR: usize = 3;
const QUOTES: [char; 6] = ['"', '\u{201c}', '\u{201d}', '\u{201e}', '\u{ab}', '\u{bb}'];
const SCENES: [&str; 7] = [
    "scene", "scenes", "szene", "szenen", "toneel", "draft", "excerpt",
];
const OPENINGS: [&str; 30] = [
    "how it goes",
    "how the story goes",
    "how the book goes",
    "the story goes",
    "what happens",
    "the plot",
    "synopsis",
    "the story begins",
    "the story starts",
    "the story opens",
    "the book begins",
    "the book starts",
    "the book opens",
    "it begins with",
    "it starts with",
    "it opens with",
    "so geht es",
    "was passiert",
    "was geschieht",
    "die handlung",
    "das buch beginnt",
    "die geschichte beginnt",
    "es beginnt mit",
    "wat gebeur",
    "die storie gaan",
    "die storie begin",
    "die boek begin",
    "dit begin met",
    "the story in short",
    "the story so far",
];
const LEADS: [&str; 46] = [
    "in", "on", "at", "by", "after", "before", "during", "until", "one", "the", "that", "this",
    "a", "an", "for", "two", "three", "four", "five", "six", "seven", "some", "early", "late",
    "next", "am", "im", "nach", "vor", "eines", "einen", "eine", "der", "drei", "zwei", "op", "na",
    "voor", "een", "die", "twee", "drie", "daardie", "towards", "near", "only",
];
const TIMES: [&str; 58] = [
    "day",
    "days",
    "morning",
    "noon",
    "afternoon",
    "evening",
    "evenings",
    "night",
    "nights",
    "midnight",
    "dawn",
    "week",
    "weeks",
    "month",
    "months",
    "year",
    "years",
    "hour",
    "hours",
    "end",
    "beginning",
    "middle",
    "monday",
    "tuesday",
    "wednesday",
    "thursday",
    "friday",
    "saturday",
    "sunday",
    "tag",
    "tage",
    "tagen",
    "tages",
    "morgen",
    "abend",
    "abends",
    "nacht",
    "woche",
    "wochen",
    "monate",
    "monaten",
    "jahre",
    "jahren",
    "stunde",
    "stunden",
    "ende",
    "anfang",
    "mitte",
    "dag",
    "dae",
    "oggend",
    "aand",
    "nag",
    "weke",
    "maande",
    "jaar",
    "einde",
    "middel",
];

fn is_opening(text: &str) -> bool {
    let words = plain(text);
    OPENINGS.iter().any(|own| has_words(&words, &plain(own)))
}

fn is_time(sentence: &str) -> bool {
    let words = plain(sentence);
    let mut words = cues::opening(&words).iter().map(String::as_str);
    let is_led = words.next().is_some_and(|word| LEADS.contains(&word));
    is_led && words.take(NEAR).any(|word| TIMES.contains(&word))
}

fn is_move(sentence: &str) -> bool {
    cues::is_step(sentence) || is_time(sentence)
}

fn moves(sentences: &[&str]) -> usize {
    sentences.iter().filter(|own| is_move(own)).count()
}

fn is_over(sentences: &[&str]) -> bool {
    let past = sentences.iter().filter(|own| cues::is_past(own)).count();
    past * 2 >= sentences.len()
}

fn is_scene(row: &Row, text: &str) -> bool {
    let is_own = |head: &String| {
        let words = plain(head);
        words.iter().any(|word| SCENES.contains(&word.as_str()))
    };
    text[row.at.clone()].contains(QUOTES) || row.heads.iter().any(is_own)
}

fn is_told(sentences: &[&str], is_next: bool) -> bool {
    let is_opened = sentences.iter().take(SHORT).any(|own| is_opening(own));
    let moves = moves(sentences);
    let is_moving = (moves >= MOVES || is_next && moves > 0) && !is_over(sentences);
    sentences.len() >= FEWEST && (is_opened || is_moving) || is_next && is_moving
}

fn units(rows: &[&Row]) -> Vec<Range<usize>> {
    let mut units: Vec<Range<usize>> = Vec::new();
    let is_short = |row: &Row| !row.is_head && row.sentences.len() <= SHORT;
    for (place, row) in rows.iter().enumerate() {
        match units.last_mut() {
            Some(last) if is_short(row) && is_short(rows[last.start]) => last.end = place + 1,
            _ => units.push(place..place + 1),
        }
    }
    units
}

fn told_in(rows: &[&Row], text: &str) -> Vec<usize> {
    let units = units(rows);
    let mut told = vec![false; units.len()];
    for (place, unit) in units.iter().enumerate() {
        let own = &rows[unit.clone()];
        let sentences = own.iter().flat_map(|row| &row.sentences);
        let sentences: Vec<&str> = sentences.map(|at| &text[at.clone()]).collect();
        if own.iter().any(|row| row.is_head || is_scene(row, text)) {
            continue;
        }
        let is_head = |place: usize| rows[units[place].start].is_head;
        let is_next = place > 0 && told[place - 1];
        let is_after = place > 1 && told[place - 2] && !is_head(place - 1);
        told[place] = is_told(&sentences, is_next || is_after);
        if told[place] && is_after && !is_next {
            let between = rows[units[place - 1].clone()].iter();
            let mut between = between.copied();
            told[place - 1] = !between.any(|row| is_scene(row, text));
        }
    }
    let own = units.into_iter().zip(told).filter(|(_, is_told)| *is_told);
    own.flat_map(|(unit, _)| unit).collect()
}

pub fn starts(parts: &[Part], sources: &[Source]) -> BTreeSet<(usize, usize)> {
    let mut all = BTreeSet::new();
    for (source, own) in sources.iter().enumerate() {
        let parts = parts.iter().filter(|part| part.source == source);
        let rows: Vec<&Row> = parts.flat_map(|part| &part.rows).collect();
        let told = told_in(&rows, &own.text).into_iter();
        all.extend(told.map(|place| (source, rows[place].at.start)));
    }
    all
}

pub fn is_spent(row: &Row, source: usize, points: &BTreeSet<Spot>) -> bool {
    let is_point = |at: &&Range<usize>| {
        let (from, until) = (at.start, at.end);
        points.contains(&Spot {
            source,
            from,
            until,
        })
    };
    let spent = row.sentences.iter().filter(is_point).count();
    spent * 4 >= row.sentences.len() * 3
}

fn spots(page: &Page, rows: &[Vec<Value>], kind: &str) -> BTreeSet<Spot> {
    let own = rows.iter().filter(|cells| word(cells, 1) == kind);
    let spots = own.filter_map(|cells| {
        let hint = number(cells, 0).wrapping_sub(1);
        let near = hint.min(page.part.sentences().count());
        let (at, _) = page.place(&word(cells, 2), hint, near, &[])?;
        page.part.spot(at + 1)
    });
    let is_told = |spot: &Spot| !page.said(*spot).ends_with('?');
    spots.filter(is_told).collect()
}

fn step(text: &str, spot: Spot) -> String {
    let at = spot.from..spot.until;
    let label = heads::split_label(text, at.clone());
    let rest = label.filter(|(label, _)| is_opening(label));
    capital(&told(&text[rest.map_or(at, |(_, rest)| rest)]))
}

impl Gathered {
    pub fn points(&self) -> BTreeSet<Spot> {
        let own = self.found.iter().filter(|found| found.sort == Sort::Point);
        let fields = own.flat_map(|found| &found.fields);
        let facts = fields.flat_map(|field| &field.facts);
        facts.map(|fact| fact.spot).collect()
    }

    pub fn take_course(&mut self, page: &Page, rows: &[Vec<Value>]) {
        let known = self.points();
        let (steps, states) = (spots(page, rows, "happens"), spots(page, rows, "is"));
        for row in &page.part.rows {
            let all = row.sentences.iter().map(|at| Spot {
                source: page.part.source,
                from: at.start,
                until: at.end,
            });
            let all: Vec<Spot> = all.collect();
            let count = all.iter().filter(|spot| steps.contains(spot)).count();
            if count * 2 < all.len() {
                continue;
            }
            let is_between = |at: usize| {
                let near = [at.wrapping_sub(1), at + 1];
                let is_step = |at: usize| all.get(at).is_some_and(|spot| steps.contains(spot));
                count * 5 >= all.len() * 3 && near.into_iter().all(is_step)
            };
            for (at, spot) in all.iter().enumerate() {
                let is_own = steps.contains(spot) || states.contains(spot) && is_between(at);
                if is_own && !known.contains(spot) {
                    self.story(Sort::Point, "", vec![(*spot, step(page.text, *spot))]);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::text::parts;
    use super::*;

    fn found(text: &str) -> Vec<String> {
        let sources = [Source {
            name: String::new(),
            text: text.into(),
        }];
        let parts = parts(0, text, &|_| true);
        let starts = starts(&parts, &sources);
        let rows = parts.into_iter().flat_map(|part| part.rows);
        let own = rows.filter(|row| starts.contains(&(0, row.at.start)));
        own.map(|row| told(&text[row.at])).collect()
    }

    #[test]
    fn a_paragraph_that_tells_what_happens_is_found() {
        let text = "Greta mends nets. She is forty. She has a dog.\n\nHow it goes: a net is stolen. Greta asks the baker. The baker says nothing.\n\nThe harbour is small. It smells of tar. It is quiet.";
        assert_eq!(found(text).len(), 1);
        assert!(found(text)[0].starts_with("How it goes"));
        let text = "Greta finds a net. On the second day it is gone. Then the baker comes by.\n\nA week later the net hangs in the church.\n\nGreta is forty. She has a dog. She mends nets.";
        assert_eq!(found(text).len(), 2);
    }

    #[test]
    fn steps_on_lines_of_their_own_are_one_course() {
        let text = "Greta finds a net.\n\nThen the baker comes by.\n\nThe next morning it is gone.\n\nThe harbour is small. It is old. It smells of tar.";
        assert_eq!(found(text).len(), 3);
    }

    #[test]
    fn a_course_goes_on_over_a_paragraph_without_a_time() {
        let first = "How it goes: a net is stolen. Greta asks the baker. He says nothing.";
        let middle = "Emil finds the net. He hides it. Greta sees him.";
        let last = "The next morning Emil is gone. Greta waits. She is angry.";
        let text = format!("{first}\n\n{middle}\n\n{last}");
        assert_eq!(found(&text), [first, middle, last]);
        let text = format!("{first}\n\n{middle}");
        assert_eq!(found(&text), [first]);
        let text = format!("{first}\n\n## People\n\n{last}");
        assert_eq!(found(&text), [first]);
    }

    #[test]
    fn a_long_course_goes_on_in_the_next_part() {
        let day =
            "The next day Greta goes to the harbour. She looks at every net. She finds nothing.";
        let text = format!(
            "How it goes: a net is stolen. Greta waits. Emil too.{}",
            format!("\n\n{day}").repeat(60)
        );
        assert!(parts(0, &text, &|_| true).len() > 1);
        assert_eq!(found(&text).len(), 61);
    }

    #[test]
    fn what_was_long_ago_is_no_course() {
        let text =
            "First the old king died. Then his sons were at war. After that the bridge fell.";
        assert!(found(text).is_empty());
        let text =
            "The harbour is small. It smells of tar. The boats are blue. Then come the nets.";
        assert!(found(text).is_empty());
    }

    #[test]
    fn a_written_scene_is_no_course() {
        let text = "On the first evening Greta waits. \"Go home,\" says the baker. Then she goes.";
        assert!(found(text).is_empty());
        let text = "# The scene at the harbour\n\nOn the first evening Greta waits. Then she goes. Nobody sees it.";
        assert!(found(text).is_empty());
    }

    #[test]
    fn an_opening_is_not_part_of_the_step() {
        let text = "How it goes: a net is stolen. Nobody says: it was me.";
        let part = &parts(0, text, &|_| true)[0];
        assert_eq!(step(text, part.spot(1).unwrap()), "A net is stolen.");
        let last = step(text, part.spot(2).unwrap());
        assert_eq!(last, "Nobody says: it was me.");
    }
}
