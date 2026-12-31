mod both;
mod open;
mod panel;
mod pinned;
mod take;

pub use both::Both;
pub use open::Open;
pub use take::Take;

use crate::app::command::Command;
use crate::app::popup::{Named, Popup, line_id};
use crate::app::project::Project;
use crate::app::windows::{What, raise};
use crate::app::{App, Line, Message, PAGE, focus};
use crate::settings::{Slip, Split};
use iced::Task;
use iced::widget::Id;
use quill_book::{Desk, Mode, Pin};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Paper {
    #[default]
    Page,
    Pad(u32),
}

impl Paper {
    pub fn id(self) -> Id {
        match self {
            Self::Page => Id::new(PAGE),
            Self::Pad(id) => Id::from(format!("pad {id}")),
        }
    }

    pub fn hits(self) -> Id {
        Id::from(format!("hits {self:?}"))
    }

    pub fn line(self, line: Line) -> Id {
        match self {
            Self::Page => line_id(line),
            Self::Pad(id) => Id::from(format!("{line:?} {id}")),
        }
    }
}

impl App {
    pub fn paper_in_use(&self) -> Paper {
        let pad = match self.what(self.here) {
            Some(What::Pad(id)) => Some(id),
            Some(What::Play) => None,
            None => self.project.as_ref().and_then(Project::pad_in_use),
        };
        pad.map_or(Paper::Page, Paper::Pad)
    }

    pub(crate) fn turn_to(&mut self, paper: Paper) {
        let is_home = self.here == self.home;
        if let Some(project) = self.project.as_mut().filter(|_| is_home) {
            project.is_on_pad = paper != Paper::Page;
        }
    }

    pub(crate) fn keep_pads(&mut self) {
        let desk = self.desk();
        let Some(project) = &mut self.project else {
            return;
        };
        let own = desk.slips.iter().filter(|slip| slip.is_open);
        let own = own.map(|slip| slip.id).chain(project.pad_shown());
        let own: Vec<u32> = own.collect();
        project.lay_out(&own);
        project.mark_pins(&own);
        let own = (project.pad, project.has_pad);
        if (desk.pad, desk.has_pad) != own {
            self.change_desk(|desk| (desk.pad, desk.has_pad) = own);
        }
    }

    pub(crate) fn change_slip(&mut self, id: u32, change: impl FnOnce(&mut Slip)) {
        self.change_desk(|desk| {
            let empty = Slip {
                id,
                ..Slip::default()
            };
            let known = desk.slips.iter().position(|slip| slip.id == id);
            let place = known.unwrap_or(desk.slips.len());
            if known.is_none() {
                desk.slips.push(empty.clone());
            }
            change(&mut desk.slips[place]);
            if desk.slips[place] == empty {
                desk.slips.remove(place);
            }
        });
    }

    pub(crate) fn open_pad(&mut self, id: u32) -> Task<Message> {
        if let Some(window) = self.window_of(What::Pad(id)) {
            return Task::batch([raise(window), focus(Paper::Pad(id).id())]);
        }
        let desk = self.desk();
        let known = desk.slips.iter().find(|slip| slip.id == id);
        let is_own = known.map_or(self.settings.pads.is_own, |slip| slip.place.is_own);
        self.lay_pad(id, is_own)
    }

    pub(crate) fn lay_pad(&mut self, id: u32, is_own: bool) -> Task<Message> {
        self.change_slip(id, |slip| {
            (slip.is_open, slip.place.is_own) = (is_own, is_own);
        });
        let is_narrow = self.is_narrow();
        let Some(project) = &mut self.project else {
            return Task::none();
        };
        if is_own {
            project.has_pad &= project.pad != id;
            if !project.has_pad {
                project.pad = id;
            }
            return Task::none();
        }
        project.show_pad(id);
        if is_narrow {
            (self.settings.is_play, self.settings.side.is_open) = (false, false);
        }
        if project.split != Split::Whole {
            project.look_at_pin(id);
        }
        Task::batch([self.raise_home(), focus(Paper::Pad(id).id())])
    }

    fn new_pad(&mut self, pin: Option<Pin>) -> Task<Message> {
        let new = self.project.as_mut().map(|project| project.new_pad(pin));
        match new {
            Some(Some(id)) => self.lay_pad(id, self.settings.pads.is_own),
            Some(None) => self.no_room(),
            None => Task::none(),
        }
    }

    fn no_room(&mut self) -> Task<Message> {
        let text = "There is no room for another scratch pad in this book.";
        self.tell(text, None);
        Task::none()
    }

    pub(crate) fn close_pad(&mut self, id: u32) -> Task<Message> {
        if self.window_of(What::Pad(id)).is_some() {
            self.change_slip(id, |slip| slip.is_open = false);
        } else if let Some(project) = &mut self.project {
            project.has_pad = false;
        }
        self.here = self.home;
        focus(self.paper_in_use().id())
    }

    fn turn_pads(&mut self) -> Task<Message> {
        if let Some(What::Pad(_)) = self.what(self.here) {
            return Task::batch([raise(self.home), focus(PAGE)]);
        }
        let Some(project) = &mut self.project else {
            return Task::none();
        };
        if let Some(id) = project.pad_shown() {
            return self.close_pad(id);
        }
        let newest = project.book.pads.iter().max_by_key(|pad| pad.changed);
        let last = project.book.pad(project.pad).or(newest);
        match last.map(|pad| pad.id) {
            Some(id) => self.open_pad(id),
            None => {
                let pin = project.pin_here();
                self.new_pad(pin)
            }
        }
    }

    pub(crate) fn can_send(&self, id: u32) -> bool {
        let (Some(project), Some(seat)) = (&self.project, &self.partner.seat) else {
            return false;
        };
        let has_text = project.book.pad(id).is_some_and(|pad| !pad.is_empty());
        has_text
            && !project.is_waiting
            && !seat.is_busy_at(Desk::Story)
            && project.book.way.mode != Mode::Alone
            && self.partner.mind(&self.settings).is_some()
    }

    pub(crate) fn follow_pads(&mut self, command: Command) -> Task<Message> {
        let paper = self.paper_in_use();
        let Some(project) = &mut self.project else {
            return Task::none();
        };
        match command {
            Command::Pads => return self.turn_pads(),
            Command::Take(take) => return self.follow_take(take),
            Command::NewPad => {
                let pin = project.pin_here();
                return self.new_pad(pin);
            }
            Command::PadHere(is_after) => {
                let pin = project.pin_beside(is_after);
                return self.new_pad(pin);
            }
            Command::OpenPad(id) => return self.open_pad(id),
            Command::ClosePad(id) => return self.close_pad(id),
            Command::NamePad(id) => {
                let name = project.book.pad(id).map(|pad| pad.name.clone());
                let name = name.unwrap_or_default();
                return self.open_popup(Popup::Name(Named::Pad(id), name));
            }
            Command::PutPad(id) => {
                if project.put_pad(id) {
                    let text = "The text was put into the book.";
                    self.tell(text, Some(Command::Undo));
                }
                return focus(Paper::Pad(id).id());
            }
            Command::SendPad(id) => {
                if !self.can_send(id) {
                    return Task::none();
                }
                let Some(pad) = self.project.as_ref().and_then(|own| own.book.pad(id)) else {
                    return Task::none();
                };
                let (pin, text) = (pad.pin.clone(), pad.text.clone());
                return self.play_from(pin.as_ref(), Some(id), &text);
            }
            Command::CopyPad(id) => {
                let text = project.copy_pad(id);
                self.tell("The text of the pad was copied.", None);
                return iced::clipboard::write(text);
            }
            Command::EmptyPad(id) => {
                project.empty_pad(id);
                self.tell("The pad was emptied.", Some(Command::UndoPad(id)));
                return focus(Paper::Pad(id).id());
            }
            Command::UndoPad(id) => project.undo_pad(id),
            Command::RemovePad(id) => {
                let name = project.remove_pad(id);
                let text = format!("\u{201c}{name}\u{201d} was deleted.");
                self.tell(text, Some(Command::Undo));
                return focus(self.paper_in_use().id());
            }
            Command::ShowPin(id) => {
                project.show_book();
                project.look_at_pin(id);
                return self.show_home();
            }
            Command::MovePin(id) => {
                project.move_pin(id);
                return self.show_home();
            }
            Command::PinToEnd(id) => project.set_pin(id, None),
            Command::SplitPads(split) => {
                self.settings.pads.split = split;
                project.split = split;
                if split != Split::Whole {
                    project.look_at_pin(project.pad);
                }
            }
            Command::CopyText => {
                let text = project.copy_selected(paper);
                return iced::clipboard::write(text);
            }
            _ => {}
        }
        Task::none()
    }

    fn show_home(&self) -> Task<Message> {
        if self.here == self.home {
            focus(self.paper_in_use().id())
        } else {
            raise(self.home)
        }
    }

    pub(crate) fn split_at(&mut self, part: f32) {
        let part = part.clamp(0.2, 0.85);
        match self.settings.pads.split {
            Split::Whole => {}
            Split::Below => self.settings.pads.below = part,
            Split::Beside => self.settings.pads.beside = part,
        }
    }
}
