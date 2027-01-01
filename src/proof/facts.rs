use super::check::{Check, Spot};
use super::look::{Found, LookUp};
use super::{Act, NOTHING};
use crate::app::command::Command;
use crate::app::popup::{Item, Popup, item};
use crate::app::{App, Message, focus};
use crate::kit::{Element, Look, text_button, wrapped};
use crate::pads::Paper;
use crate::view::popups::{sheet, title};
use iced::widget::{column, container, row};
use iced::{Fill, Task};
use quill_files::language;
use std::process::Command as Program;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fact {
    Here,
    Allow,
    Switch,
    Tick(usize),
    Topic(usize, String),
    LookUp,
    Link(usize),
}

pub const FACTS: &str = "Check facts";
pub const WIKIPEDIA: &str = "Look things up on Wikipedia";
pub const TOPIC: usize = 80;
const PRIVATE: &str = "This book is kept on this computer, so nothing is looked up for it. \
                       The switch is under \u{201c}How this book is written\u{201d}.";
const OFF: &str = "\u{201c}Look things up on Wikipedia\u{201d} is off in the settings.";
const NO_MIND: &str = "A model is needed to check facts. \u{201c}Who writes\u{201d} offers one.";
const ABOUT: [&str; 3] = [
    "The model on this computer reads the text and names up to six things of the real world that \
     can be looked up, and a topic for each of them, such as \u{201c}Tide\u{201d}.",
    "The topics are shown first. They can be changed or left out. Only the topics that are ticked \
     then are sent to Wikipedia, in the language of the book. No sentence of the book, no name \
     and no account goes with them. Wikipedia sees the address of this connection, as every \
     website does.",
    "The articles are compared with the text on this computer. This can be switched off in the \
     settings.",
];

pub fn act(fact: Fact) -> Message {
    Message::Do(Command::Check(Act::Facts(fact)))
}

pub fn entry() -> Item {
    item("globe", FACTS, Command::Check(Act::Facts(Fact::Here)))
}

impl App {
    fn facts_here(&mut self, paper: Paper) -> Task<Message> {
        match self.spot_here(paper) {
            Some(spot) => self.begin_facts(spot, false),
            None => {
                self.tell(NOTHING, None);
                focus(paper.id())
            }
        }
    }

    fn is_kept_private(&mut self) -> bool {
        let is_private = self.project.as_ref().is_none_or(|own| own.book.is_private);
        if is_private {
            self.tell(PRIVATE, None);
        }
        is_private
    }

    pub(super) fn begin_facts(&mut self, spot: Spot, is_again: bool) -> Task<Message> {
        let paper = spot.0;
        if self.is_kept_private() {
            return focus(paper.id());
        }
        if !self.settings.is_looking_up {
            return self.open_popup(Popup::Facts);
        }
        if self.writers().mind.is_none() {
            self.tell(NO_MIND, None);
            return focus(paper.id());
        }
        let new = self.project.as_ref();
        let old = self.check_of(paper).and_then(Check::claims);
        let old = old.filter(|_| is_again);
        let new = new.and_then(|project| Check::facts(project, spot, old));
        match (new, &mut self.partner.seat) {
            (Some(new), Some(seat)) => seat.start_check(new),
            _ => self.tell(NOTHING, None),
        }
        self.ask_mate();
        focus(paper.id())
    }

    pub(super) fn follow_facts(&mut self, paper: Paper, fact: Fact) -> Task<Message> {
        match fact {
            Fact::Here => return self.facts_here(paper),
            Fact::Allow => {
                self.settings.is_looking_up = true;
                return self.facts_here(paper);
            }
            Fact::Switch => self.settings.is_looking_up = !self.settings.is_looking_up,
            Fact::LookUp => self.look_up(paper),
            Fact::Link(place) => {
                let own = self.check_of(paper).and_then(Check::claims);
                let page = own.and_then(|own| own.all().get(place)?.page.as_ref());
                if let Some(link) = page.map(|page| page.link.clone()) {
                    self.launch(Program::new("xdg-open").arg(link));
                }
            }
            Fact::Tick(place) => {
                if let Some((own, _)) = self.claims_of(paper) {
                    own.tick(place);
                }
            }
            Fact::Topic(place, text) => {
                let text = text.chars().take(TOPIC);
                let text = text.map(|own| if own.is_control() { ' ' } else { own });
                let text = text.collect();
                if let Some((own, _)) = self.claims_of(paper) {
                    own.name(place, text);
                }
            }
        }
        Task::none()
    }

    fn claims_of(
        &mut self,
        paper: Paper,
    ) -> Option<(&mut quill_mate::Claims, &mut Option<LookUp>)> {
        self.partner.seat.as_mut()?.checks.claims(paper)
    }

    fn look_up(&mut self, paper: Paper) {
        if self.is_kept_private() {
            return;
        }
        if !self.settings.is_looking_up {
            self.tell(OFF, None);
            return;
        }
        let (wiki, news) = (self.wiki, self.news.clone());
        let known = self.project.as_ref();
        let known = known.map_or(String::new(), |own| language(&own.book.language));
        self.looks += 1;
        let number = self.looks;
        let Some((claims, look)) = self.claims_of(paper) else {
            return;
        };
        let topics = claims.look_up();
        if !topics.is_empty() {
            *look = Some(LookUp::start(number, wiki, known, topics, news));
        }
        self.ask_mate();
    }

    pub(crate) fn looked(&mut self, number: u64, topic: &str, found: &Found) {
        if let Some(seat) = &mut self.partner.seat {
            seat.checks.looked(number, topic, found);
        }
        self.ask_mate();
    }

    pub(super) fn site(&self) -> String {
        let known = self.project.as_ref();
        let known = known.map_or(String::new(), |own| language(&own.book.language));
        format!("{known}.wikipedia.org")
    }

    pub(crate) fn facts_sheet(&self) -> Element<'_> {
        let style = self.style;
        let buttons = row![
            text_button(style, "Cancel", Look::Outlined, Some(Message::Close)),
            text_button(style, "Switch on", Look::Primary, Some(act(Fact::Allow))),
        ];
        let mut parts = column![title(style, WIKIPEDIA)];
        parts = parts.extend(ABOUT.map(|text| wrapped(style, text).into()));
        let parts = parts.push(container(buttons.spacing(8)).align_right(Fill));
        sheet(style, 480.0, parts)
    }
}
