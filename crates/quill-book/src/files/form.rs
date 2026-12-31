use serde::Serialize;
use serde::de::DeserializeOwned;
use std::collections::BTreeMap;
use toml::{Table, Value};

const LINE: &str = "+++";
const NAME: usize = 48;

pub type Loose = BTreeMap<String, serde_json::Value>;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct More {
    rest: Table,
    strange: Table,
}

impl Eq for More {}

impl More {
    pub fn is_empty(&self) -> bool {
        self.rest.is_empty() && self.strange.is_empty()
    }

    pub fn names(&self) -> Vec<String> {
        self.strange.keys().cloned().collect()
    }

    pub fn join(&self, table: Table, first: &Table) -> Table {
        let mut table = joined(table, &self.rest);
        restore(&mut table, &self.strange, first);
        table
    }
}

pub fn full<T: Serialize>(value: &T) -> Table {
    Table::try_from(value).unwrap_or_default()
}

fn restore(table: &mut Table, strange: &Table, first: &Table) {
    for (key, raw) in strange {
        let first = first.get(key);
        match (table.get_mut(key), raw) {
            (Some(Value::Table(own)), Value::Table(raw)) => {
                let empty = Table::new();
                let first = first.and_then(Value::as_table).unwrap_or(&empty);
                restore(own, raw, first);
            }
            (own, raw) if own.is_none() || own.as_deref() == first => {
                table.insert(key.clone(), raw.clone());
            }
            _ => {}
        }
    }
}

fn left(all: &Table, known: &Table) -> Table {
    let mut more = Table::new();
    for (key, value) in all {
        match (value, known.get(key)) {
            (Value::Table(all), Some(Value::Table(known))) => {
                let inside = left(all, known);
                if !inside.is_empty() {
                    more.insert(key.clone(), Value::Table(inside));
                }
            }
            (_, Some(_)) => {}
            (value, None) => {
                more.insert(key.clone(), value.clone());
            }
        }
    }
    more
}

fn joined(mut table: Table, more: &Table) -> Table {
    for (key, value) in more {
        match (table.get_mut(key), value) {
            (Some(Value::Table(own)), Value::Table(more)) => *own = joined(own.clone(), more),
            (Some(_), _) => {}
            (None, value) => {
                table.insert(key.clone(), value.clone());
            }
        }
    }
    table
}

pub fn table<T: Serialize + Default>(value: &T) -> Table {
    let first = Table::try_from(T::default()).unwrap_or_default();
    let mut table = Table::try_from(value).unwrap_or_default();
    table.retain(|key, value| first.get(key) != Some(value));
    table
}

pub fn page<T: Serialize + Default>(head: &T, more: &More, body: &str) -> String {
    whole(&more.join(table(head), &Table::new()), body)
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

fn split(table: &Table, is_good: &dyn Fn(Table) -> bool) -> (Table, Table) {
    let (mut good, mut strange) = (Table::new(), Table::new());
    for (key, own) in table {
        let single = |own: &Value| Table::from_iter([(key.clone(), own.clone())]);
        if is_good(single(own)) {
            good.insert(key.clone(), own.clone());
        } else if let Value::Table(inside) = own {
            let inner = |own: Table| is_good(single(&Value::Table(own)));
            let (known, rest) = split(inside, &inner);
            good.insert(key.clone(), Value::Table(known));
            strange.insert(key.clone(), Value::Table(rest));
        } else {
            strange.insert(key.clone(), own.clone());
        }
    }
    (good, strange)
}

pub fn loosely<T>(all: &Table) -> Result<(T, More), String>
where
    T: Serialize + DeserializeOwned + Default,
{
    let (known, good, strange) = match value::<T>(all.clone()) {
        Ok(known) => (known, all.clone(), Table::new()),
        Err(error) => {
            let is_good = |table: Table| value::<T>(table).is_ok();
            let (good, strange) = split(all, &is_good);
            if good.is_empty() {
                return Err(error);
            }
            (value(good.clone())?, good, strange)
        }
    };
    let rest = left(&good, &full(&known));
    Ok((known, More { rest, strange }))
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
        let text = page(&note, &More::default(), "Line one.\n\n+++ no end\n\nLast");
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
    fn what_is_not_known_stays_and_what_is_known_wins() {
        let text = "name = \"Salt\"\nkind = \"spice\"\nis_pinned = false\nheat = 3\nknows = 7";
        let all: Table = text.parse().unwrap();
        let (mut note, more) = loosely::<Note>(&all).unwrap();
        assert_eq!((note.name.as_str(), note.kind), ("Salt", Kind::default()));
        assert_eq!(more.names(), ["kind", "knows"]);
        let none = Table::new();
        let now = more.join(table(&note), &none);
        for key in ["name", "kind", "heat", "knows"] {
            assert_eq!(now[key], all[key]);
        }
        note.is_pinned = true;
        note.kind = Kind::Magic;
        let now = more.join(table(&note), &none);
        assert_eq!(now["is_pinned"], Value::Boolean(true));
        assert_eq!(now["kind"], Value::from("magic"));
        assert_eq!((&now["heat"], &now["knows"]), (&all["heat"], &all["knows"]));
        assert!(loosely::<Note>(&"knows = 7".parse().unwrap()).is_err());
        let (_, more) = loosely::<Note>(&full(&note)).unwrap();
        assert!(more.is_empty());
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
