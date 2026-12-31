use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Trim {
    Small,
    Slim,
    #[default]
    Digest,
    Trade,
    A5,
    Own {
        wide: f32,
        high: f32,
    },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Face {
    #[default]
    Garamond,
    Libertinus,
    Source,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Script {
    #[default]
    Times,
    Courier,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Paper {
    #[default]
    Letter,
    A4,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Numbers {
    None,
    Figure,
    Word,
    #[default]
    ChapterFigure,
    ChapterWord,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Start {
    Plain,
    #[default]
    SmallCapitals,
    DropCapital,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Mark {
    #[default]
    Stars,
    Ornament,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Format {
    Epub,
    Print {
        trim: Trim,
        face: Face,
        is_right: bool,
    },
    Screen {
        face: Face,
    },
    Submission {
        script: Script,
        paper: Paper,
    },
    Word(Paper),
    WordSubmission {
        script: Script,
        paper: Paper,
    },
    OpenDocument(Paper),
    Html,
    Markdown,
    Text,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Wish {
    pub format: Format,
    pub numbers: Numbers,
    pub start: Start,
    pub mark: Mark,
    pub has_contents: bool,
    pub contact: String,
}

impl Wish {
    pub fn new(format: Format) -> Self {
        Self {
            format,
            numbers: Numbers::default(),
            start: Start::default(),
            mark: Mark::default(),
            has_contents: true,
            contact: String::new(),
        }
    }
}

impl Format {
    pub fn ending(self) -> &'static str {
        match self {
            Self::Epub => "epub",
            Self::Print { .. } | Self::Screen { .. } | Self::Submission { .. } => "pdf",
            Self::Word(_) | Self::WordSubmission { .. } => "docx",
            Self::OpenDocument(_) => "odt",
            Self::Html => "html",
            Self::Markdown => "md",
            Self::Text => "txt",
        }
    }
}

impl Trim {
    pub const NAMED: [Self; 5] = [Self::Small, Self::Slim, Self::Digest, Self::Trade, Self::A5];

    pub fn inches(self) -> (f32, f32) {
        let own = |size: f32, low: f32, high: f32| {
            if size.is_finite() {
                size.clamp(low, high)
            } else {
                low
            }
        };
        match self {
            Self::Small => (5.0, 8.0),
            Self::Slim => (5.25, 8.0),
            Self::Digest => (5.5, 8.5),
            Self::Trade => (6.0, 9.0),
            Self::A5 => (148.0 / 25.4, 210.0 / 25.4),
            Self::Own { wide, high } => (own(wide, 4.0, 8.5), own(high, 6.0, 11.7)),
        }
    }
}

impl Face {
    pub const ALL: [Self; 3] = [Self::Garamond, Self::Libertinus, Self::Source];

    pub fn name(self) -> &'static str {
        match self {
            Self::Garamond => "EB Garamond",
            Self::Libertinus => "Libertinus Serif",
            Self::Source => "Source Serif 4",
        }
    }
}

impl Script {
    pub const ALL: [Self; 2] = [Self::Times, Self::Courier];

    pub fn name(self) -> &'static str {
        match self {
            Self::Times => "Like Times",
            Self::Courier => "Like a typewriter",
        }
    }
}

impl Numbers {
    pub const ALL: [Self; 5] = [
        Self::ChapterFigure,
        Self::ChapterWord,
        Self::Figure,
        Self::Word,
        Self::None,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::None => "no number",
            Self::Figure => "1",
            Self::Word => "One",
            Self::ChapterFigure => "Chapter 1",
            Self::ChapterWord => "Chapter One",
        }
    }
}

impl Start {
    pub const ALL: [Self; 3] = [Self::SmallCapitals, Self::DropCapital, Self::Plain];

    pub fn name(self) -> &'static str {
        match self {
            Self::Plain => "plain",
            Self::SmallCapitals => "small capitals",
            Self::DropCapital => "large first letter",
        }
    }
}

impl Mark {
    pub const ALL: [Self; 2] = [Self::Stars, Self::Ornament];

    pub fn name(self) -> &'static str {
        match self {
            Self::Stars => "* * *",
            Self::Ornament => "\u{2766}",
        }
    }
}

impl Paper {
    pub const ALL: [Self; 2] = [Self::Letter, Self::A4];

    pub fn name(self) -> &'static str {
        match self {
            Self::Letter => "US Letter",
            Self::A4 => "A4",
        }
    }

    pub fn inches(self) -> (f32, f32) {
        match self {
            Self::Letter => (8.5, 11.0),
            Self::A4 => (210.0 / 25.4, 297.0 / 25.4),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_own_size_stays_within_what_a_page_can_hold() {
        let own = |wide, high| Trim::Own { wide, high }.inches();
        assert_eq!(own(5.0, 7.5), (5.0, 7.5));
        assert_eq!(own(0.0, 900.0), (4.0, 11.7));
        assert_eq!(own(f32::NAN, f32::INFINITY), (4.0, 6.0));
    }
}
