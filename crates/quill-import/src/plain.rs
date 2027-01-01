use crate::paper::{Paper, Writer};

const WRAPPED: usize = 60;
const WIDEST: usize = 100;
const BULLETS: [&str; 5] = ["- ", "* ", "+ ", "\u{2022} ", "\u{2013} "];

fn item(line: &str) -> Option<&str> {
    let line = line.trim_start();
    BULLETS.iter().find_map(|bullet| line.strip_prefix(bullet))
}

fn is_numbered(line: &str) -> bool {
    let rest = line.trim_start_matches(|letter: char| letter.is_ascii_digit());
    rest.len() < line.len() && (rest.starts_with(". ") || rest.starts_with(") "))
}

fn is_line(line: &str) -> bool {
    let trimmed = line.trim();
    trimmed.len() >= 3
        && ['-', '=', '*', '_'].iter().any(|sign| {
            trimmed
                .chars()
                .all(|letter| letter == *sign || letter == ' ')
        })
}

fn head(line: &str) -> Option<(u8, &str)> {
    let bare = line.trim_start_matches('#');
    let level = u8::try_from(line.len() - bare.len()).ok()?;
    let is_head = (1..=6).contains(&level) && bare.starts_with([' ', '\t']);
    is_head.then(|| (level, bare.trim().trim_end_matches('#').trim_end()))
}

pub fn read(text: &str) -> Paper {
    let mut writer = Writer::default();
    let mut long = 0;
    let is_wrapped = text.lines().all(|line| line.chars().count() <= WIDEST);
    for line in text.lines() {
        let bare = line.trim();
        if bare.is_empty() || is_line(bare) {
            writer.end();
            long = 0;
            continue;
        }
        if let Some((level, text)) = head(bare) {
            writer.head(level);
            writer.text(text);
            writer.end();
            long = 0;
            continue;
        }
        let item = item(bare);
        if !is_wrapped || long < WRAPPED || item.is_some() || is_numbered(bare) {
            writer.end();
        }
        if item.is_some() {
            writer.item();
        }
        writer.text(item.unwrap_or(bare));
        writer.text(" ");
        long = line.chars().count();
    }
    writer.finish()
}

fn unlinked(text: &str) -> String {
    let mut plain = String::new();
    let mut rest = text;
    while let Some(at) = rest.find('[') {
        let link = rest[at + 1..].split_once("](").and_then(|(name, after)| {
            let end = after.find(')')?;
            (!name.contains('[')).then(|| (name, &after[end + 1..]))
        });
        let is_picture = rest[..at].ends_with('!');
        let before = if is_picture && link.is_some() {
            &rest[..at - 1]
        } else {
            &rest[..at]
        };
        plain.push_str(before);
        match link {
            Some((name, after)) => {
                if !is_picture {
                    plain.push_str(name);
                }
                rest = after;
            }
            None => {
                plain.push('[');
                rest = &rest[at + 1..];
            }
        }
    }
    plain + rest
}

fn is_edge(letter: Option<char>) -> bool {
    letter.is_none_or(|letter| !letter.is_alphanumeric())
}

fn unmarked(text: &str) -> String {
    let text = unlinked(text).replace("**", "").replace("__", "");
    let letters: Vec<char> = text.chars().collect();
    let mut plain = String::new();
    for (at, letter) in letters.iter().enumerate() {
        let before = at.checked_sub(1).and_then(|at| letters.get(at)).copied();
        let next = letters.get(at + 1).copied();
        let is_sign = matches!(letter, '*' | '_' | '`') && before != Some('\\');
        let is_open = is_edge(before) && next.is_some_and(|next| !next.is_whitespace());
        let is_close = is_edge(next) && before.is_some_and(|before| !before.is_whitespace());
        let is_escape = *letter == '\\' && next.is_some_and(|next| next.is_ascii_punctuation());
        if !(is_sign && (is_open || is_close) || is_escape) {
            plain.push(*letter);
        }
    }
    plain
}

fn is_row(line: &str) -> bool {
    line.starts_with('|') && line.len() > 1
}

fn is_rule(line: &str) -> bool {
    let is_sign = |letter: char| matches!(letter, '|' | '-' | ':' | ' ');
    is_row(line) && line.contains('-') && line.chars().all(is_sign)
}

fn without_front(text: &str) -> &str {
    let front = text.strip_prefix("---\n");
    let rest = front.and_then(|text| text.split_once("\n---\n"));
    match rest {
        Some((front, rest)) if front.lines().all(|line| line.contains(':')) => rest,
        _ => text,
    }
}

pub fn marked(text: &str) -> Paper {
    let mut writer = Writer::default();
    let text = without_front(text);
    let mut lines = text.lines().peekable();
    let mut is_table = false;
    while let Some(line) = lines.next() {
        let bare = line.trim().trim_start_matches('>').trim();
        if is_table && !is_row(bare) {
            writer.end_table();
            is_table = false;
        }
        if is_row(bare) {
            if !is_table {
                writer.table();
                is_table = true;
            }
            if is_rule(bare) {
                continue;
            }
            for cell in bare.trim_matches('|').split('|') {
                writer.text(&unmarked(cell));
                writer.cell();
            }
            writer.row();
            continue;
        }
        let under = lines.peek().map_or("", |next| next.trim());
        let is_under = under.len() >= 3 && !bare.is_empty() && item(bare).is_none();
        let level = match under.chars().next() {
            Some('=') if is_under && under.trim_matches('=').is_empty() => Some(1),
            Some('-') if is_under && under.trim_matches('-').is_empty() => Some(2),
            _ => None,
        };
        if bare.is_empty() || is_line(bare) || bare.starts_with("```") {
            writer.end();
        } else if let Some((level, text)) = head(bare).or_else(|| level.map(|level| (level, bare)))
        {
            writer.head(level);
            writer.text(&unmarked(text));
            writer.end();
        } else {
            let item = item(bare);
            if item.is_some() {
                writer.item();
            } else if is_numbered(bare) {
                writer.end();
            }
            writer.text(&unmarked(item.unwrap_or(bare)));
            writer.text(if line.ends_with("  ") { "\n" } else { " " });
        }
    }
    if is_table {
        writer.end_table();
    }
    writer.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_text_keeps_its_paragraphs() {
        let text = "PEOPLE\n\nIlse Marrow draws maps for whoever pays her, and most of the time\nshe is late.\nCorin limps.\n\n- the ferry\n* the bell\n-----\n1. first\n2. second";
        let page = read(text).page();
        assert_eq!(
            page,
            "PEOPLE\n\nIlse Marrow draws maps for whoever pays her, and most of the time she is late.\n\nCorin limps.\n\n- the ferry\n- the bell\n\n1. first\n\n2. second"
        );
    }

    #[test]
    fn long_lines_are_paragraphs() {
        let text = format!(
            "{}\n{}\nThe end.",
            "The tide comes. ".repeat(8),
            "It goes. ".repeat(9)
        );
        assert_eq!(read(&text).blocks.len(), 3);
    }

    #[test]
    fn a_marked_text_loses_its_marks() {
        let text = "---\ntitle: Marsh\n---\n# The *Marsh*\n\nIt is **wet**, see [the map](https://a.example/map) and\n![a picture](x.png) do_not_change 2 * 3.\n\nPeople\n------\n> Ilse said \\*no\\*.\n\n```\ncode\n```";
        let page = marked(text).page();
        assert_eq!(
            page,
            "# The Marsh\n\nIt is wet, see the map and do_not_change 2 * 3.\n\n## People\n\nIlse said *no*.\n\ncode"
        );
    }

    #[test]
    fn a_marked_table_is_read_by_its_columns() {
        let text = "| Name | Job |\n|---|:-:|\n| Ilse | maps |\n| Corin | reeve |\nThe end.";
        assert_eq!(
            marked(text).page(),
            "Name: Ilse; Job: maps\n\nName: Corin; Job: reeve\n\nThe end."
        );
    }
}
