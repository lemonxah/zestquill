use super::marks::{UNSORTED, group_of, of_group};
use super::{Message, Reader};
use crate::play::Field;
use quill_mate::lore::{Found, Lore, Sort, around};

const NAME: usize = 120;

#[derive(Default)]
pub struct Open {
    pub id: Option<u32>,
    pub spot: Option<usize>,
    pub around: Option<String>,
    pub name: String,
    pub others: String,
    pub fields: Vec<Field>,
    last: Option<usize>,
    is_renamed: bool,
}

impl Open {
    fn of(found: &Found) -> Self {
        let fields = found.fields.iter();
        Self {
            id: Some(found.id),
            name: found.name.clone(),
            others: found.others.join(", "),
            fields: fields.map(|field| Field::new(&field.text)).collect(),
            ..Self::default()
        }
    }

    pub fn is_empty(&self) -> bool {
        self.id.is_none() && self.spot.is_none()
    }
}

fn names(text: &str) -> Vec<String> {
    let names = text.split(',').map(str::trim);
    let names = names.filter(|name| !name.is_empty());
    names.map(str::to_owned).collect()
}

impl Reader {
    pub(super) fn open_entry(&mut self, id: u32) {
        let found = self.lore.as_ref().and_then(|lore| lore.entry(id));
        if let Some(found) = found {
            self.open = Open::of(found);
            self.group = group_of(found.sort);
        }
    }

    fn leave_entry(&mut self) {
        let old = std::mem::take(&mut self.open);
        self.changes += u64::from(old.is_renamed);
    }

    fn open_again(&mut self) {
        if let Some(id) = self.open.id {
            self.open_entry(id);
        }
    }

    fn with_open(&mut self, change: impl FnOnce(&mut Lore, u32)) {
        if let (Some(lore), Some(id)) = (&mut self.lore, self.open.id) {
            change(lore, id);
        }
    }

    fn with_field(&mut self, place: usize, change: impl FnOnce(&mut quill_mate::lore::Filled)) {
        self.with_open(|lore, id| {
            let fields = lore.entry_mut(id).map(|found| &mut found.fields);
            if let Some(field) = fields.and_then(|fields| fields.get_mut(place)) {
                change(field);
            }
        });
    }

    fn spot(&self) -> Option<quill_mate::lore::Spot> {
        self.marks.unsorted.get(self.open.spot?).copied()
    }

    fn keep_text(&mut self, place: usize) {
        if let Some(text) = self.open.fields.get(place).map(Field::text) {
            self.with_field(place, |field| text.trim().clone_into(&mut field.text));
        }
    }

    pub fn back(&mut self) {
        let Some(place) = self.open.last else {
            return;
        };
        if self.open.fields.get_mut(place).is_some_and(Field::back) {
            self.keep_text(place);
            self.edited(self.open.id);
        }
    }

    fn one(&self, message: &Message) -> Option<u32> {
        match message {
            Message::Out(id, _) => Some(*id),
            Message::Name(_)
            | Message::Others(_)
            | Message::FieldOut(..)
            | Message::FieldText(..)
            | Message::FieldPick(..)
            | Message::FieldChoice(..) => self.open.id,
            _ => None,
        }
    }

    pub(super) fn review(&mut self, message: Message) {
        let one = self.one(&message);
        match message {
            Message::Group(group) => {
                self.leave_entry();
                self.group = group.min(UNSORTED);
                self.open_first();
                return;
            }
            Message::Entry(id) => {
                self.leave_entry();
                self.open_entry(id);
                return;
            }
            Message::Spot(place) => {
                self.leave_entry();
                self.open.spot = Some(place);
                let spot = self.spot().zip(self.lore.as_ref());
                self.open.around = spot.and_then(|(spot, lore)| around(spot, &lore.sources));
                return;
            }
            Message::Out(id, is_in) => {
                let found = self.lore.as_mut().and_then(|lore| lore.entry_mut(id));
                if let Some(found) = found {
                    found.is_out = !is_in;
                }
            }
            Message::OutAll(is_in) => {
                let Some(lore) = &mut self.lore else {
                    return;
                };
                let ids: Vec<u32> = of_group(lore, self.group).map(|found| found.id).collect();
                for id in ids {
                    if let Some(found) = lore.entry_mut(id) {
                        found.is_out = !is_in;
                    }
                }
            }
            Message::Sort(sort) => {
                self.with_open(|lore, id| lore.turn(id, sort));
                self.open_again();
            }
            Message::Join(other) => {
                self.with_open(|lore, id| lore.join(id, other));
                self.open_again();
            }
            Message::Name(name) => {
                self.open.name = name.chars().take(NAME).collect();
                let name = self.open.name.trim().to_owned();
                if !name.is_empty() {
                    self.with_open(|lore, id| lore.rename(id, &name));
                }
                self.open.is_renamed = true;
            }
            Message::Others(text) => {
                let others = names(&text);
                self.open.others = text;
                self.with_open(|lore, id| {
                    if let Some(found) = lore.entry_mut(id) {
                        found.others = others;
                    }
                });
            }
            Message::FieldOut(place, is_in) => {
                self.with_field(place, |field| field.is_out = !is_in);
            }
            Message::FieldSlot(place, slot) => {
                self.with_open(|lore, id| {
                    if let Some(found) = lore.entry_mut(id) {
                        found.move_field(place, slot);
                    }
                });
                self.open_again();
            }
            Message::FieldText(place, action) => {
                let field = self.open.fields.get_mut(place);
                if !field.is_some_and(|field| field.act(action)) {
                    return;
                }
                self.open.last = Some(place);
                self.keep_text(place);
            }
            Message::FieldPick(place, pick) => {
                self.with_field(place, |field| field.choose(pick));
                self.open_again();
            }
            Message::FieldChoice(place, choice) => {
                self.with_field(place, |field| field.choice = choice);
            }
            Message::Put(sort) => self.put(sort),
            Message::PutTo(id) => {
                if let (Some(spot), Some(lore)) = (self.spot(), &mut self.lore) {
                    lore.put_to(spot, id);
                    self.open_entry(id);
                }
            }
            _ => return,
        }
        if one.is_some() {
            self.edited(one);
        } else {
            self.changed();
        }
    }

    fn put(&mut self, sort: Sort) {
        if let (Some(spot), Some(lore)) = (self.spot(), &mut self.lore) {
            let id = lore.put(spot, sort);
            self.open_entry(id);
        }
    }
}
