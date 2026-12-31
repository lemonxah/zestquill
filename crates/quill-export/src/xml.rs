use crate::book::Run;

pub fn put(out: &mut String, text: &str) {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
}

pub fn safe(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    put(&mut out, text);
    out
}

pub fn runs(out: &mut String, runs: &[Run]) {
    for run in runs {
        let look = run.look;
        let marks = [
            (look.is_small, "<span class=\"small\">", "</span>"),
            (look.is_bold, "<strong>", "</strong>"),
            (look.is_italic, "<em>", "</em>"),
        ];
        for (_, open, _) in marks.iter().filter(|(is_on, ..)| *is_on) {
            out.push_str(open);
        }
        for (at, line) in run.text.split('\n').enumerate() {
            if at != 0 {
                out.push_str("<br/>");
            }
            put(out, line);
        }
        for (_, _, close) in marks.iter().rev().filter(|(is_on, ..)| *is_on) {
            out.push_str(close);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::book::{Look, plain};

    #[test]
    fn looks_nest_and_signs_are_replaced() {
        let look = Look {
            is_italic: true,
            is_bold: true,
            is_small: false,
        };
        let all = [
            plain("a < b & \"c\"\n"),
            Run {
                text: "d>e".into(),
                look,
            },
        ];
        let mut out = String::new();
        runs(&mut out, &all);
        let expected = "a &lt; b &amp; &quot;c&quot;<br/><strong><em>d&gt;e</em></strong>";
        assert_eq!(out, expected);
    }
}
