use super::check;
use super::cues;
use super::gather::{Gathered, Page};
use super::heads;
use super::names::{self, persons_in};
use super::sort::{Slot, Sort};
use quill_book::words::plain;

const FEW: usize = 4;
const FAR: usize = 12;

pub struct Seen {
    rows: Vec<usize>,
    named: Vec<Vec<u32>>,
    owners: Vec<Option<u32>>,
}

impl Page<'_> {
    pub fn place(
        &self,
        value: &str,
        hint: usize,
        last: usize,
        known: &[String],
    ) -> Option<(usize, bool)> {
        let sentences: Vec<String> = self.sentences();
        let all = sentences.iter().enumerate();
        let whole = all.filter(|(_, sentence)| check::is_told(value, sentence, known));
        let near = |at: usize| (at != hint, at.abs_diff(last));
        let is_guessed = |at: usize| !check::is_told(value, &sentences[at], &[]);
        let whole = whole.map(|(at, _)| at);
        let whole = whole.min_by_key(|at| (is_guessed(*at), near(*at)));
        if let Some(at) = whole {
            return Some((at, true));
        }
        let shares = sentences.iter().map(|own| check::shared(value, own));
        let (at, (shared, all)) = shares
            .enumerate()
            .max_by_key(|(at, (shared, _))| (*shared, std::cmp::Reverse(near(*at))))?;
        (shared >= 2 && shared * 5 >= all * 3).then_some((at, false))
    }
}

impl Gathered {
    pub fn seen(&self, page: &Page, here: &[u32]) -> Seen {
        let mut seen = Seen {
            rows: Vec::new(),
            named: Vec::new(),
            owners: Vec::new(),
        };
        for (place, row) in page.part.rows.iter().enumerate() {
            let owner = heads::owner(row, page.text);
            seen.owners
                .push(owner.and_then(|own| self.known_as(&own.name)));
            for at in &row.sentences {
                seen.rows.push(place);
                seen.named.push(self.named_in(&page.text[at.clone()], here));
            }
        }
        seen
    }

    fn named_in(&self, sentence: &str, here: &[u32]) -> Vec<u32> {
        let words = plain(sentence);
        let persons = persons_in(sentence, &self.found).into_iter();
        let mut named: Vec<u32> = persons.map(|place| self.found[place].id).collect();
        let others = here.iter().filter_map(|id| self.get(*id));
        let others = others.filter(|found| {
            let is_there = found.names().any(|name| names::stands_in(name, &words));
            found.sort != Sort::Person && is_there
        });
        named.extend(others.map(|found| found.id));
        named
    }

    fn is_person(&self, id: u32) -> bool {
        self.get(id).is_some_and(|found| found.sort == Sort::Person)
    }

    fn before(&self, seen: &Seen, start: usize, at: usize, is_of_person: bool) -> Vec<u32> {
        let far = if is_of_person { FAR } else { FEW };
        let before = seen.named[start..at].iter().rev().take(far);
        let fits = |id: &&u32| !is_of_person || self.is_person(**id);
        let mut before = before.map(|named| named.iter().filter(fits).copied());
        let own = before.find_map(|mut named| {
            let first = named.next()?;
            Some(std::iter::once(first).chain(named).collect())
        });
        own.unwrap_or_default()
    }

    pub fn whose(&self, page: &Page, seen: &Seen, at: usize, id: u32, slot: Slot) -> Option<u32> {
        let (own, row) = (&seen.named[at], seen.rows[at]);
        let owner = seen.owners[row];
        if own.contains(&id) || owner == Some(id) {
            return Some(id);
        }
        let sentences = page.sentences();
        let from = |row: usize| seen.rows.iter().position(|own| *own == row).unwrap_or(0);
        let mut start = from(row);
        let is_open = cues::begins_with_pronoun(&sentences[start]);
        if row > 0 && !page.part.rows[row - 1].is_head && is_open {
            start = from(row - 1);
        }
        let is_of_person = cues::is_of_person(&sentences[at]);
        let before = self.before(seen, start, at, is_of_person);
        let is_told_on = own.is_empty() || slot == Slot::Tie || cues::has_pronoun(&sentences[at]);
        let is_topic = seen.named[start] == [id];
        if (before.contains(&id) || is_topic) && is_told_on {
            return Some(id);
        }
        let near = if own.is_empty() { &before } else { own };
        let only = match near[..] {
            [only] => Some(only),
            [] => owner,
            _ => None,
        };
        only.filter(|only| self.is_person(*only) == (self.is_person(id) || is_of_person))
    }
}
