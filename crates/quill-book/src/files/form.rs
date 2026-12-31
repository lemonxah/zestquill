use serde::Serialize;
use serde::de::DeserializeOwned;
use toml::{Table, Value};

const LINE: &str = "+++";
const NAME: usize = 48;

pub fn table<T: Serialize + Default>(value: &T) -> Table {
    let first = Table::try_from(T::default()).unwrap_or_default();
    let mut table = Table::try_from(value).unwrap_or_default();
    table.retain(|key, value| first.get(key) != Some(value));
    table
}

pub fn page<T: Serialize + Default>(head: &T, body: &str) -> String {
    whole(&table(head), body)
}

pub fn whole(head: &Table, body: &str) -> String {
    let head = toml::to_string_pretty(head).unwrap_or_default();
    format!("{LINE}\n{head}{LINE}\n\n{body}\n")
}

pub fn parts(text: &str) -> (Option<Result<Table, String>>, String) {
    let text = text.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    let Some(rest) = text
        .strip_prefix(LINE)
        .and_then(|rest| rest.strip_prefix('\n'))
    else {
        return (None, text.trim_end_matches('\n').to_owned());
    };
    let end = if rest.starts_with(&format!("{LINE}\n")) {
        Some((0, LINE.len() + 1))
    } else {
        let mark = format!("\n{LINE}\n");
        rest.find(&mark).map(|at| (at + 1, mark.len() - 1))
    };
    let Some((at, long)) = end else {
        return (Some(Err("the head has no end".into())), text);
    };
    let head = rest[..at]
        .parse::<Table>()
        .map_err(|error| error.message().to_owned());
    let body = &rest[at + long..];
    let body = body.strip_prefix('\n').unwrap_or(body);
    let body = body.strip_suffix('\n').unwrap_or(body);
    (Some(head), body.to_owned())
}

pub fn value<T: DeserializeOwned + Default>(table: Table) -> Result<T, String> {
    Value::Table(table)
        .try_into()
        .map_err(|error| error.message().to_owned())
}

pub fn slug(name: &str) -> String {
    let mut slug = String::new();
    for letter in name.to_lowercase().chars() {
        if letter.is_alphanumeric() {
            slug.push(letter);
        } else if !matches!(letter, '\'' | '\u{2019}') && !slug.ends_with('-') {
            slug.push('-');
        }
        if slug.len() >= NAME {
            break;
        }
    }
    slug.trim_matches('-').to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Kind, Note, State};

    #[test]
    fn a_head_holds_only_what_was_set() {
        let mut note = Note::new(Kind::Magic, "Salt", "It binds.\u{201c}");
        note.extra.push(("Limits".into(), "Not in rain".into()));
        note.state = State::Planned;
        let text = page(&note, "Line one.\n\n+++ no end\n\nLast");
        assert!(
            text.starts_with("+++\n") && !text.contains("is_pinned"),
            "{text}"
        );
        let (head, body) = parts(&text);
        let back: Note = value(head.unwrap().unwrap()).unwrap();
        assert_eq!(
            (back, body.as_str()),
            (note, "Line one.\n\n+++ no end\n\nLast")
        );
    }

    #[test]
    fn every_body_comes_back_as_it_was() {
        for body in ["", "\n", "a", "a\n", "\n\na\n\n\n", " a ", "+++\nx\n+++\n"] {
            let (_, back) = parts(&whole(&Table::new(), body));
            assert_eq!(back, body);
        }
        assert_eq!(parts("plain\n\ntext\n"), (None, "plain\n\ntext".into()));
        assert!(matches!(parts("+++\na = 1\n"), (Some(Err(_)), _)));
        assert!(matches!(parts("+++\na = = 1\n+++\n\nx\n"), (Some(Err(_)), body) if body == "x"));
        let (head, body) = parts("+++\r\na = 1\r\n+++\r\n\r\nx\r\ny\r\n");
        assert_eq!((head.unwrap().unwrap().len(), body.as_str()), (1, "x\ny"));
    }

    #[test]
    fn names_become_short_file_names() {
        assert_eq!(slug("The Inn at the Ford"), "the-inn-at-the-ford");
        assert_eq!(slug("  \u{dc}ber/..\\Nacht!  "), "\u{fc}ber-nacht");
        assert_eq!(slug("Mara's lamp"), "maras-lamp");
        assert_eq!(slug("../../etc"), "etc");
        assert!(slug("***").is_empty() && slug(&"x".repeat(900)).len() <= NAME);
    }
}
