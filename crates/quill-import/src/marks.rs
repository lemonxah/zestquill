use crate::letters::spelled;

#[derive(Debug, PartialEq, Eq)]
pub enum Mark<'a> {
    Open {
        name: &'a str,
        rest: &'a str,
        is_empty: bool,
    },
    Close(&'a str),
    Text(String),
}

pub struct Marks<'a> {
    text: &'a str,
}

pub fn value(rest: &str, wanted: &str) -> Option<String> {
    let mut rest = rest;
    loop {
        let (name, after) = rest.split_once('=')?;
        let after = after.trim_start();
        let sign = after.chars().next()?;
        let (value, next) = if matches!(sign, '"' | '\'') {
            after[1..].split_once(sign)?
        } else {
            after.split_once(char::is_whitespace).unwrap_or((after, ""))
        };
        let name = name.split_whitespace().last().unwrap_or_default();
        if name.eq_ignore_ascii_case(wanted) {
            return Some(spelled(value));
        }
        rest = next;
    }
}

fn end_of_tag(text: &str) -> Option<usize> {
    let mut quote = None;
    for (at, letter) in text.char_indices() {
        match (quote, letter) {
            (None, '>') => return Some(at),
            (None, '"' | '\'') => quote = Some(letter),
            (Some(open), letter) if open == letter => quote = None,
            _ => {}
        }
    }
    text.find('>')
}

impl<'a> Marks<'a> {
    pub fn new(text: &'a str) -> Self {
        Self { text }
    }

    pub fn leave(&mut self, name: &str) {
        let is_end = |at: usize| {
            let own = self.text.get(at + 2..at + 2 + name.len());
            own.is_some_and(|own| own.eq_ignore_ascii_case(name))
        };
        let mut ends = self.text.match_indices("</").map(|(at, _)| at);
        let end = ends.find(|at| is_end(*at));
        self.text = end.map_or("", |end| &self.text[end..]);
    }

    fn after(&mut self, from: usize, sign: &str) -> &'a str {
        let rest = self.text.get(from..).unwrap_or_default();
        let (inside, next) = rest.split_once(sign).unwrap_or((rest, ""));
        self.text = next;
        inside
    }
}

impl<'a> Iterator for Marks<'a> {
    type Item = Mark<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let text = self.text;
            if text.is_empty() {
                return None;
            }
            if text.starts_with("<!--") {
                self.after(4, "-->");
                continue;
            }
            if text.starts_with("<![CDATA[") {
                return Some(Mark::Text(self.after(9, "]]>").to_owned()));
            }
            if text.starts_with("<!") || text.starts_with("<?") {
                self.after(2, ">");
                continue;
            }
            let is_tag = text.strip_prefix('<').is_some_and(|rest| {
                rest.starts_with(|letter: char| letter.is_alphabetic() || letter == '/')
            });
            if !is_tag {
                let from = usize::from(text.starts_with('<'));
                let end = text[from..].find('<').map_or(text.len(), |end| end + from);
                self.text = &text[end..];
                return Some(Mark::Text(spelled(&text[..end])));
            }
            let inside = match end_of_tag(&text[1..]) {
                Some(end) => {
                    self.text = &text[end + 2..];
                    &text[1..=end]
                }
                None => {
                    self.text = "";
                    continue;
                }
            };
            if let Some(name) = inside.strip_prefix('/') {
                return Some(Mark::Close(name.trim()));
            }
            let is_empty = inside.ends_with('/');
            let inside = inside.trim_end_matches('/');
            let end = inside.find(char::is_whitespace).unwrap_or(inside.len());
            return Some(Mark::Open {
                name: &inside[..end],
                rest: &inside[end..],
                is_empty,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_and_texts_come_in_their_order() {
        let text =
            "<?xml?><w:p a=\"1>2\" b='x'>A &lt; b<w:br/><!-- <no> --></w:p>1 < 2<![CDATA[<c>]]>";
        let marks: Vec<Mark> = Marks::new(text).collect();
        let Mark::Open { name, rest, .. } = marks[0] else {
            panic!();
        };
        assert_eq!((name, value(rest, "a").as_deref()), ("w:p", Some("1>2")));
        assert_eq!(value(rest, "b").as_deref(), Some("x"));
        assert_eq!(value(rest, "c"), None);
        assert_eq!(marks[1], Mark::Text("A < b".into()));
        assert!(matches!(marks[2], Mark::Open { is_empty: true, .. }));
        assert_eq!(marks[3], Mark::Close("w:p"));
        assert_eq!(marks[4], Mark::Text("1 ".into()));
        assert_eq!(marks[6], Mark::Text("<c>".into()));
    }

    #[test]
    fn broken_tags_end_somewhere() {
        for text in [
            "<",
            "<a",
            "<a href=\"",
            "</",
            "<!--",
            "<![CDATA[",
            "<a b=\"c>d",
            "a<",
        ] {
            assert!(Marks::new(text).count() <= 2, "{text}");
        }
        assert_eq!(value("a", "a"), None);
        assert_eq!(
            value(" checked href=x.html", "href").as_deref(),
            Some("x.html")
        );
    }
}
