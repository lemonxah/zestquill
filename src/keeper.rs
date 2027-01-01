use quill_book::Book;
use quill_book::files::{Outside, Store, Version};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::JoinHandle;

const ENDED: &str = "The part of the program that saves has ended.";

pub enum Order {
    Save(Box<Book>, u64),
    SaveLast(Box<Book>, Sender<Result<(), String>>),
    Look,
    Version(Box<Book>, String),
    Versions,
    Take(Box<Book>, Outside),
    Keep(Outside),
    Restore(Box<Book>, Version),
    End,
}

#[derive(Clone, Debug)]
pub enum News {
    Saved(u64),
    Failed(String),
    Outside(Vec<Outside>),
    Taken(Box<Book>),
    Restored(Box<Book>),
    Versions(Vec<Version>),
    Refused(String),
}

pub struct Keeper {
    orders: Sender<Order>,
    thread: Option<JoinHandle<()>>,
}

struct Desk<F> {
    store: Store,
    tell: F,
}

impl<F: Fn(News)> Desk<F> {
    fn save(&mut self, book: &Book, number: u64) {
        match self.store.save(book) {
            Ok(saved) => {
                (self.tell)(News::Saved(number));
                if !saved.outside.is_empty() {
                    (self.tell)(News::Outside(saved.outside));
                }
            }
            Err(error) => (self.tell)(News::Failed(error.to_string())),
        }
    }

    fn told<T>(&self, result: Result<T, quill_book::files::Trouble>, news: impl Fn(T) -> News) {
        (self.tell)(match result {
            Ok(value) => news(value),
            Err(error) => News::Refused(error.to_string()),
        });
    }

    fn follow(&mut self, order: Order) {
        match order {
            Order::Save(book, number) => self.save(&book, number),
            Order::SaveLast(book, answer) => {
                let saved = self.store.save_last(&book);
                let _ = answer.send(saved.map_err(|error| error.to_string()));
            }
            Order::Look => {
                let outside = self.store.look();
                if !outside.is_empty() {
                    (self.tell)(News::Outside(outside));
                }
            }
            Order::Version(book, why) => {
                if let Err(error) = self.store.version(&book, &why) {
                    (self.tell)(News::Refused(error.to_string()));
                }
            }
            Order::Versions => (self.tell)(News::Versions(self.store.versions())),
            Order::Take(book, outside) => {
                let taken = self.store.take(&book, &outside);
                self.told(taken, |book| News::Taken(Box::new(book)));
            }
            Order::Keep(outside) => {
                if let Err(error) = self.store.keep(&outside) {
                    (self.tell)(News::Refused(error.to_string()));
                }
            }
            Order::Restore(book, version) => {
                let old = self.store.restore(&book, &version);
                self.told(old, |book| News::Restored(Box::new(book)));
            }
            Order::End => {}
        }
    }

    fn run(mut self, orders: &Receiver<Order>) {
        while let Ok(order) = orders.recv() {
            let mut waiting = vec![order];
            waiting.extend(orders.try_iter());
            let is_save = |order: &Order| matches!(order, Order::Save(..));
            let last = waiting.iter().rposition(is_save);
            for (place, order) in waiting.into_iter().enumerate() {
                if matches!(order, Order::End) {
                    return;
                }
                if !is_save(&order) || Some(place) == last {
                    self.follow(order);
                }
            }
        }
    }
}

impl Keeper {
    pub fn start(store: Store, tell: impl Fn(News) + Send + 'static) -> Self {
        let (orders, waiting) = channel();
        let desk = Desk { store, tell };
        let thread = std::thread::spawn(move || desk.run(&waiting));
        Self {
            orders,
            thread: Some(thread),
        }
    }

    pub fn order(&self, order: Order) {
        let _ = self.orders.send(order);
    }

    pub fn save_last(&self, book: &Book) -> Result<(), String> {
        let (answer, saved) = channel();
        self.order(Order::SaveLast(Box::new(book.clone()), answer));
        saved.recv().unwrap_or_else(|_| Err(ENDED.into()))
    }

    pub fn end(&mut self) {
        self.order(Order::End);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for Keeper {
    fn drop(&mut self) {
        self.end();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    #[test]
    fn the_newest_text_is_saved_and_the_end_waits_for_it() {
        let home = tempfile::tempdir().unwrap();
        let folder = home.path().join("a");
        let mut book = Book::new("a");
        book.title = "a".into();
        let id = book.new_chapter("One");
        let store = Store::create(&folder, &book).unwrap();
        let news: Arc<Mutex<Vec<News>>> = Arc::default();
        let told = news.clone();
        let mut keeper = Keeper::start(store, move |new| told.lock().unwrap().push(new));
        for number in 1..=50 {
            book.rewrite(id, &format!("Text {number}."));
            keeper.order(Order::Save(Box::new(book.clone()), number));
        }
        keeper.end();
        assert_eq!(Store::open(&folder).unwrap().book.text(id), "Text 50.");
        let news = news.lock().unwrap();
        assert!(matches!(news.last(), Some(News::Saved(50))));
        assert!(news.len() <= 50);
    }

    #[test]
    fn a_disk_that_refuses_is_told_and_nothing_is_lost() {
        let home = tempfile::tempdir().unwrap();
        let folder = home.path().join("a");
        let mut book = Book::new("a");
        let id = book.new_chapter("One");
        book.rewrite(id, "Old text.");
        let store = Store::create(&folder, &book).unwrap();
        let chapters = folder.join("chapters");
        let mode = |mode: u32| {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&chapters, std::fs::Permissions::from_mode(mode)).unwrap();
        };
        let news: Arc<Mutex<Vec<News>>> = Arc::default();
        let told = news.clone();
        let mut keeper = Keeper::start(store, move |new| told.lock().unwrap().push(new));
        book.rewrite(id, "New text.");
        mode(0o500);
        keeper.order(Order::Save(Box::new(book.clone()), 1));
        while news.lock().unwrap().is_empty() {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        mode(0o700);
        assert!(matches!(news.lock().unwrap()[0], News::Failed(_)));
        keeper.order(Order::Save(Box::new(book), 2));
        keeper.end();
        assert_eq!(Store::open(&folder).unwrap().book.text(id), "New text.");
    }
}
