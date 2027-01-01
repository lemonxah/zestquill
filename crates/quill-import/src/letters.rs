use crate::Trouble;

const WINDOWS: [char; 32] = [
    '\u{20ac}', ' ', '\u{201a}', '\u{192}', '\u{201e}', '\u{2026}', '\u{2020}', '\u{2021}',
    '\u{2c6}', '\u{2030}', '\u{160}', '\u{2039}', '\u{152}', ' ', '\u{17d}', ' ', ' ', '\u{2018}',
    '\u{2019}', '\u{201c}', '\u{201d}', '\u{2022}', '\u{2013}', '\u{2014}', '\u{2dc}', '\u{2122}',
    '\u{161}', '\u{203a}', '\u{153}', ' ', '\u{17e}', '\u{178}',
];
const NAMES: [(&str, char); 45] = [
    ("amp", '&'),
    ("lt", '<'),
    ("gt", '>'),
    ("quot", '"'),
    ("apos", '\''),
    ("nbsp", ' '),
    ("ndash", '\u{2013}'),
    ("mdash", '\u{2014}'),
    ("hellip", '\u{2026}'),
    ("lsquo", '\u{2018}'),
    ("rsquo", '\u{2019}'),
    ("sbquo", '\u{201a}'),
    ("ldquo", '\u{201c}'),
    ("rdquo", '\u{201d}'),
    ("bdquo", '\u{201e}'),
    ("laquo", '\u{ab}'),
    ("raquo", '\u{bb}'),
    ("bull", '\u{2022}'),
    ("middot", '\u{b7}'),
    ("deg", '\u{b0}'),
    ("sect", '\u{a7}'),
    ("copy", '\u{a9}'),
    ("auml", 'ä'),
    ("ouml", 'ö'),
    ("uuml", 'ü'),
    ("Auml", 'Ä'),
    ("Ouml", 'Ö'),
    ("Uuml", 'Ü'),
    ("szlig", 'ß'),
    ("eacute", 'é'),
    ("Eacute", 'É'),
    ("egrave", 'è'),
    ("ecirc", 'ê'),
    ("euml", 'ë'),
    ("agrave", 'à'),
    ("aacute", 'á'),
    ("acirc", 'â'),
    ("ccedil", 'ç'),
    ("iacute", 'í'),
    ("iuml", 'ï'),
    ("ntilde", 'ñ'),
    ("oacute", 'ó'),
    ("ocirc", 'ô'),
    ("uacute", 'ú'),
    ("oslash", 'ø'),
];
const LONGEST: usize = 10;

fn is_control(letter: char) -> bool {
    letter.is_control() && !matches!(letter, '\n' | '\t')
}

pub fn clean(text: &str) -> String {
    let text = text
        .replace("\r\n", "\n")
        .replace(['\r', '\u{2028}', '\u{2029}'], "\n");
    let kept = text.chars().filter(|letter| {
        !is_control(*letter) && !matches!(letter, '\u{ad}' | '\u{feff}' | '\u{200b}')
    });
    kept.map(|letter| if letter == '\u{a0}' { ' ' } else { letter })
        .collect()
}

fn wide(bytes: &[u8], from: fn([u8; 2]) -> u16) -> String {
    let (pairs, _) = bytes.as_chunks::<2>();
    let units = pairs.iter().map(|pair| from(*pair));
    char::decode_utf16(units)
        .map(|letter| letter.unwrap_or(char::REPLACEMENT_CHARACTER))
        .collect()
}

pub fn decoded(bytes: &[u8]) -> Result<String, Trouble> {
    let text = match bytes {
        [0xef, 0xbb, 0xbf, rest @ ..] => String::from_utf8_lossy(rest).into_owned(),
        [0xff, 0xfe, rest @ ..] => wide(rest, u16::from_le_bytes),
        [0xfe, 0xff, rest @ ..] => wide(rest, u16::from_be_bytes),
        _ => match std::str::from_utf8(bytes) {
            Ok(text) => text.to_owned(),
            Err(_) => {
                let letter = |byte: &u8| match byte {
                    0x80..=0x9f => WINDOWS[usize::from(byte - 0x80)],
                    byte => char::from(*byte),
                };
                bytes.iter().map(letter).collect()
            }
        },
    };
    if text.contains('\0') {
        return Err(Trouble::Broken);
    }
    Ok(clean(&text))
}

fn named(name: &str) -> Option<char> {
    if let Some(number) = name.strip_prefix('#') {
        let hex = number.strip_prefix(['x', 'X']);
        let number = match hex {
            Some(hex) => u32::from_str_radix(hex, 16).ok()?,
            None => number.parse().ok()?,
        };
        return char::from_u32(number).filter(|letter| !is_control(*letter));
    }
    let known = NAMES.iter().find(|(own, _)| *own == name);
    known.map(|(_, letter)| *letter)
}

pub fn spelled(text: &str) -> String {
    let mut spelled = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        spelled.push_str(&rest[..at]);
        rest = &rest[at + 1..];
        let end = rest.find(';').filter(|end| *end <= LONGEST);
        match end.and_then(|end| Some((named(&rest[..end])?, end))) {
            Some((letter, end)) => {
                spelled.push(letter);
                rest = &rest[end + 1..];
            }
            None => spelled.push('&'),
        }
    }
    spelled.push_str(rest);
    spelled
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_and_wide_letters_are_read() {
        assert_eq!(
            decoded(b"\xef\xbb\xbfK\xc3\xb6nig\r\nTag").unwrap(),
            "König\nTag"
        );
        assert_eq!(
            decoded(b"K\xf6nig \x93ja\x94").unwrap(),
            "König \u{201c}ja\u{201d}"
        );
        assert_eq!(decoded(b"\xff\xfeO\0k\0").unwrap(), "Ok");
        assert_eq!(decoded(b"\xfe\xff\0O\0k").unwrap(), "Ok");
        assert_eq!(decoded(b"PK\x03\x04\0\0"), Err(Trouble::Broken));
    }

    #[test]
    fn named_letters_are_spelled() {
        assert_eq!(
            spelled("K&ouml;nig &amp; Sohn &#8211; &#x41;"),
            "König & Sohn \u{2013} A"
        );
        assert_eq!(spelled("a & b &wrong; &;"), "a & b &wrong; &;");
        assert_eq!(spelled("&#0; &#99999999;"), "&#0; &#99999999;");
    }
}
