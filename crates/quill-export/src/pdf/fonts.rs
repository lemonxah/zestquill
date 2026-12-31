use crate::wish::{Face, Script};
use std::collections::BTreeSet;
use std::sync::LazyLock;
use typst::foundations::Bytes;
use typst::text::Font;

macro_rules! faces {
    ($($file:literal),*) => {
        LazyLock::new(|| read([
            $(include_bytes!(concat!("../../../../assets/fonts/", $file)).as_slice()),*
        ]))
    };
}

type Family = LazyLock<Vec<Font>>;

static GARAMOND: Family = faces![
    "EBGaramond-Regular.otf",
    "EBGaramond-Italic.otf",
    "EBGaramond-Bold.otf",
    "EBGaramond-BoldItalic.otf"
];
static LIBERTINUS: Family = faces![
    "LibertinusSerif-Regular.otf",
    "LibertinusSerif-Italic.otf",
    "LibertinusSerif-Bold.otf",
    "LibertinusSerif-BoldItalic.otf"
];
static SOURCE: Family = faces![
    "SourceSerif4-Regular.otf",
    "SourceSerif4-It.otf",
    "SourceSerif4-Bold.otf",
    "SourceSerif4-BoldIt.otf"
];
static TIMES: Family = faces![
    "LiberationSerif-Regular.ttf",
    "LiberationSerif-Italic.ttf",
    "LiberationSerif-Bold.ttf",
    "LiberationSerif-BoldItalic.ttf"
];
static COURIER: Family = faces![
    "CourierPrime-Regular.ttf",
    "CourierPrime-Italic.ttf",
    "CourierPrime-Bold.ttf",
    "CourierPrime-BoldItalic.ttf"
];
static EMOJI: Family = faces!["NotoEmoji.ttf"];

#[derive(Debug, Default)]
pub struct Fonts {
    pub all: Vec<Font>,
    pub missing: BTreeSet<char>,
}

fn read<const COUNT: usize>(files: [&'static [u8]; COUNT]) -> Vec<Font> {
    let files = files.into_iter().map(Bytes::new);
    files.filter_map(|data| Font::new(data, 0)).collect()
}

fn needs_no_shape(c: char) -> bool {
    c.is_whitespace()
        || c.is_control()
        || matches!(c, '\u{ad}' | '\u{34f}' | '\u{61c}' | '\u{feff}')
        || matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}')
        || matches!(c, '\u{fe00}'..='\u{fe0f}' | '\u{e0000}'..='\u{e01ef}')
}

fn has(font: &Font, c: char) -> bool {
    font.info().coverage.contains(u32::from(c))
}

fn covered(system: &fontdb::Database, id: fontdb::ID, missing: &BTreeSet<char>) -> usize {
    let count = system.with_face_data(id, |data, at| {
        let face = ttf_parser::Face::parse(data, at).ok()?;
        let may_embed = face.permissions() != Some(ttf_parser::Permissions::Restricted);
        let known = missing.iter().filter(|c| face.glyph_index(**c).is_some());
        may_embed.then(|| known.count())
    });
    count.flatten().unwrap_or(0)
}

fn from_system(missing: &mut BTreeSet<char>) -> Vec<Font> {
    let mut found = Vec::new();
    if missing.is_empty() {
        return found;
    }
    let mut system = fontdb::Database::new();
    system.load_system_fonts();
    let plain = system.faces().filter(|face| {
        face.style == fontdb::Style::Normal && face.weight == fontdb::Weight::NORMAL
    });
    let plain: Vec<_> = plain.map(|face| (face.id, !face.monospaced)).collect();
    while !missing.is_empty() {
        let all = plain
            .iter()
            .map(|(id, is_text)| (covered(&system, *id, missing), *is_text, *id));
        let best = all.max_by_key(|(count, is_text, _)| (*count, *is_text));
        let Some((_, _, id)) = best.filter(|(count, _, _)| *count > 0) else {
            break;
        };
        let data = system.with_face_data(id, |data, at| (data.to_vec(), at));
        let Some(font) = data.and_then(|(data, at)| Font::new(Bytes::new(data), at)) else {
            break;
        };
        let before = missing.len();
        missing.retain(|c| !has(&font, *c));
        if missing.len() == before {
            break;
        }
        found.push(font);
    }
    found
}

impl Fonts {
    pub fn of(own: &[Font], letters: impl IntoIterator<Item = char>) -> Self {
        let mut missing: BTreeSet<char> = letters.into_iter().collect();
        missing.retain(|c| !needs_no_shape(*c) && !own.iter().take(1).any(|font| has(font, *c)));
        let mut all = own.to_vec();
        for family in [&LIBERTINUS, &TIMES, &EMOJI] {
            let Some(first) = family.first() else {
                continue;
            };
            let is_own = own
                .iter()
                .any(|font| font.info().family == first.info().family);
            if is_own || !missing.iter().any(|c| has(first, *c)) {
                continue;
            }
            missing.retain(|c| !has(first, *c));
            all.extend(family.iter().cloned());
        }
        all.extend(from_system(&mut missing));
        Self { all, missing }
    }

    pub fn families(&self) -> Vec<String> {
        let mut names: Vec<String> = Vec::new();
        for font in &self.all {
            let name = font.info().family.to_lowercase();
            if !names.contains(&name) {
                names.push(name);
            }
        }
        names
    }
}

pub fn face(face: Face) -> &'static [Font] {
    match face {
        Face::Garamond => &GARAMOND,
        Face::Libertinus => &LIBERTINUS,
        Face::Source => &SOURCE,
    }
}

pub fn script(script: Script) -> &'static [Font] {
    match script {
        Script::Times => &TIMES,
        Script::Courier => &COURIER,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_font_file_can_be_read() {
        for family in [&GARAMOND, &LIBERTINUS, &SOURCE, &TIMES, &COURIER] {
            assert_eq!(family.len(), 4);
            let is_one = family
                .iter()
                .all(|font| font.info().family == family[0].info().family);
            assert!(is_one, "{:?}", family[0].info().family);
        }
        assert_eq!(EMOJI.len(), 1);
    }

    #[test]
    fn a_book_without_strange_letters_needs_one_family() {
        let fonts = Fonts::of(face(Face::Garamond), "“Zoë” — naïve… 12 ½ £".chars());
        assert_eq!(fonts.all.len(), 4);
        assert!(fonts.missing.is_empty());
    }

    #[test]
    fn a_smiley_brings_the_emoji_font() {
        let fonts = Fonts::of(face(Face::Garamond), "Hello 😀\u{fe0f}".chars());
        assert_eq!(fonts.families(), ["eb garamond", "noto emoji"]);
        assert!(fonts.missing.is_empty());
    }

    #[test]
    fn a_letter_that_no_font_has_is_told() {
        let fonts = Fonts::of(face(Face::Source), "a\u{f8123}".chars());
        assert!(fonts.missing.contains(&'\u{f8123}'));
    }
}
