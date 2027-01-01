use super::*;
use quill_local::{Ai, State, Who};
use quill_mate::Question;
use std::path::PathBuf;

impl App {
    pub fn play_on_paper(&mut self) {
        self.play_ready();
        self.partner.line.paper = Some(Vec::new());
        self.settings.answers[1] = 30;
    }

    pub fn play_ready(&mut self) {
        self.partner.states = [State::Here; Mind::ALL.len()];
        (self.partner.has_program, self.partner.is_looked) = (true, true);
    }

    pub fn play_with(&mut self, programs: Vec<PathBuf>) {
        let mut places = Places::new(&self.dirs.data);
        (places.programs, places.lender) = (programs, None);
        self.partner.line = Line::new(places.clone(), self.partner.news.clone());
        self.partner.line.is_free = true;
        self.partner.shelf = Shelf::new(&places, self.partner.line.ring());
        self.partner.states = self.partner.shelf.states();
        (self.partner.has_program, self.partner.is_looked) = (true, true);
    }

    pub fn play_accounts(&mut self, folder: PathBuf) {
        let places = Places {
            programs: vec![folder],
            lender: None,
            ..Places::new(&self.dirs.data)
        };
        self.partner.accounts = Accounts::new(&places, self.partner.line.ring());
    }

    pub fn play_ai(&self, program: quill_local::Partner) -> Ai {
        self.partner.accounts.read()[program as usize].clone()
    }

    pub fn play_refused(&self) -> Option<&String> {
        self.partner.refused.as_ref()
    }

    pub fn play_who(&self) -> Option<&Who> {
        self.partner.line.asked.last()
    }

    pub fn play_real(&mut self, lender: PathBuf) {
        let mut places = Places::new(&self.dirs.data);
        places.lender = Some(lender);
        self.partner.line = Line::new(places.clone(), self.partner.news.clone());
        self.partner.shelf = Shelf::new(&places, self.partner.line.ring());
        self.partner.states = self.partner.shelf.states();
    }

    pub fn play_states(&mut self, states: States, card: Option<u32>) {
        (self.partner.states, self.partner.card) = (states, card);
    }

    pub fn play_asked(&mut self) -> Option<Question> {
        self.partner.line.paper.as_mut()?.pop()
    }

    pub fn play_heard(&mut self, number: u32, news: News) {
        let _task = self.play_news(vec![(number, news)]);
    }

    pub fn seat(&mut self) -> &mut Seat {
        self.partner.seat.as_mut().unwrap()
    }
}
