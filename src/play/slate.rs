use super::field::Field;
use iced::widget::operation::AbsoluteOffset;
use std::time::{Duration, Instant};

pub const TURNS: usize = 40;
const DOUBLE_CLICK: Duration = Duration::from_millis(500);

pub struct Slate {
    pub draft: Field,
    pub edited: Option<(u32, Field)>,
    pub trouble: Option<String>,
    pub many: usize,
    pub is_at_end: bool,
    pub since: Option<Instant>,
    offset: f32,
}

impl Slate {
    pub fn new(draft: &str) -> Self {
        Self {
            draft: Field::new(draft),
            edited: None,
            trouble: None,
            many: TURNS,
            is_at_end: true,
            since: None,
            offset: 0.0,
        }
    }

    pub fn scrolled(&mut self, offset: f32, is_near: bool) {
        self.is_at_end = is_near || self.is_at_end && offset >= self.offset;
        self.offset = offset;
    }

    pub fn offset(&self) -> Option<AbsoluteOffset> {
        let y = self.offset;
        (!self.is_at_end).then_some(AbsoluteOffset { x: 0.0, y })
    }

    pub fn show_from(&mut self, many: usize) {
        (self.many, self.is_at_end, self.offset) = (many, false, 0.0);
    }

    pub fn is_double(&self) -> bool {
        let since = self.since.map(|since| since.elapsed());
        since.is_some_and(|since| since < DOUBLE_CLICK)
    }

    pub fn begun(&mut self) {
        (self.trouble, self.is_at_end) = (None, true);
        self.since = Some(Instant::now());
    }
}
