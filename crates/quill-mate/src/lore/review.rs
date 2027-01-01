use super::Lore;
use super::found::{Fact, Found};
use super::gather::title;
use super::sort::{Slot, Sort};
use super::take::{self, Taken, Taker, View};
use super::text::{Spot, spoken};
use quill_book::Book;

impl Lore {
    pub fn entry(&self, id: u32) -> Option<&Found> {
        self.gathered.get(id)
    }

    pub fn entry_mut(&mut self, id: u32) -> Option<&mut Found> {
        self.gathered.get_mut(id)
    }

    pub fn rename(&mut self, id: u32, name: &str) {
        let Some(found) = self.gathered.get_mut(id) else {
            return;
        };
        let old = std::mem::replace(&mut found.name, name.to_owned());
        let fields = self.gathered.found.iter_mut();
        let fields = fields.flat_map(|found| &mut found.fields);
        for field in fields.filter(|field| !old.is_empty() && field.to == old) {
            name.clone_into(&mut field.to);
        }
    }

    pub fn turn(&mut self, id: u32, sort: Sort) {
        if let Some(found) = self.gathered.get_mut(id) {
            found.turn(sort);
            if sort.is_named() && found.name.is_empty() {
                found.name = title(found.text(Slot::What));
            }
        }
    }

    pub fn join(&mut self, one: u32, two: u32) {
        self.gathered.join(one, two);
    }

    pub fn put(&mut self, spot: Spot, sort: Sort) -> u32 {
        let text = spoken(spot, &self.sources);
        let name = if sort.is_named() {
            title(&text)
        } else {
            String::new()
        };
        let mut found = Found::new(sort, &name);
        found.add(Slot::What, "", Fact { text, spot });
        self.gathered.put(found)
    }

    pub fn put_to(&mut self, spot: Spot, id: u32) {
        let text = spoken(spot, &self.sources);
        if let Some(found) = self.gathered.get_mut(id) {
            found.add(Slot::What, "", Fact { text, spot });
            found.order();
        }
    }

    pub fn view<'a>(&self, book: &'a Book) -> View<'a> {
        View::new(book, &self.gathered.found)
    }

    pub fn leave_out_refused(&mut self, book: &Book) {
        for found in &mut self.gathered.found {
            found.is_out |= take::is_refused(book, found);
        }
    }

    pub fn take_over(&self, book: &mut Book) -> Taken {
        Taker::new(&self.sources, &self.gathered.found).take_over(book)
    }
}
