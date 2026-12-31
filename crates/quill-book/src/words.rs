const PLAIN: [&str; 38] = [
    "the", "a", "and", "to", "it", "it's", "you", "your", "i", "i'm", "with", "on", "at", "for",
    "that", "this", "we", "but", "are", "his", "her", "she", "he", "they", "from", "be", "has",
    "have", "than", "who", "what", "not", "there", "their", "by", "all", "out", "too",
];
const TITLES: [&str; 6] = ["Mr.", "Mrs.", "Ms.", "Dr.", "St.", "Prof."];
const ENDS: [char; 4] = ['.', '!', '?', '\u{2026}'];
const CLOSERS: [char; 8] = [
    '"', '\'', '\u{201d}', '\u{2019}', '\u{bb}', '\u{300d}', '*', ')',
];
const KEY: usize = 4;
const ALIKE: usize = 4;

pub fn short(text: &str, longest: usize) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    let text = words.join(" ");
    if text.chars().count() <= longest {
        return text;
    }
    let part: String = text.chars().take(longest.saturating_sub(1)).collect();
    let end = part.rfind(' ').unwrap_or(part.len());
    format!("{}\u{2026}", &part[..end])
}

pub fn cut(text: &str, longest: usize) -> String {
    text.chars().take(longest).collect()
}

fn is_inside(letter: char) -> bool {
    letter.is_alphanumeric() || letter == '\''
}

pub fn plain(text: &str) -> Vec<String> {
    text.replace('\u{2019}', "'")
        .to_lowercase()
        .split(|letter| !is_inside(letter))
        .map(|word| word.trim_matches('\'').to_owned())
        .filter(|word| !word.is_empty())
        .collect()
}

pub fn count(text: &str) -> usize {
    text.split_whitespace()
        .filter(|word| word.contains(char::is_alphanumeric))
        .count()
}

pub fn root(word: &str) -> &str {
    let word = word.strip_suffix("'s").unwrap_or(word);
    let ends = ["ing", "ied", "ies", "ed", "es", "s", "e"].into_iter();
    let mut roots = ends.filter_map(|end| word.strip_suffix(end));
    let root = roots.find(|root| root.len() + 1 >= KEY).unwrap_or(word);
    let last = root.chars().last();
    match last.and_then(|last| root.strip_suffix(last)) {
        Some(rest) if rest.len() >= KEY - 1 && rest.chars().last() == last => rest,
        _ => root,
    }
}

pub fn is_alike(one: &str, two: &str) -> bool {
    let (one, two) = (plain(one), plain(two));
    let common = one.iter().filter(|word| two.contains(word)).count();
    let most = one.len().max(two.len());
    one.len().min(two.len()) >= ALIKE && common * 10 >= most * 8
}

pub fn has_phrase(text: &str, phrase: &str) -> bool {
    let (text, phrase) = (plain(text), plain(phrase));
    has_words(&text, &phrase)
}

pub fn has_words(text: &[String], phrase: &[String]) -> bool {
    !phrase.is_empty() && text.windows(phrase.len()).any(|part| part == phrase)
}

pub fn is_english(text: &str) -> bool {
    let words = plain(text);
    let known = words.iter().filter(|word| PLAIN.contains(&word.as_str()));
    let is_strange = text.chars().any(|letter| {
        letter.is_alphabetic() && letter > '\u{24f}' && !matches!(letter, '\u{2c6}'..='\u{2dc}')
    });
    !is_strange && (words.len() < 8 || known.count() * 12 >= words.len())
}

pub fn is_ended(text: &str) -> bool {
    let text = text.trim_end();
    let bare = text.strip_suffix('\u{201c}').unwrap_or(text);
    bare.is_empty() || bare.trim_end_matches(CLOSERS).ends_with(ENDS)
}

pub fn closers(open: char) -> &'static [char] {
    match open {
        '\u{201c}' => &['\u{201d}'],
        '\u{201e}' => &['\u{201c}', '\u{201d}'],
        '\u{ab}' => &['\u{bb}'],
        '\u{300c}' => &['\u{300d}'],
        '"' => &['"'],
        _ => &[],
    }
}

pub fn sentences(text: &str) -> Vec<String> {
    let mut all = Vec::new();
    let mut part = String::new();
    let mut closes: &[char] = &[];
    let mut letters = text.trim().chars().peekable();
    while let Some(letter) = letters.next() {
        part.push(letter);
        if letter == '\n' || closes.contains(&letter) {
            closes = &[];
        } else if closes.is_empty() {
            closes = if letter == '*' {
                &['*']
            } else {
                closers(letter)
            };
        }
        let is_last = letters.peek().is_none_or(|next| next.is_whitespace());
        let is_title = TITLES.iter().any(|title| part.ends_with(title));
        let is_end = closes.is_empty() && is_last && !is_title && is_ended(&part);
        if letter == '\n' || is_end {
            all.push(part.trim().to_owned());
            part.clear();
        }
    }
    all.push(part.trim().to_owned());
    all.retain(|part| !part.is_empty());
    all
}

pub fn lines(text: &str) -> Vec<Vec<String>> {
    text.trim().lines().map(sentences).collect()
}

pub fn joined(lines: &[Vec<String>]) -> String {
    let mut text = String::new();
    for line in lines {
        let line = line.join(" ");
        if !(line.is_empty() && (text.is_empty() || text.ends_with("\n\n"))) {
            text.push_str(&line);
            text.push('\n');
        }
    }
    text.trim().to_owned()
}

pub fn told(text: &str) -> String {
    let mut told = String::new();
    let mut closes: &[char] = &[];
    for letter in text.chars() {
        match closes {
            [_, ..] if closes.contains(&letter) || letter == '\n' => {
                closes = &[];
                told.push('"');
                if letter == '\n' {
                    told.push('\n');
                }
            }
            [_, ..] => {}
            [] if !closers(letter).is_empty() => {
                closes = closers(letter);
                told.push('"');
            }
            [] => told.push(letter),
        }
    }
    told
}

pub fn acted(text: &str) -> String {
    let mut parts = text.split('*');
    let mut acted = String::new();
    while let (Some(_), Some(part)) = (parts.next(), parts.next()) {
        acted.push_str(part.trim());
        acted.push('\n');
    }
    acted
}

pub fn capital(text: &str) -> String {
    let mut letters = text.chars();
    let first = letters
        .next()
        .map(|letter| letter.to_uppercase().to_string());
    first.unwrap_or_default() + letters.as_str()
}

pub fn listed(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [one] => (*one).to_owned(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_is_cut_into_sentences() {
        let text = "He stops. \"Who are you?\" Mr. Odo waits\u{2026} and then\nA line";
        let wanted = [
            "He stops.",
            "\"Who are you?\"",
            "Mr. Odo waits\u{2026}",
            "and then",
            "A line",
        ];
        assert_eq!(sentences(text), wanted);
        assert_eq!(sentences("It costs 3.50 now."), ["It costs 3.50 now."]);
        let text = "\"Go. Now!\" Jem waits. *Turns. Looks.* \"What";
        assert_eq!(
            sentences(text),
            ["\"Go. Now!\"", "Jem waits.", "*Turns. Looks.*", "\"What"]
        );
        assert_eq!(joined(&lines("One. Two.\n\nThree.")), "One. Two.\n\nThree.");
        assert_eq!(
            joined(&[vec!["One.".into()], vec![], vec![], vec!["Two.".into()]]),
            "One.\n\nTwo."
        );
        assert!(is_ended("\u{201e}Go!\u{201d}") && is_ended("*waits.*") && is_ended(""));
        assert!(!is_ended("Jem opens the door and"));
    }

    #[test]
    fn speech_is_taken_out_of_the_telling() {
        let text = "\"I go,\" says Mara. \u{201c}You stay.\u{201d} She waits.\n\"Open";
        assert_eq!(told(text), "\"\" says Mara. \"\" She waits.\n\"");
        assert_eq!(told("\u{ab}Oui\u{bb} he says"), "\"\" he says");
        assert_eq!(told("\u{201e}Ja\u{201c}, sagt er"), "\"\", sagt er");
        assert_eq!(
            acted("*opens the door* Who? *waits*"),
            "opens the door\nwaits\n"
        );
        assert_eq!(acted("no stars"), "");
    }

    #[test]
    fn a_word_is_known_in_its_other_forms() {
        for (one, two) in [
            ("opens", "opened"),
            ("opening", "open"),
            ("steps", "stepped"),
            ("closes", "closed"),
            ("nods", "nodded"),
        ] {
            assert_eq!(root(one), root(two), "{one} {two}");
        }
        assert_ne!(root("opens"), root("closes"));
    }

    #[test]
    fn a_phrase_is_found_as_whole_words() {
        assert!(has_phrase("Well, I'm Lena.", "i'm lena"));
        assert!(!has_phrase("I open the box", "ox"));
        assert!(!has_phrase("hello", ""));
    }

    #[test]
    fn nearly_the_same_sentence_is_alike() {
        assert!(is_alike("The door opens slowly.", "the door opens, slowly"));
        assert!(!is_alike(
            "The door opens slowly.",
            "The door closes quickly now."
        ));
        assert!(!is_alike("Go on.", "Go on."));
    }

    #[test]
    fn other_languages_are_noticed() {
        assert!(is_english(
            "The door opens and you see a goose on the table."
        ));
        assert!(is_english("Run!"));
        let other = "Die deur gaan oop en jy sien \u{2019}n gans wat rustig daar sit.";
        assert!(!is_english(other));
        assert!(!is_english("\u{95e8}\u{5f00}\u{4e86}"));
    }

    #[test]
    fn long_texts_are_shortened_at_a_word() {
        assert_eq!(short("one  two\nthree", 40), "one two three");
        assert_eq!(short("one two three", 9), "one two\u{2026}");
        assert_eq!(short(&"x".repeat(50), 10).chars().count(), 10);
        assert_eq!(cut("one\ntwo", 5), "one\nt");
        assert_eq!(capital("\u{e9}lan"), "\u{c9}lan");
        assert_eq!(listed(&["A", "B", "C"]), "A, B and C");
    }
}
