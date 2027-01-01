use super::work::COOL;
use super::{Play, Work};
use crate::ask::Form;
use serde_json::Value;

#[derive(Clone, Debug, PartialEq)]
pub struct Errand {
    pub system: String,
    pub words: String,
    pub form: Form,
    pub length: u32,
    pub heat: f32,
}

impl Errand {
    pub(crate) fn new((system, words, form): (String, String, Form), length: u32) -> Self {
        Self {
            system,
            words,
            form,
            length,
            heat: COOL,
        }
    }
}

impl Play {
    pub fn has_errand(&self) -> bool {
        self.errand.is_some()
    }

    pub fn send(&mut self, errand: Errand) {
        if self.now.is_some() && self.desk_now().is_none() {
            self.now = None;
        }
        (self.errand, self.brought) = (Some(errand), None);
    }

    pub fn drop_errand(&mut self) {
        if self.now == Some(Work::Errand) {
            self.now = None;
        }
        (self.errand, self.brought) = (None, None);
    }

    pub(super) fn bring(&mut self, value: Option<Value>) {
        if self.errand.take().is_some() {
            self.brought = Some(value.filter(Value::is_object));
        }
    }

    pub fn take_brought(&mut self) -> Option<Option<Value>> {
        self.brought.take()
    }
}
