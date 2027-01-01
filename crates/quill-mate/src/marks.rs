use super::moves::SAYS;
use super::said::quotes;
use super::style::Form;
use quill_book::book::{Book, By};
use quill_book::words::{closers, count, is_ended, joined, lines, plain, sentences};

const ENDS: [char; 6] = ['.', ',', '!', '?', '\u{2026}', '\u{2014}'];
const LATEST: usize = 40;
const LEAST: usize = 50;
const TAG: usize = 8;
const ROUNDS: usize = 3;
const WAITS: [&str; 9] = [
    "wait",
    "waits",
    "waited",
    "waiting",
    "answer",
    "response",
    "reply",
    "expectantly",
    "reaction",
];

const SPEAKS: [&str; 12] = [
    "i", "i'm", "i'll", "you", "your", "we", "we'll", "us", "our", "my", "me", "let's",
];

fn is_double(letter: char) -> bool {
    !closers(letter).is_empty()
}

fn is_single(letter: char) -> bool {
    matches!(letter, '\'' | '\u{2018}' | '\u{2019}')
}

fn has_doubles(book: &Book) -> bool {
    let own = book
        .pieces
        .iter()
        .rev()
        .filter(|piece| piece.by == By::Writer);
    let own: Vec<&str> = own.take(LATEST).map(|piece| piece.text.as_str()).collect();
    let has = |sort: fn(char) -> bool| own.iter().any(|text| text.contains(sort));
    let speaks_singly = own.iter().any(|text| doubled_line(text) != **text);
    has(is_double) || !speaks_singly
}

fn doubled_line(line: &str) -> String {
    let letters: Vec<char> = line.chars().collect();
    let mut made = letters.clone();
    let mut closes: &[char] = &[];
    let mut at = 0;
    while let Some(letter) = letters.get(at).copied() {
        if closes.contains(&letter) {
            closes = &[];
        } else if closes.is_empty() && is_double(letter) {
            closes = closers(letter);
        } else if closes.is_empty() && is_single(letter) {
            let is_open = at == 0 || letters[at - 1].is_whitespace();
            let next = letters.get(at + 1);
            let is_word = next.is_some_and(|next| next.is_alphanumeric());
            let end = (at + 2..letters.len()).find(|end| {
                let is_last = letters.get(end + 1).is_none_or(|next| next.is_whitespace());
                is_single(letters[*end]) && ENDS.contains(&letters[end - 1]) && is_last
            });
            if let Some(end) = end.filter(|_| is_open && is_word) {
                (made[at], made[end]) = ('"', '"');
                at = end;
            }
        }
        at += 1;
    }
    made.into_iter().collect()
}

fn together(text: &str) -> String {
    let found = quotes(text);
    let mut text = text.to_owned();
    for pair in found.windows(2).rev() {
        let (end, start) = (pair[0].place.end, pair[1].place.start);
        let Some(between) = text.get(end..start) else {
            continue;
        };
        let is_near = !between.is_empty() && between.chars().all(|letter| letter == ' ');
        let close = text[..end].chars().next_back().map_or(0, char::len_utf8);
        let open = text[start..].chars().next().map_or(0, char::len_utf8);
        if is_near {
            text.replace_range(end - close..start + open, " ");
        }
    }
    text
}

pub fn even(text: &str, book: &Book, form: Form) -> String {
    if form == Form::Script {
        return text.to_owned();
    }
    let doubled = has_doubles(book).then(|| {
        let lines: Vec<String> = text.lines().map(doubled_line).collect();
        lines.join("\n")
    });
    together(doubled.as_deref().unwrap_or(text))
}

fn is_whole_speech(text: &str) -> bool {
    let found = quotes(text);
    matches!(&found[..], [one] if one.place == (0..text.len()))
}

pub fn fitting(old: &str, new: &str, book: &Book) -> Option<String> {
    let new = even(new, book, Form::Prose);
    match (quotes(old).is_empty(), quotes(&new).is_empty()) {
        (true, true) | (false, false) => Some(new),
        (true, false) => None,
        (false, true) => {
            let (open, close) = (old.chars().next()?, old.chars().next_back()?);
            let words = plain(&new);
            let is_speech = words.iter().any(|word| SPEAKS.contains(&word.as_str()));
            let is_told = words.iter().any(|word| SAYS.contains(&word.as_str()));
            let is_bare = is_whole_speech(old) && is_speech && !is_told;
            is_bare.then(|| format!("{open}{new}{close}"))
        }
    }
}

fn is_asking(text: &str) -> bool {
    let bare = text.trim_end_matches(|letter: char| {
        matches!(
            letter,
            '"' | '\u{201d}' | '\u{201c}' | '\u{bb}' | '\u{300d}' | '*' | ' '
        )
    });
    bare.ends_with('?')
}

fn without_question(unit: &str) -> Option<String> {
    let start = unit.find(is_double)?;
    let open = unit[start..].chars().next()?;
    let close = unit.chars().next_back()?;
    let inner = unit[start + open.len_utf8()..].strip_suffix(close)?;
    let mut said = sentences(inner);
    while said.last().is_some_and(|last| is_asking(last)) {
        said.pop();
    }
    let lead = unit[..start].trim_end();
    if said.is_empty() {
        return (!lead.is_empty() && is_ended(lead)).then(|| lead.to_owned());
    }
    Some(format!("{}{open}{}{close}", &unit[..start], said.join(" ")))
}

fn take_back(line: &mut Vec<String>) -> bool {
    let Some(last) = line.last().cloned() else {
        return false;
    };
    let words = plain(&last);
    let is_low = last.starts_with(char::is_lowercase) && words.len() <= TAG;
    let before = line.len().checked_sub(2).map(|at| is_asking(&line[at]));
    if is_low && before == Some(true) {
        line.pop();
        return take_back(line);
    }
    let waits =
        !last.contains(is_double) && words.iter().any(|word| WAITS.contains(&word.as_str()));
    if is_asking(&last) {
        line.pop();
        line.extend(without_question(&last));
        true
    } else if waits {
        line.pop();
        true
    } else {
        false
    }
}

pub fn without_handover(text: &str) -> String {
    let mut all = lines(text);
    for _ in 0..ROUNDS {
        while all.last().is_some_and(Vec::is_empty) {
            all.pop();
        }
        if !all.last_mut().is_some_and(take_back) {
            break;
        }
    }
    let left = joined(&all);
    let is_enough = count(&left) >= LEAST && count(&left) * 10 >= count(text) * 6;
    if is_enough { left } else { text.to_owned() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quill_book::samples::book;

    fn evened(before: &str, text: &str) -> String {
        let mut book = book();
        book.add(By::Writer, before, Vec::new());
        even(text, &book, Form::Prose)
    }

    #[test]
    fn speech_gets_the_marks_of_the_book() {
        let text = "'Come in,' says Mara. 'It's late, isn't it?' The dogs' bowls are empty.";
        let wanted = "\"Come in,\" says Mara. \"It's late, isn't it?\" The dogs' bowls are empty.";
        assert_eq!(evened("\"Anyone here?\" Jem asks.", text), wanted);
        assert_eq!(evened("Jem waits.", text), wanted);
        assert_eq!(evened("'Anyone here?' Jem asks.", text), text);
        let inside = "\"He said 'never.' And he went.\"";
        assert_eq!(evened("\"Anyone here?\" Jem asks.", inside), inside);
    }

    #[test]
    fn speech_in_two_halves_is_one() {
        let text = "\"Sit down.\" \"The soup is hot.\" She points. \"There.\"\n\n\"No.\"";
        let wanted = "\"Sit down. The soup is hot.\" She points. \"There.\"\n\n\"No.\"";
        assert_eq!(evened("Jem waits.", text), wanted);
        let text = "\u{201c}Sit down.\u{201d} \u{201c}The soup is hot.\u{201d}";
        assert_eq!(
            evened("Jem waits.", text),
            "\u{201c}Sit down. The soup is hot.\u{201d}"
        );
    }

    #[test]
    fn a_new_sentence_keeps_the_marks_of_the_old_one() {
        let book = book();
        let fit = |old: &str, new: &str| fitting(old, new, &book);
        let spoken = "\"We must be careful.\"";
        for (old, new, wanted) in [
            (
                spoken,
                "We walk on the grass.",
                Some("\"We walk on the grass.\""),
            ),
            (
                spoken,
                "'We walk on the grass.'",
                Some("\"We walk on the grass.\""),
            ),
            (spoken, "Mara whispers that we walk.", None),
            (spoken, "Mara points at the grass.", None),
            ("\"Run,\" she says, pale.", "Run, we go, Mara hissed.", None),
            (
                "She shivers.",
                "She pulls the coat shut.",
                Some("She pulls the coat shut."),
            ),
            ("She shivers.", "\"It is cold.\"", None),
        ] {
            assert_eq!(fit(old, new).as_deref(), wanted, "{new}");
        }
    }

    #[test]
    fn what_hands_over_is_taken_back() {
        let first =
            "Mara puts the kettle on the stove and wipes the flour from her hands. ".repeat(5);
        let first = first.trim();
        for (end, left) in [
            ("\"What do you want?\"", ""),
            ("\"What do you want?\" she asks.", ""),
            (
                "She sits down. \"The ferry goes at four. Do you come?\"",
                " She sits down. \"The ferry goes at four.\"",
            ),
            ("She asks, \"Do you come?\"", ""),
            ("She sits down and waits for an answer.", ""),
            ("\"Do you come?\" She looks at Jem, waiting.", ""),
            ("She sits down.", " She sits down."),
        ] {
            let text = format!("{first} {end}");
            assert_eq!(without_handover(&text), format!("{first}{left}"), "{end}");
        }
        let alone = format!("{first}\n\n\"And you? Where do you go?\"");
        assert_eq!(without_handover(&alone), first);
        let short = "Mara nods. \"Who are you?\"";
        assert_eq!(without_handover(short), short);
    }
}
