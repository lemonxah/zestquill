use super::Paper;
use super::both::Both;
use crate::app::command::Command;
use crate::app::popup::Popup;
use crate::app::project::Project;
use crate::app::{App, Message, focus};
use iced::Task;
use quill_book::Pin;
use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Take {
    Text,
    Turn(u32),
    Draft,
    Back(u32),
    Pad(u32),
    Chapter(u32),
}

const TAKEN: &str =
    "The passage is on the pad. The chapter keeps its text until the pad goes back.";
const SAME: &str = "The chapter has the text of the pad already.";
const BACK: &str = "The text of the pad is in the chapter.";
const FROM: &str =
    "The text of the chapter is on the pad. Undo on the pad brings the other one back.";
const NOTHING: &str = "There is no text here to take to a pad.";

impl Project {
    pub fn passage_here(&self) -> Option<(u32, Range<usize>)> {
        let page = &self.page;
        let (from, until) = (page.from.min(page.at), page.from.max(page.at));
        let (chapter, from) = page.pages.body_at(from)?;
        let (last, until) = page.pages.body_at(until)?;
        (chapter == last).then_some((chapter, from..until))
    }

    fn take(&mut self, chapter: u32, range: &Range<usize>) -> Option<u32> {
        if let Some(known) = self.book.pad_of(chapter, range) {
            return Some(known);
        }
        let new = self
            .book
            .take_passage(chapter, range, crate::shelf::now())?;
        self.touch();
        Some(new)
    }

    fn place_of_play(&self) -> Option<Pin> {
        let book = &self.book;
        if let Some(own) = book.play.as_ref().filter(|_| book.is_inside()) {
            return Some(own.pin.clone());
        }
        book.pin_end(book.now)
            .filter(|_| book.last_chapter() != Some(book.now))
    }

    fn empty_pad_at(&self, pin: Option<&Pin>) -> Option<u32> {
        let is_free = |pad: &&quill_book::Pad| {
            pad.is_empty() && pad.passage.is_none() && pad.pin.as_ref() == pin
        };
        self.book.pads.iter().find(is_free).map(|pad| pad.id)
    }

    pub fn back_pad(&mut self, id: u32) -> bool {
        let has_text = self.book.pad(id).is_some_and(|pad| !pad.is_empty());
        if !has_text || self.is_waiting {
            return false;
        }
        self.steps.note(&self.book);
        if self.book.put_back(id).is_none() {
            return false;
        }
        self.shown_again();
        self.touch();
        self.put = Some((id, true));
        self.show_passage(id);
        true
    }

    fn show_passage(&mut self, id: u32) {
        let Some((chapter, range)) = self.book.passage_range(id) else {
            return;
        };
        let place = |at: usize| self.page.pages.place_in(chapter, at);
        if let Some((from, until)) = place(range.start).zip(place(range.end)) {
            self.page.go(until);
            self.page.look_at(from);
        }
    }

    pub fn fill_from_chapter(&mut self, id: u32) {
        let Some(text) = self.book.passage_now(id).filter(|text| !text.is_empty()) else {
            return;
        };
        self.lay_out(&[id]);
        self.change_pad(id, |own| {
            own.change(|book, chapter| {
                book.rewrite(chapter, &text);
            })
        });
        self.book.know_passage_again(id);
        self.touch();
    }
}

impl App {
    pub(crate) fn follow_take(&mut self, take: Take) -> Task<Message> {
        match take {
            Take::Text => {
                let place = self.project.as_ref().and_then(Project::passage_here);
                self.take_to_pad(place)
            }
            Take::Turn(id) => {
                let project = self.project.as_ref();
                let place = project.and_then(|own| own.book.turn_range(id));
                self.take_to_pad(place)
            }
            Take::Draft => self.draft_to_pad(),
            Take::Back(id) => self.ask_back(id),
            Take::Pad(id) => {
                self.popup = None;
                self.put_back(id)
            }
            Take::Chapter(id) => {
                self.popup = None;
                if let Some(project) = &mut self.project {
                    project.fill_from_chapter(id);
                }
                self.tell(FROM, None);
                focus(Paper::Pad(id).id())
            }
        }
    }

    fn take_to_pad(&mut self, place: Option<(u32, Range<usize>)>) -> Task<Message> {
        let Some(project) = &mut self.project else {
            return Task::none();
        };
        let taken = place.and_then(|(chapter, range)| project.take(chapter, &range));
        match taken {
            Some(id) => {
                self.tell(TAKEN, None);
                self.open_pad(id)
            }
            None if project.book.pads.len() >= quill_book::pads::MOST => self.no_room(),
            None => {
                self.tell(NOTHING, None);
                Task::none()
            }
        }
    }

    fn draft_to_pad(&mut self) -> Task<Message> {
        let project = self.project.as_mut().filter(|own| !own.is_waiting);
        let (Some(project), Some(seat)) = (project, &mut self.partner.seat) else {
            return Task::none();
        };
        let pin = project.place_of_play();
        let known = project.empty_pad_at(pin.as_ref());
        let Some(id) = known.or_else(|| project.new_pad(pin)) else {
            return self.no_room();
        };
        seat.give_draft(project, id);
        self.open_pad(id)
    }

    fn ask_back(&mut self, id: u32) -> Task<Message> {
        let Some(project) = &self.project else {
            return Task::none();
        };
        let Some(both) = Both::of(&project.book, id) else {
            return Task::none();
        };
        if both.is_same() {
            self.tell(SAME, None);
            return focus(Paper::Pad(id).id());
        }
        if project.book.is_passage_changed(id) {
            return self.open_popup(Popup::Both(both));
        }
        self.put_back(id)
    }

    fn put_back(&mut self, id: u32) -> Task<Message> {
        let is_put = self.project.as_mut().is_some_and(|own| own.back_pad(id));
        if is_put {
            self.tell(BACK, Some(Command::Undo));
        }
        focus(Paper::Pad(id).id())
    }
}
