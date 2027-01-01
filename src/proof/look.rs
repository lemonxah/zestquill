use crate::app::Message;
use iced::futures::channel::mpsc::UnboundedSender;
use quill_files::Wiki;
use quill_mate::Page;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

pub type Found = Result<Option<Page>, String>;

pub struct LookUp {
    pub number: u64,
    is_over: Arc<AtomicBool>,
}

impl LookUp {
    pub fn start(
        number: u64,
        wiki: Wiki,
        language: String,
        topics: Vec<String>,
        news: UnboundedSender<Message>,
    ) -> Self {
        let is_over = Arc::<AtomicBool>::default();
        let is_ended = is_over.clone();
        std::thread::spawn(move || {
            for topic in topics {
                if is_ended.load(Relaxed) {
                    return;
                }
                let found = wiki.look(&language, &topic).map(|own| {
                    own.map(|own| Page {
                        title: own.title,
                        text: own.text,
                        link: own.link,
                    })
                });
                let told = Message::Looked(number, topic, Box::new(found));
                let _ = news.unbounded_send(told);
            }
        });
        Self { number, is_over }
    }
}

impl Drop for LookUp {
    fn drop(&mut self) {
        self.is_over.store(true, Relaxed);
    }
}
