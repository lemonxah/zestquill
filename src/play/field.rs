use crate::spelling::new_text;
use iced::widget::text_editor::{Action, Content, Cursor, Edit, Motion};
use std::sync::Arc;

const MOST_BACK: usize = 200;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Run {
    #[default]
    Nothing,
    Letters,
    Erasing,
}

#[derive(Default)]
pub struct Field {
    content: Content,
    number: u64,
    past: Vec<String>,
    run: Run,
}

fn content(text: &str) -> Content {
    let mut content = Content::with_text(text);
    content.perform(Action::Move(Motion::DocumentEnd));
    content
}

impl Field {
    pub fn new(text: &str) -> Self {
        Self {
            content: content(text),
            number: new_text(),
            ..Self::default()
        }
    }

    pub fn content(&self) -> &Content {
        &self.content
    }

    pub fn number(&self) -> u64 {
        self.number
    }

    pub fn move_to(&mut self, cursor: Cursor) {
        self.content.move_to(cursor);
    }

    pub fn text(&self) -> String {
        self.content.text()
    }

    pub fn is_empty(&self) -> bool {
        self.text().trim().is_empty()
    }

    pub fn act(&mut self, action: Action) -> bool {
        let run = match &action {
            Action::Edit(Edit::Insert(letter)) if !letter.is_whitespace() => Run::Letters,
            Action::Edit(Edit::Backspace | Edit::Delete) => Run::Erasing,
            _ => Run::Nothing,
        };
        let is_edit = action.is_edit();
        if is_edit && (run == Run::Nothing || run != self.run) {
            self.past.push(self.text());
            let many = self.past.len().saturating_sub(MOST_BACK);
            self.past.drain(..many);
        }
        self.run = run;
        self.content.perform(action);
        is_edit
    }

    pub fn add(&mut self, text: String) {
        self.act(Action::Move(Motion::DocumentEnd));
        self.act(Action::Edit(Edit::Paste(Arc::new(text))));
    }

    pub fn clear(&mut self) {
        self.act(Action::SelectAll);
        self.act(Action::Edit(Edit::Delete));
    }

    pub fn back(&mut self) -> bool {
        let now = self.text();
        while let Some(text) = self.past.pop() {
            if text != now {
                (self.content, self.run) = (content(&text), Run::Nothing);
                self.number = new_text();
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn type_into(field: &mut Field, text: &str) {
        for letter in text.chars() {
            field.act(Action::Edit(Edit::Insert(letter)));
        }
    }

    #[test]
    fn words_are_taken_back_one_by_one() {
        let mut field = Field::new("She");
        type_into(&mut field, " waits here");
        let paste = Edit::Paste(Arc::new(". And then".into()));
        field.act(Action::Edit(paste));
        assert_eq!(field.text(), "She waits here. And then");
        for wanted in ["She waits here", "She waits ", "She waits", "She ", "She"] {
            assert!(field.back());
            assert_eq!(field.text(), wanted);
        }
        assert!(!field.back());
        field.act(Action::SelectAll);
        assert!(!field.act(Action::Move(Motion::End)));
        type_into(&mut field, "s");
        assert_eq!(field.text(), "Shes");
        field.add("\n\nAnd then\n\n".into());
        assert_eq!(field.text(), "Shes\n\nAnd then\n\n");
        field.add("He.".into());
        assert!(field.back());
        assert_eq!(field.text(), "Shes\n\nAnd then\n\n");
        field.clear();
        assert_eq!(field.text(), "");
        assert!(field.back());
        assert_eq!(field.text(), "Shes\n\nAnd then\n\n");
    }
}
