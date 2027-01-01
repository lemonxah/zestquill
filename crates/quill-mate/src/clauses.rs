use super::moves::{PAST, Token, is_adverb, tokens};
use super::style::Tense;
use quill_book::book::Book;
use quill_book::words::told;

const WHO: [&str; 5] = ["she", "he", "it", "they", "i"];
const WHOSE: [&str; 5] = ["her", "his", "their", "my", "the"];
const PRESENT: [&str; 6] = ["is", "are", "am", "has", "does", "goes"];
const WAS: [&str; 4] = ["was", "were", "had", "did"];
const BOTH: [&str; 7] = ["put", "let", "hit", "cut", "shut", "read", "lay"];

fn is_past(word: &str) -> bool {
    let is_known = WAS.contains(&word) || PAST.contains(&word) && !BOTH.contains(&word);
    is_known || word.len() > 3 && word.ends_with("ed")
}

fn is_present(word: &str) -> bool {
    let is_other = ["ss", "us", "is", "'s"]
        .iter()
        .any(|end| word.ends_with(end));
    PRESENT.contains(&word) || word.len() > 3 && word.ends_with('s') && !is_other
}

fn verb<'a>(words: &'a [Token], at: usize, book: &Book) -> Option<&'a str> {
    let first = &words[at];
    let bare = first.word.strip_suffix("'s");
    let named = bare.unwrap_or(&first.word).to_owned();
    let named = std::slice::from_ref(&named);
    let is_name = book.stage.cast.iter().any(|card| card.is_named(named));
    let is_whose = is_name && bare.is_some() || WHOSE.contains(&first.word.as_str());
    let skips = match (is_whose, is_name || WHO.contains(&first.word.as_str())) {
        (true, _) if at == 0 => 1,
        (false, true) if at == 0 || first.is_after_stop => 0,
        _ => return None,
    };
    let next = words[at + 1..].iter().skip(skips);
    let next = next.take_while(|token| !token.is_after_stop);
    let mut next = next.map(|token| token.word.as_str());
    next.find(|word| !is_adverb(word))
}

pub fn is_in(text: &str, tense: Tense, book: &Book) -> bool {
    let words = tokens(&told(text));
    let mut verbs = (0..words.len()).filter_map(|at| verb(&words, at, book));
    match tense {
        Tense::Present => !verbs.any(is_past),
        Tense::Past => !verbs.any(is_present),
        Tense::Unknown => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quill_book::samples::book;

    #[test]
    fn the_tense_of_a_sentence_is_heard_in_its_clauses() {
        let book = book();
        for (text, is_now, is_then) in [
            (
                "Mara dipped into her apron, producing a pouch.",
                false,
                true,
            ),
            (
                "She eased the door shut, her pulse in her ears.",
                false,
                true,
            ),
            ("Her voice held firm.", false, true),
            ("Her voice low, Mara urged, \"We go.\"", false, true),
            (
                "Mara's eyes sharpen, her grip on the letter firm.",
                true,
                true,
            ),
            ("From her apron, she produces a tarnished key.", true, false),
            ("Mara slowly turns the worn key.", true, false),
            ("\"She went home and he stayed.\"", true, true),
            ("Mara nods, her jaw clenched.", true, false),
            ("The drops hit her wrist.", true, true),
        ] {
            assert_eq!(is_in(text, Tense::Present, &book), is_now, "{text}");
            assert_eq!(is_in(text, Tense::Past, &book), is_then, "{text}");
            assert!(is_in(text, Tense::Unknown, &book));
        }
    }
}
