use super::menu::{Aim, Deed};
use crate::app::fields::{Chosen, Key, note_mut};
use crate::app::popup::{Popup, Target};
use crate::app::project::Project;
use crate::app::{App, Message, focus};
use iced::Task;
use iced::widget::text_editor::Action;
use quill_book::lanes::{Spot, What};

impl Project {
    fn put_mark(&mut self, what: What, spot: Spot) {
        if !self.book.can_put(what, spot) {
            return;
        }
        match what {
            What::Event(id) => self.change_things(|book| book.put_event(id, spot)),
            What::Point(id) => self.change(|book| book.put_point(id, spot)),
        }
    }

    fn deed(&mut self, deed: Deed) -> Option<u32> {
        let mut new = None;
        self.change_things(|book| match deed {
            Deed::New(kind, spot) => new = Some(book.new_event(kind, spot)),
            Deed::Branch(event) => new = book.branch_off(event),
            Deed::Rank(event, kind) => {
                if let Some(note) = note_mut(book, event) {
                    (note.kind, note.is_own) = (kind, true);
                }
            }
            Deed::Touch(event, line, is_in) => {
                book.touch_line(event, line, is_in);
            }
            Deed::Leave(line, event, from) => {
                book.leave_at(line, event, from);
            }
            Deed::Join(line, event, to) => {
                book.join_at(line, event, to);
            }
            Deed::LeaveNowhere(line) => book.leave_nowhere(line),
            Deed::JoinNowhere(line) => book.join_nowhere(line),
            Deed::Idea(line, is_idea) => book.set_idea(line, is_idea),
        });
        new
    }
}

impl App {
    pub(super) fn put_lifted(&mut self, what: What, spot: Spot) {
        self.lifted = None;
        if let Some(project) = &mut self.project {
            project.put_mark(what, spot);
        }
    }

    pub(super) fn ask_lanes(&mut self, aim: Aim) -> Task<Message> {
        let Some(Popup::Menu(_, at)) = self.popup else {
            return Task::none();
        };
        self.open_popup(Popup::Menu(Target::Lanes(aim), at))
    }

    pub(super) fn follow_deed(&mut self, deed: Deed) -> Task<Message> {
        self.popup = None;
        let new = self.project.as_mut().and_then(|own| own.deed(deed));
        let Some(new) = new else {
            return Task::none();
        };
        self.choose(Chosen::Note(new));
        let all = Task::done(Message::Field(Key::Name, Action::SelectAll));
        focus(Key::Name.id()).chain(all)
    }
}
