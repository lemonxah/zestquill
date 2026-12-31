use iced::widget::text_editor::{Action, Content, Edit, Motion};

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
            ..Self::default()
        }
    }

    pub fn content(&self) -> &Content {
        &self.content
    }

    pub fn text(&self) -> String {
        let text = self.content.text();
        text.strip_suffix('\n').map_or(text.clone(), str::to_owned)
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

    pub fn back(&mut self) -> bool {
        let now = self.text();
        while let Some(text) = self.past.pop() {
            if text != now {
                (self.content, self.run) = (content(&text), Run::Nothing);
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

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
    }
}
