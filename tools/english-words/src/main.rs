use harper_core::spell::{Dictionary, FstDictionary};
use harper_core::{Dialect, DictWordMetadata};
use std::collections::BTreeMap;

fn signs(own: &DictWordMetadata) -> String {
    let is_in = |dialect| own.dialects.is_dialect_enabled(dialect);
    let place = match (is_in(Dialect::British), is_in(Dialect::American)) {
        (true, true) => "",
        (true, false) => "b",
        (false, true) => "a",
        (false, false) => "o",
    };
    let common = if own.common { "c" } else { "" };
    let rude = if own.swear == Some(true) { "r" } else { "" };
    format!("{place}{common}{rude}")
}

fn main() {
    let known = FstDictionary::curated();
    let mut words = BTreeMap::new();
    for letters in known.words_iter() {
        let word: String = letters.iter().collect();
        let is_whole = word
            .chars()
            .all(|c| c.is_alphabetic() || matches!(c, '-' | '\''));
        if !is_whole || word.chars().count() < 2 {
            continue;
        }
        if let Some(own) = known.get_word_metadata_exact(letters) {
            words.insert(word, signs(own));
        }
    }
    for (word, signs) in words.iter().filter(|(word, _)| !word.contains("'s")) {
        if signs.is_empty() {
            println!("{word}");
        } else {
            println!("{word} {signs}");
        }
    }
}
