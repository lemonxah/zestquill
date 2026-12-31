use crate::wish::Numbers;

pub struct Words {
    pub chapter: &'static str,
    pub contents: &'static str,
    pub about: &'static str,
    pub by: &'static str,
    pub count: &'static str,
}

const fn words([chapter, contents, about, by, count]: [&'static str; 5]) -> Words {
    Words {
        chapter,
        contents,
        about,
        by,
        count,
    }
}

const KNOWN: [(&str, Words); 13] = [
    (
        "en",
        words([
            "Chapter",
            "Contents",
            "About the Author",
            "by",
            "about # words",
        ]),
    ),
    (
        "af",
        words([
            "Hoofstuk",
            "Inhoud",
            "Oor die skrywer",
            "deur",
            "ongeveer # woorde",
        ]),
    ),
    (
        "nl",
        words([
            "Hoofdstuk",
            "Inhoud",
            "Over de auteur",
            "door",
            "ongeveer # woorden",
        ]),
    ),
    (
        "de",
        words(["Kapitel", "Inhalt", "Zur Person", "von", "etwa # Wörter"]),
    ),
    (
        "fr",
        words([
            "Chapitre",
            "Table des matières",
            "Biographie",
            "par",
            "environ # mots",
        ]),
    ),
    (
        "es",
        words(["Capítulo", "Índice", "Biografía", "por", "unas # palabras"]),
    ),
    (
        "it",
        words(["Capitolo", "Indice", "Biografia", "di", "circa # parole"]),
    ),
    (
        "pt",
        words([
            "Capítulo",
            "Índice",
            "Biografia",
            "por",
            "cerca de # palavras",
        ]),
    ),
    (
        "sv",
        words(["Kapitel", "Innehåll", "Om författaren", "av", "cirka # ord"]),
    ),
    (
        "da",
        words([
            "Kapitel",
            "Indhold",
            "Om forfatteren",
            "af",
            "omkring # ord",
        ]),
    ),
    (
        "nb",
        words([
            "Kapittel",
            "Innhold",
            "Om forfatteren",
            "av",
            "omtrent # ord",
        ]),
    ),
    (
        "fi",
        words(["Luku", "Sisällys", "Kirjailijasta", "", "noin # sanaa"]),
    ),
    (
        "pl",
        words([
            "Rozdział",
            "Spis treści",
            "Nota biograficzna",
            "",
            "około # słów",
        ]),
    ),
];

const ENGLISH: [&str; 20] = [
    "Zero",
    "One",
    "Two",
    "Three",
    "Four",
    "Five",
    "Six",
    "Seven",
    "Eight",
    "Nine",
    "Ten",
    "Eleven",
    "Twelve",
    "Thirteen",
    "Fourteen",
    "Fifteen",
    "Sixteen",
    "Seventeen",
    "Eighteen",
    "Nineteen",
];
const ENGLISH_TENS: [&str; 8] = [
    "Twenty", "Thirty", "Forty", "Fifty", "Sixty", "Seventy", "Eighty", "Ninety",
];
const AFRIKAANS: [&str; 20] = [
    "Nul",
    "Een",
    "Twee",
    "Drie",
    "Vier",
    "Vyf",
    "Ses",
    "Sewe",
    "Agt",
    "Nege",
    "Tien",
    "Elf",
    "Twaalf",
    "Dertien",
    "Veertien",
    "Vyftien",
    "Sestien",
    "Sewentien",
    "Agtien",
    "Negentien",
];
const AFRIKAANS_TENS: [&str; 8] = [
    "Twintig", "Dertig", "Veertig", "Vyftig", "Sestig", "Sewentig", "Tagtig", "Negentig",
];

pub fn short(language: &str) -> String {
    let start = language.trim().split(['-', '_']).next().unwrap_or_default();
    start.to_lowercase()
}

pub fn region(language: &str) -> Option<String> {
    let mut parts = language.trim().split(['-', '_']).skip(1);
    let found = parts.find(|part| part.len() == 2 && part.chars().all(|c| c.is_ascii_alphabetic()));
    found.map(str::to_uppercase)
}

pub fn tag(language: &str) -> String {
    let start = short(language);
    let is_right = (2..=3).contains(&start.len()) && start.chars().all(|c| c.is_ascii_lowercase());
    let start = if is_right { start.as_str() } else { "en" };
    match region(language).filter(|_| is_right) {
        Some(region) => format!("{start}-{region}"),
        None => start.to_owned(),
    }
}

pub fn of(language: &str) -> &'static Words {
    let name = short(language);
    let name = if name == "no" || name == "nn" {
        "nb"
    } else {
        &name
    };
    let known = KNOWN.iter().find(|(own, _)| *own == name);
    &known.unwrap_or(&KNOWN[0]).1
}

fn spelled(number: u32, language: &str) -> Option<String> {
    let at = usize::try_from(number).ok().filter(|at| *at < 100)?;
    let is_english = short(language) == "en";
    let (small, tens) = match short(language).as_str() {
        "en" => (ENGLISH, ENGLISH_TENS),
        "af" => (AFRIKAANS, AFRIKAANS_TENS),
        _ => return None,
    };
    if at < 20 {
        return Some(small[at].to_owned());
    }
    let ten = tens[at / 10 - 2];
    Some(match at % 10 {
        0 => ten.to_owned(),
        one if is_english => format!("{ten}-{}", small[one]),
        one => format!("{}-en-{}", small[one], ten.to_lowercase()),
    })
}

pub fn count(words: usize, language: &str) -> String {
    let step = match words {
        ..17_500 => 100,
        17_500..40_000 => 500,
        _ => 1000,
    };
    let words = (words + step / 2) / step * step;
    let gap = if short(language) == "en" {
        ","
    } else {
        "\u{a0}"
    };
    let number = match (words / 1000, words % 1000) {
        (0, rest) => rest.to_string(),
        (all, rest) => format!("{all}{gap}{rest:03}"),
    };
    of(language).count.replace('#', &number)
}

pub fn label(number: Option<u32>, numbers: Numbers, language: &str) -> String {
    let Some(number) = number else {
        return String::new();
    };
    let spelled = || spelled(number, language).unwrap_or_else(|| number.to_string());
    let chapter = of(language).chapter;
    match numbers {
        Numbers::None => String::new(),
        Numbers::Figure => number.to_string(),
        Numbers::Word => spelled(),
        Numbers::ChapterFigure => format!("{chapter} {number}"),
        Numbers::ChapterWord => format!("{chapter} {}", spelled()),
    }
}

pub fn name(label: &str, title: &str) -> String {
    match (label.is_empty(), title.is_empty()) {
        (true, true) => "* * *".to_owned(),
        (true, false) => title.to_owned(),
        (false, true) => label.to_owned(),
        (false, false) => format!("{label}: {title}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chapter_is_named_in_the_language_of_the_book() {
        let name = |numbers, language| label(Some(21), numbers, language);
        assert_eq!(name(Numbers::ChapterWord, "en-ZA"), "Chapter Twenty-One");
        assert_eq!(name(Numbers::ChapterWord, "af"), "Hoofstuk Een-en-twintig");
        assert_eq!(name(Numbers::Word, "de"), "21");
        assert_eq!(name(Numbers::ChapterFigure, "fr_FR"), "Chapitre 21");
        assert_eq!(name(Numbers::None, "en"), "");
        assert_eq!(label(None, Numbers::ChapterWord, "en"), "");
        assert_eq!(label(Some(140), Numbers::Word, "en"), "140");
    }

    #[test]
    fn a_word_count_is_rounded() {
        assert_eq!(count(1249, "en"), "about 1,200 words");
        assert_eq!(count(20, "en"), "about 0 words");
        assert_eq!(count(80_400, "af"), "ongeveer 80\u{a0}000 woorde");
        assert_eq!(count(39_760, "de"), "etwa 40\u{a0}000 Wörter");
    }

    #[test]
    fn a_language_is_split_from_its_country() {
        assert_eq!(short("en-ZA"), "en");
        assert_eq!(region("en-ZA").as_deref(), Some("ZA"));
        assert_eq!(region("zh-Hant-tw").as_deref(), Some("TW"));
        assert_eq!(region("af"), None);
    }

    #[test]
    fn a_language_that_is_no_language_becomes_english() {
        assert_eq!(tag("en_za"), "en-ZA");
        assert_eq!(tag("AF"), "af");
        assert_eq!(tag(""), "en");
        assert_eq!(tag("Klingon \"<x>-ZA"), "en");
    }
}
