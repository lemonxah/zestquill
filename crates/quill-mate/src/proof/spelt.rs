use super::facts::Basis;
use super::plainly::Word;
use super::scene::Scene;
use super::{Doubt, Sure};
use quill_book::book::Book;
use quill_book::words::plain;
use std::collections::BTreeMap;

const LEAST: usize = 4;
const LONG: usize = 7;
const START: usize = 3;

fn bare(word: &str) -> &str {
    word.strip_suffix("'s").unwrap_or(word)
}

fn distance(one: &[char], two: &[char]) -> usize {
    let mut rows = [Vec::new(), (0..=two.len()).collect::<Vec<usize>>()];
    for (at, letter) in one.iter().enumerate() {
        let mut row = vec![at + 1];
        for (place, other) in two.iter().enumerate() {
            let cost = rows[1][place] + usize::from(letter != other);
            let mut best = cost.min(rows[1][place + 1] + 1).min(row[place] + 1);
            let is_turned =
                at > 0 && place > 0 && *letter == two[place - 1] && one[at - 1] == *other;
            if is_turned {
                best = best.min(rows[0][place - 1] + 1);
            }
            row.push(best);
        }
        rows = [std::mem::take(&mut rows[1]), row];
    }
    rows[1].last().copied().unwrap_or(0)
}

fn is_like(name: &str, word: &str) -> bool {
    let (name, word): (Vec<char>, Vec<char>) = (name.chars().collect(), word.chars().collect());
    let long = name.len().max(word.len());
    let same = name.iter().zip(&word).take_while(|(one, two)| one == two);
    let allowed = match same.count() {
        same if same >= START && long >= LONG => 2,
        _ => 1,
    };
    let is_plural =
        word.len() == name.len() + 1 && word.starts_with(&name) && word.ends_with(&['s']);
    long > LEAST && name.len() >= LEAST && !is_plural && distance(&name, &word) <= allowed
}

fn names(book: &Book) -> Vec<(String, String, Basis)> {
    let mut all = Vec::new();
    for card in &book.stage.cast {
        for name in std::iter::once(&card.name).chain(&card.others) {
            all.push((
                name,
                card.name.clone(),
                Basis::Card(card.name.clone(), None),
            ));
        }
    }
    for note in book.notes.iter().filter(|note| !note.is_over()) {
        all.push((&note.name, note.name.clone(), Basis::Note(note.id)));
    }
    let words = all.into_iter().flat_map(|(name, shown, page)| {
        let own = name.split_whitespace();
        let own = own.filter(|word| word.starts_with(char::is_uppercase));
        let own = own.flat_map(plain);
        own.map(|word| (bare(&word).to_owned(), shown.clone(), page.clone()))
            .collect::<Vec<_>>()
    });
    words.collect()
}

pub fn doubts(scene: &Scene, is_word: &dyn Fn(&str) -> bool) -> Vec<Doubt> {
    let names = names(scene.book);
    let is_known = |word: &str| names.iter().any(|(name, ..)| name == word);
    let is_large = |word: &Word| scene.text[word.at.clone()].starts_with(char::is_uppercase);
    let mut found: BTreeMap<String, (usize, Doubt)> = BTreeMap::new();
    for own in &scene.sentences {
        for word in own.words.iter().filter(|word| is_large(word)) {
            let text = bare(&word.text);
            if let Some((count, _)) = found.get_mut(text) {
                *count += 1;
                continue;
            }
            if is_known(text) || is_word(text) {
                continue;
            }
            let mut like = names.iter().filter(|(name, ..)| is_like(name, text));
            let Some((name, shown, page)) = like.next() else {
                continue;
            };
            if like.any(|(other, ..)| other != name) {
                continue;
            }
            let doubt = Doubt {
                at: word.at.clone(),
                quote: String::new(),
                known: format!("The name is \u{201c}{shown}\u{201d}."),
                compared: shown.clone(),
                why: String::new(),
                page: page.clone(),
                sure: Sure::Likely,
            };
            found.insert(text.to_owned(), (1, doubt));
        }
    }
    let told = |(count, doubt): (usize, Doubt)| Doubt {
        why: match count {
            1 => "The name is spelled in another way.".into(),
            count => format!("The name is spelled in another way, {count} times."),
        },
        ..doubt
    };
    found.into_values().map(told).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use quill_book::notes::{Kind, Note};
    use quill_book::samples::book;

    #[test]
    fn a_name_in_another_spelling_is_seen_once() {
        let mut book = book();
        book.note(Note::new(Kind::Place, "Aldmoor", "A town."));
        book.note(Note::new(Kind::Place, "The Morning Gate", "A gate."));
        let is_word = |word: &str| ["then", "mark", "tobacco", "warning"].contains(&word);
        let found = |text: &str| {
            let scene = Scene::new(&book, text);
            let all = doubts(&scene, &is_word).into_iter();
            all.map(|own| (text[own.at].to_owned(), own.known, own.why))
                .collect::<Vec<_>>()
        };
        let text = "Marra waits. Then Marra\u{2019}s dog barks at Tobyn, far from Aldmore.";
        let own = found(text);
        let words: Vec<&str> = own.iter().map(|own| own.0.as_str()).collect();
        assert_eq!(words, ["Aldmore", "Marra", "Tobyn"]);
        assert_eq!(own[1].1, "The name is \u{201c}Mara\u{201d}.");
        assert!(own[1].2.ends_with("2 times."));
        for text in [
            "Mara and Tobin wait in Aldmoor.",
            "Mark came. Warning! Tobacco.",
            "Jeb came with the Tobins.",
            "He saw the tobyn.",
        ] {
            assert_eq!(found(text), [], "{text}");
        }
    }
}
