use crate::app;
use iced::futures::channel::mpsc::UnboundedSender;
use quill_book::Book;
use quill_local::{Desk, News, Places, Who};
use quill_mate::Question;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

pub type Ring = Arc<dyn Fn() + Send + Sync>;

pub struct Line {
    places: Places,
    ring: Ring,
    is_rung: Arc<AtomicBool>,
    desk: Option<Desk>,
    #[cfg(test)]
    pub paper: Option<Vec<Question>>,
    #[cfg(test)]
    pub asked: Vec<Who>,
    #[cfg(test)]
    pub is_free: bool,
}

impl Line {
    pub fn new(places: Places, news: UnboundedSender<app::Message>) -> Self {
        let is_rung = Arc::new(AtomicBool::new(false));
        let known = is_rung.clone();
        let ring = Arc::new(move || {
            if !known.swap(true, Relaxed) {
                let _ = news.unbounded_send(app::Message::Play(super::Message::Ring));
            }
        });
        Self {
            places,
            ring,
            is_rung,
            desk: None,
            #[cfg(test)]
            paper: None,
            #[cfg(test)]
            asked: Vec::new(),
            #[cfg(test)]
            is_free: false,
        }
    }

    pub fn ring(&self) -> Ring {
        self.ring.clone()
    }

    pub fn ask(&mut self, who: &Who, question: &Question, book: &Book) -> Result<(), String> {
        #[cfg(test)]
        if let Some(paper) = &mut self.paper {
            paper.push(question.clone());
            self.asked.push(who.clone());
            return Ok(());
        }
        let desk = self
            .desk
            .get_or_insert_with(|| Desk::start(self.places.clone(), self.ring.clone()));
        #[cfg(test)]
        if self.is_free {
            desk.wait_for_games(false);
        }
        desk.ask(who, question, book, !question.can_leave)
    }

    pub fn keep_to(&self, book: &Book) {
        if let Some(desk) = &self.desk {
            desk.keep_to(book);
        }
    }

    pub fn stop(&self, number: u32) {
        if let Some(desk) = &self.desk {
            desk.stop(number);
        }
    }

    pub fn stop_all(&self) {
        if let Some(desk) = &self.desk {
            desk.stop_all();
        }
    }

    pub fn take(&self) -> Vec<(u32, News)> {
        self.is_rung.store(false, Relaxed);
        self.desk.as_ref().map(Desk::take).unwrap_or_default()
    }

    pub fn end(&mut self) {
        self.desk = None;
    }
}
