use crate::wish::{Face, Format, Mark, Numbers, Paper, Script, Start, Trim, Wish};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

pub type Kept = BTreeMap<String, Value>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    #[default]
    Epub,
    Print,
    Screen,
    Submission,
    WordSubmission,
    Word,
    OpenDocument,
    Html,
    Markdown,
    Text,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Size {
    Small,
    Slim,
    #[default]
    Digest,
    Trade,
    A5,
    Own,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Choice {
    pub format: Kind,
    pub size: Size,
    pub wide: f32,
    pub high: f32,
    pub font: Face,
    pub is_right: bool,
    pub script: Script,
    pub paper: Paper,
    pub numbers: Numbers,
    pub start: Start,
    pub scenes: Mark,
    pub has_contents: bool,
    pub contact: String,
}

impl Default for Choice {
    fn default() -> Self {
        Self {
            format: Kind::default(),
            size: Size::default(),
            wide: 5.5,
            high: 8.5,
            font: Face::default(),
            is_right: true,
            script: Script::default(),
            paper: Paper::default(),
            numbers: Numbers::default(),
            start: Start::default(),
            scenes: Mark::default(),
            has_contents: true,
            contact: String::new(),
        }
    }
}

impl Size {
    pub const ALL: [Self; 6] = [
        Self::Small,
        Self::Slim,
        Self::Digest,
        Self::Trade,
        Self::A5,
        Self::Own,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Small => "5 x 8 in",
            Self::Slim => "5.25 x 8 in",
            Self::Digest => "5.5 x 8.5 in",
            Self::Trade => "6 x 9 in",
            Self::A5 => "A5",
            Self::Own => "Own size",
        }
    }
}

impl Kind {
    pub const ALL: [Self; 10] = [
        Self::Epub,
        Self::Print,
        Self::Screen,
        Self::Submission,
        Self::WordSubmission,
        Self::Word,
        Self::OpenDocument,
        Self::Html,
        Self::Markdown,
        Self::Text,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Epub => "E-book (EPUB)",
            Self::Print => "Printed book (PDF)",
            Self::Screen => "PDF for the screen",
            Self::Submission => "Manuscript (PDF)",
            Self::WordSubmission => "Manuscript (Word)",
            Self::Word => "Word (DOCX)",
            Self::OpenDocument => "LibreOffice (ODT)",
            Self::Html => "Web page (HTML)",
            Self::Markdown => "Markdown",
            Self::Text => "Plain text",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            Self::Epub => "For e-readers, phones, Kindle and online shops.",
            Self::Print => "The inside of a paperback, ready for a printing service.",
            Self::Screen => "Pages with cover and links, for reading or sending.",
            Self::Submission => "Standard form for agents and publishers.",
            Self::WordSubmission => "The same standard form, for corrections in Word.",
            Self::Word => "Plain text with styles, for further work.",
            Self::OpenDocument => "Plain text with styles, for further work.",
            Self::Html => "One page with everything in it.",
            Self::Markdown => "Text with signs for italics and bold.",
            Self::Text => "Text without looks.",
        }
    }

    pub fn has_looks(self) -> bool {
        !matches!(
            self,
            Self::Submission | Self::WordSubmission | Self::Markdown | Self::Text
        )
    }
}

fn field<T: DeserializeOwned>(kept: &Kept, name: &str, first: T) -> T {
    let known = kept.get(name).cloned();
    known
        .and_then(|own| serde_json::from_value(own).ok())
        .unwrap_or(first)
}

fn table(choice: &Choice) -> Map<String, Value> {
    match serde_json::to_value(choice) {
        Ok(Value::Object(table)) => table,
        _ => Map::new(),
    }
}

impl Choice {
    pub fn read(kept: &Kept) -> Self {
        let first = Self::default();
        Self {
            format: field(kept, "format", first.format),
            size: field(kept, "size", first.size),
            wide: field(kept, "wide", first.wide),
            high: field(kept, "high", first.high),
            font: field(kept, "font", first.font),
            is_right: field(kept, "is_right", first.is_right),
            script: field(kept, "script", first.script),
            paper: field(kept, "paper", first.paper),
            numbers: field(kept, "numbers", first.numbers),
            start: field(kept, "start", first.start),
            scenes: field(kept, "scenes", first.scenes),
            has_contents: field(kept, "has_contents", first.has_contents),
            contact: field(kept, "contact", first.contact),
        }
    }

    pub fn write(&self, kept: &mut Kept) {
        let before = table(&Self::read(kept));
        for (name, value) in table(self) {
            if before.get(&name) != Some(&value) || !kept.contains_key(&name) {
                kept.insert(name, value);
            }
        }
    }

    fn trim(&self) -> Trim {
        match self.size {
            Size::Small => Trim::Small,
            Size::Slim => Trim::Slim,
            Size::Digest => Trim::Digest,
            Size::Trade => Trim::Trade,
            Size::A5 => Trim::A5,
            Size::Own => Trim::Own {
                wide: self.wide,
                high: self.high,
            },
        }
    }

    pub fn wish(&self) -> Wish {
        let (script, paper, face) = (self.script, self.paper, self.font);
        let format = match self.format {
            Kind::Epub => Format::Epub,
            Kind::Print => Format::Print {
                trim: self.trim(),
                face,
                is_right: self.is_right,
            },
            Kind::Screen => Format::Screen { face },
            Kind::Submission => Format::Submission { script, paper },
            Kind::WordSubmission => Format::WordSubmission { script, paper },
            Kind::Word => Format::Word(paper),
            Kind::OpenDocument => Format::OpenDocument(paper),
            Kind::Html => Format::Html,
            Kind::Markdown => Format::Markdown,
            Kind::Text => Format::Text,
        };
        Wish {
            format,
            numbers: self.numbers,
            start: self.start,
            mark: self.scenes,
            has_contents: self.has_contents,
            contact: self.contact.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_choice_is_kept_and_what_is_unknown_stays() {
        let mut kept = Kept::new();
        assert_eq!(Choice::read(&kept), Choice::default());
        kept.insert("format".into(), json!("scroll"));
        kept.insert("ribbon".into(), json!({"colour": "red"}));
        let mut choice = Choice::read(&kept);
        assert_eq!(choice.format, Kind::Epub);
        choice.numbers = Numbers::Word;
        choice.write(&mut kept);
        assert_eq!(kept["format"], json!("scroll"));
        assert_eq!(kept["ribbon"], json!({"colour": "red"}));
        assert_eq!(kept["numbers"], json!("word"));
        assert_eq!(Choice::read(&kept), choice);
        choice.format = Kind::Print;
        (choice.size, choice.wide) = (Size::Own, 6.25);
        choice.write(&mut kept);
        assert_eq!(kept["format"], json!("print"));
        assert_eq!(Choice::read(&kept), choice);
        let Format::Print { trim, .. } = choice.wish().format else {
            panic!("another format");
        };
        assert_eq!(trim.inches(), (6.25, 8.5));
    }
}
