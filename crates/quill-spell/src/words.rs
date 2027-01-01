use std::ops::Range;

pub const MARKS: [char; 2] = ['\'', '\u{2019}'];
const BEFORE: [char; 3] = ['\'', '\u{2018}', '\u{2019}'];
const HYPHENS: [char; 3] = ['-', '\u{2010}', '\u{2011}'];
const DASHES: [char; 5] = ['-', '\u{2010}', '\u{2011}', '\u{2013}', '\u{2014}'];
const JOINTS: [char; 5] = ['.', '/', ':', '@', '_'];
const LAST_LATIN: char = '\u{24f}';

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Word<'a> {
    pub text: &'a str,
    pub range: Range<usize>,
    pub has_mark_before: bool,
    pub has_mark_after: bool,
    pub is_broken_off: bool,
}

fn is_letter(letter: char) -> bool {
    letter.is_alphanumeric()
}

fn end_of(text: &str) -> usize {
    let mut letters = text.char_indices().peekable();
    while let Some((at, letter)) = letters.next() {
        if is_letter(letter) {
            continue;
        }
        let is_joint = MARKS.contains(&letter) || HYPHENS.contains(&letter);
        let has_more = letters.peek().is_some_and(|(_, next)| is_letter(*next));
        if !is_joint || !has_more {
            return at;
        }
    }
    text.len()
}

fn is_address(before: &str, after: &str) -> bool {
    let has_joint = |mut letters: Box<dyn Iterator<Item = char> + '_>| {
        letters.next().is_some_and(|own| JOINTS.contains(&own))
            && letters.next().is_some_and(is_letter)
    };
    before.ends_with('@')
        || has_joint(Box::new(before.chars().rev()))
        || has_joint(Box::new(after.chars()))
}

fn is_readable(word: &str) -> bool {
    let is_known = |letter: char| !letter.is_numeric() && letter <= LAST_LATIN;
    word.chars()
        .all(|letter| !is_letter(letter) || is_known(letter))
}

fn is_broken_off(after: &str) -> bool {
    let rest = after.trim_start_matches(DASHES);
    rest.len() < after.len() && !rest.starts_with(is_letter)
}

pub fn words(text: &str) -> Vec<Word<'_>> {
    let mut words = Vec::new();
    let mut from = 0;
    while let Some(start) = text[from..].find(is_letter) {
        let start = from + start;
        let end = start + end_of(&text[start..]);
        from = end;
        let (own, before, after) = (&text[start..end], &text[..start], &text[end..]);
        if is_readable(own) && !is_address(before, after) {
            words.push(Word {
                text: own,
                range: start..end,
                has_mark_before: before.ends_with(BEFORE),
                has_mark_after: after.starts_with(MARKS),
                is_broken_off: is_broken_off(after),
            });
        }
    }
    words
}

pub fn word_at(text: &str, at: usize) -> Option<Range<usize>> {
    let is_here = |range: &Range<usize>| (range.start..=range.end).contains(&at);
    let mut words = words(text).into_iter();
    let word = words.find(|word| is_here(&word.range))?;
    let parts = word.parts().into_iter();
    parts.map(|part| part.range).find(is_here)
}

pub fn root(word: &str) -> &str {
    let own = word.strip_suffix(['s', 'S']);
    own.and_then(|own| own.strip_suffix(MARKS)).unwrap_or(word)
}

impl<'a> Word<'a> {
    pub fn parts(&self) -> Vec<Self> {
        let mut parts = Vec::new();
        let mut from = 0;
        for text in self.text.split(HYPHENS) {
            let start = self.range.start + from;
            from += text.len();
            let is_last = from >= self.text.len();
            parts.push(Self {
                text,
                range: start..start + text.len(),
                has_mark_before: self.has_mark_before && parts.is_empty(),
                has_mark_after: self.has_mark_after && is_last,
                is_broken_off: self.is_broken_off && is_last,
            });
            let hyphen = self.text[from..].chars().next();
            from += hyphen.map_or(0, char::len_utf8);
        }
        parts
    }
}

fn bare(letter: char) -> char {
    match letter {
        '\u{2019}' => '\'',
        '\u{2010}' | '\u{2011}' => '-',
        'à'..='å' => 'a',
        'ç' => 'c',
        'è'..='ë' => 'e',
        'ì'..='ï' => 'i',
        'ñ' => 'n',
        'ò'..='ö' => 'o',
        'ù'..='ü' => 'u',
        'À'..='Å' => 'A',
        'Ç' => 'C',
        'È'..='Ë' => 'E',
        'Ì'..='Ï' => 'I',
        'Ñ' => 'N',
        'Ò'..='Ö' => 'O',
        'Ù'..='Ü' => 'U',
        letter => letter,
    }
}

pub fn plain(text: &str) -> String {
    let mut plain = String::with_capacity(text.len());
    for letter in text.chars() {
        match letter {
            'æ' => plain.push_str("ae"),
            'œ' => plain.push_str("oe"),
            'Æ' => plain.push_str("Ae"),
            'Œ' => plain.push_str("Oe"),
            letter => plain.push(bare(letter)),
        }
    }
    plain
}

pub fn capital(word: &str) -> String {
    let mut letters = word.chars();
    let first = letters.next().into_iter().flat_map(char::to_uppercase);
    first.chain(letters).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(text: &str) -> Vec<&str> {
        words(text).into_iter().map(|word| word.text).collect()
    }

    #[test]
    fn words_keep_their_marks_and_leave_the_quotation_marks() {
        let text = "\u{201c}Don\u{2019}t,\u{201d} said Mara\u{2019}s well-worn \u{2018}friend\u{2019}. 'No!'";
        let own = [
            "Don\u{2019}t",
            "said",
            "Mara\u{2019}s",
            "well-worn",
            "friend",
            "No",
        ];
        assert_eq!(texts(text), own);
        for word in words(text) {
            assert_eq!(&text[word.range.clone()], word.text);
        }
    }

    #[test]
    fn numbers_addresses_and_other_scripts_are_no_words() {
        assert_eq!(texts("The 3rd of 12 at 5pm"), ["The", "of", "at"]);
        assert_eq!(texts("www.example.com or me@example.com, @Jem a/b"), ["or"]);
        assert_eq!(texts("\u{43c}\u{438}\u{440} and \u{4e16}"), ["and"]);
        assert_eq!(texts("One.Two. three"), ["three"]);
        assert!(texts("").is_empty() && texts("\u{2014} \u{2019}").is_empty());
    }

    #[test]
    fn what_stands_beside_a_word_is_known() {
        let all = words("\u{2019}em goin\u{2019} wha\u{2014}\u{201d} one\u{2014}two");
        assert!(all[0].has_mark_before && !all[0].has_mark_after);
        assert!(all[1].has_mark_after && !all[1].is_broken_off);
        assert!(all[2].is_broken_off && !all[3].is_broken_off);
    }

    #[test]
    fn a_word_with_hyphens_has_parts_in_their_places() {
        let text = "a fire-lit\u{2010}hall";
        let own = words(text).remove(1);
        let parts = own.parts();
        let found: Vec<&str> = parts.iter().map(|part| &text[part.range.clone()]).collect();
        assert_eq!(found, ["fire", "lit", "hall"]);
        assert_eq!(plain("caf\u{e9} \u{2019}t\u{2010}\u{e6}"), "cafe 't-ae");
    }

    #[test]
    fn the_word_at_a_place_and_its_root_are_known() {
        let text = "Vael\u{2019}s half-open door";
        let at = |place: usize| word_at(text, place).map(|own| text[own].to_owned());
        assert_eq!(at(2).as_deref(), Some("Vael\u{2019}s"));
        assert_eq!(at(10).as_deref(), Some("half"));
        assert_eq!(at(text.len()).as_deref(), Some("door"));
        assert_eq!(word_at("one , two", 4), None);
        assert_eq!(
            ["Vael\u{2019}s", "Boss", "it's"].map(root),
            ["Vael", "Boss", "it"]
        );
    }
}
