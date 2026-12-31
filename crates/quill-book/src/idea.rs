use crate::book::Book;
use crate::files::More;
use crate::words::{cut, short};
use serde::{Deserialize, Serialize};

const LONG: usize = 40_000;
const LINE: usize = 4000;
const MOST: usize = 20_000;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Idea {
    pub idea: String,
    pub beginning: String,
    pub middle: String,
    pub end: String,
    pub about: String,
    pub tone: String,
    #[serde(skip)]
    pub more: More,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    Idea,
    Beginning,
    Middle,
    End,
    About,
    Tone,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Thought {
    pub id: u32,
    pub text: String,
    pub more: Vec<String>,
}

impl Part {
    pub const ALL: [Self; 6] = [
        Self::Idea,
        Self::Beginning,
        Self::Middle,
        Self::End,
        Self::About,
        Self::Tone,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Idea => "The idea",
            Self::Beginning => "Beginning",
            Self::Middle => "Middle",
            Self::End => "End",
            Self::About => "What it is about",
            Self::Tone => "Tone",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            Self::Idea => "One or two sentences are enough",
            Self::Beginning => "How it starts",
            Self::Middle => "What goes wrong or changes",
            Self::End => "How it ends, if you know it",
            Self::About => "The question or feeling behind the story",
            Self::Tone => "For example: quiet, dry humour, tense",
        }
    }
}

impl Idea {
    pub fn part(&self, part: Part) -> &str {
        match part {
            Part::Idea => &self.idea,
            Part::Beginning => &self.beginning,
            Part::Middle => &self.middle,
            Part::End => &self.end,
            Part::About => &self.about,
            Part::Tone => &self.tone,
        }
    }

    pub fn set(&mut self, part: Part, text: &str) {
        let text = cut(text, LONG);
        *match part {
            Part::Idea => &mut self.idea,
            Part::Beginning => &mut self.beginning,
            Part::Middle => &mut self.middle,
            Part::End => &mut self.end,
            Part::About => &mut self.about,
            Part::Tone => &mut self.tone,
        } = text;
    }

    pub fn is_empty(&self) -> bool {
        Part::ALL
            .iter()
            .all(|part| self.part(*part).trim().is_empty())
    }
}

impl Book {
    pub fn think(&mut self, text: &str) -> Option<u32> {
        let text = short(text, LINE);
        if text.is_empty() || self.thoughts.len() >= MOST {
            return None;
        }
        let id = self.next_id();
        let thought = Thought {
            id,
            text,
            ..Thought::default()
        };
        self.thoughts.insert(0, thought);
        Some(id)
    }

    pub fn drop_thought(&mut self, id: u32) -> Option<Thought> {
        let place = self.thoughts.iter().position(|thought| thought.id == id)?;
        Some(self.thoughts.remove(place))
    }

    pub fn change_thought(&mut self, id: u32, text: &str) {
        let thought = self.thoughts.iter_mut().find(|thought| thought.id == id);
        if let Some(thought) = thought {
            thought.text = cut(&text.replace('\n', " "), LINE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_thought_is_one_line_and_the_newest_stands_first() {
        let mut book = Book::new("a");
        assert!(book.think("  ").is_none());
        let first = book.think("A lamp that\nremembers").unwrap();
        book.think("Rain that sings");
        assert_eq!(book.thoughts[1].text, "A lamp that remembers");
        book.change_thought(first, "A lamp that forgets ");
        assert_eq!(
            book.drop_thought(first).unwrap().text,
            "A lamp that forgets "
        );
        assert!(book.drop_thought(first).is_none() && book.thoughts.len() == 1);
    }

    #[test]
    fn every_part_of_the_idea_has_its_own_text() {
        let mut idea = Idea::default();
        assert!(idea.is_empty());
        for part in Part::ALL {
            idea.set(part, part.name());
        }
        for part in Part::ALL {
            assert_eq!(idea.part(part), part.name());
        }
    }
}
