use super::seat::{AsOf, Tab};
use crate::app::project::Project;
use crate::app::windows::{Pane, What, raise};
use crate::app::{App, Message, focus};
use crate::kit::{Element, GRIP, Panel, grip};
use crate::view::PLAY;
use iced::widget::{container, opaque, row, space, stack};
use iced::{Fill, Size, Task, window};

const LEAST_PAD: f32 = 320.0;

impl App {
    pub(crate) fn talk_pad(&self) -> Option<u32> {
        let desk = self.desk();
        let pad = desk.talk_pad?;
        let book = &self.project.as_ref()?.book;
        let mut slips = desk.slips.iter();
        let is_open = slips.any(|slip| slip.id == pad && slip.is_open);
        (is_open && book.pad(pad).is_some()).then_some(pad)
    }

    pub(crate) fn tab_in(&self, window: window::Id) -> Tab {
        let (Some(project), Some(seat)) = (&self.project, &self.partner.seat) else {
            return Tab::Story;
        };
        match self.what(window) {
            Some(What::Pad(_)) => Tab::Talk,
            _ => seat.tab(&project.book),
        }
    }

    pub(crate) fn has_talk(&self) -> bool {
        self.talk_pad().is_some() || self.tab_in(self.home) == Tab::Talk
    }

    pub(crate) fn pad_asked(&self) -> Option<u32> {
        let project = self.project.as_ref();
        self.talk_pad()
            .or_else(|| project.and_then(Project::pad_in_use))
    }

    pub(super) fn take_talk_home(&mut self) {
        if self.tab_in(self.home) == Tab::Talk {
            self.change_desk(|desk| desk.talk_pad = None);
        }
    }

    pub(super) fn turn_tab(&mut self, tab: Tab) -> Task<Message> {
        if let Some(seat) = &mut self.partner.seat {
            seat.tab = tab;
        }
        self.take_talk_home();
        self.to_panel(self.tab_in(self.home))
    }

    pub(super) fn lay_talk(&mut self, pad: Option<u32>) -> Task<Message> {
        self.change_desk(|desk| desk.talk_pad = pad);
        if pad.is_none() {
            return focus(self.first_field(self.here));
        }
        if let Some(seat) = &mut self.partner.seat {
            seat.tab = Tab::Story;
        }
        self.partner.look();
        self.to_panel(Tab::Talk)
    }

    fn show_talk(&mut self) -> Task<Message> {
        if let Some(What::Pad(pad)) = self.what(self.here) {
            return self.lay_talk(Some(pad));
        }
        if let Some(seat) = &mut self.partner.seat {
            seat.tab = Tab::Talk;
        }
        let shown = self.show_play();
        match self.window_of(What::Play) {
            Some(window) => Task::batch([shown, raise(window)]),
            None => shown,
        }
    }

    pub(crate) fn ask_here(&mut self) -> Task<Message> {
        let paper = self.paper_in_use();
        let project = self.project.as_ref();
        let text = project.map(|project| project.page_of(paper).selected());
        let text = text.filter(|text| !text.trim().is_empty());
        let shown = self.show_talk();
        if let (Some(project), Some(seat)) = (&mut self.project, &mut self.partner.seat) {
            seat.as_of = AsOf::Here;
            if let Some(text) = text {
                seat.quote(project, &text);
            }
        }
        shown
    }

    pub(crate) fn raise_home(&self) -> Task<Message> {
        if self.here == self.home {
            Task::none()
        } else {
            raise(self.home)
        }
    }

    pub(crate) fn pad_window<'a>(
        &'a self,
        project: &'a Project,
        pad: u32,
        pane: &Pane,
    ) -> Element<'a> {
        let style = self.style;
        let size = pane.size;
        let wide = self.settings.play_width.max(self.play_least());
        let least = LEAST_PAD * (style.size / 14.0).max(1.0);
        let (has_talk, is_narrow) = (self.talk_pad() == Some(pad), size.width - wide < least);
        let talk = || {
            let size = Size::new(wide, size.height);
            let talk = self.docked(PLAY, wide, self.play_panel(project, pane.id, size));
            row![grip(style, wide, Panel::Right, Message::PlayWidth), talk]
        };
        let left = if has_talk && !is_narrow {
            size.width - wide - GRIP
        } else {
            size.width
        };
        let own = self.pad_panel(project, pad, Size::new(left, size.height), true);
        let beside = (has_talk && !is_narrow).then(talk);
        let over = (has_talk && is_narrow).then(|| row![space().width(Fill), opaque(talk())]);
        stack![row![container(own).width(Fill), beside], over].into()
    }
}
