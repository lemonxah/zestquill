use iced::advanced::widget::operation::{Focusable, Operation, Outcome};
use iced::advanced::widget::{Id, operate};
use iced::{Rectangle, Task};

#[derive(Clone, Debug)]
struct Focus {
    target: Id,
    deep: usize,
    window: usize,
    found: Option<usize>,
    is_looking: bool,
}

impl Operation for Focus {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        self.deep += 1;
        operate(self);
        self.deep -= 1;
    }

    fn container(&mut self, _id: Option<&Id>, _bounds: Rectangle) {
        if self.deep == 0 {
            self.window += 1;
        }
    }

    fn focusable(&mut self, id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        let is_target = id == Some(&self.target);
        if self.is_looking {
            if is_target {
                self.found = Some(self.window);
            }
        } else if self.found == Some(self.window) {
            if is_target {
                state.focus();
            } else {
                state.unfocus();
            }
        }
    }

    fn finish(&self) -> Outcome<()> {
        if self.is_looking && self.found.is_some() {
            Outcome::Chain(Box::new(Self {
                window: 0,
                is_looking: false,
                ..self.clone()
            }))
        } else {
            Outcome::None
        }
    }
}

fn look_for(target: Id) -> Focus {
    Focus {
        target,
        deep: 0,
        window: 0,
        found: None,
        is_looking: true,
    }
}

pub fn focus<Message: Send + 'static>(id: impl Into<Id>) -> Task<Message> {
    operate(look_for(id.into())).discard()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Field(bool);

    impl Focusable for Field {
        fn is_focused(&self) -> bool {
            self.0
        }

        fn focus(&mut self) {
            self.0 = true;
        }

        fn unfocus(&mut self) {
            self.0 = false;
        }
    }

    fn walk(operation: &mut dyn Operation, windows: &mut [Vec<(Id, Field)>]) {
        let bounds = Rectangle::default();
        for fields in windows {
            operation.container(None, bounds);
            operation.traverse(&mut |own| {
                own.container(None, bounds);
                own.traverse(&mut |own| {
                    for (id, field) in fields.iter_mut() {
                        own.focusable(Some(id), bounds, field);
                    }
                });
            });
        }
    }

    #[test]
    fn only_the_window_of_the_field_changes_its_focus() {
        let own = |name: &'static str, has_focus: bool| (Id::new(name), Field(has_focus));
        let mut windows = [
            vec![own("page", true), own("find", false)],
            vec![own("draft", false), own("wish", true)],
        ];
        let mut first = look_for(Id::new("draft"));
        walk(&mut first, &mut windows);
        let Outcome::Chain(mut second) = first.finish() else {
            panic!("the field was not found");
        };
        walk(second.as_mut(), &mut windows);
        assert!(matches!(second.finish(), Outcome::None));
        let shown = windows.map(|own| own.iter().map(|(_, own)| own.0).collect::<Vec<_>>());
        assert_eq!(shown, [vec![true, false], vec![true, false]]);
        let missing = look_for(Id::new("nowhere"));
        assert!(matches!(missing.finish(), Outcome::None));
    }
}
