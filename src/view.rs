mod bar;
mod details;
pub mod idea;
pub mod list;
mod middle;
mod outline;
pub mod popups;
pub mod side;
mod start;
mod ties;
pub mod times;

pub use popups::found_row;

use crate::app::{App, Message};
use crate::kit::{Element, carry, filled, grip};
use crate::play;
use iced::widget::{column, container, opaque, row, space, stack};
use iced::{Fill, Length};

pub const BAR: &str = "bar";
pub const LIST_PANEL: &str = "list panel";
pub const MIDDLE: &str = "middle";
pub const SIDE: &str = "side panel";
pub const TOOLS: &str = "tools";
pub const STATUS: &str = "status";
pub const PRESS: &str = "press";

impl App {
    pub fn view(&self) -> Element<'_> {
        let style = self.style;
        let Some(project) = &self.project else {
            return self.framed(self.start_page());
        };
        if self.is_bare {
            return self.framed(self.page(project));
        }
        let mut parts = row![self.bar(project)];
        if self.settings.list.is_open {
            let width = self.settings.list.width;
            let list = container(self.list(project))
                .id(LIST_PANEL)
                .width(width)
                .height(Fill)
                .style(move |_| filled(style.sidebar));
            let edge = grip(style, width, false, Message::ListWidth);
            parts = parts.push(list).push(edge);
        }
        let middle = column![
            self.tools(project),
            self.centre(project),
            self.status(project)
        ];
        let middle = container(middle).id(MIDDLE).width(Fill).height(Fill);
        if !self.is_side_open() {
            return self.framed(parts.push(middle).into());
        }
        let is_card = self.is_card_open();
        let least = if is_card { 0.0 } else { play::LEAST };
        let width = self.settings.side.width.max(least);
        let side = if is_card {
            self.side(project)
        } else {
            self.play_panel(project)
        };
        let side = container(side)
            .id(SIDE)
            .width(width)
            .height(Fill)
            .style(move |_| filled(style.sidebar));
        let side = row![grip(style, width, true, Message::SideWidth), side];
        let parts = if self.is_narrow() {
            let over = row![space().width(Fill), opaque(side)];
            parts.push(stack![middle, over])
        } else {
            parts.push(middle).push(side)
        };
        self.framed(parts.into())
    }

    fn framed<'a>(&'a self, content: Element<'a>) -> Element<'a> {
        let style = self.style;
        let mut layers = stack![content];
        if let Some(popup) = &self.popup {
            layers = layers.push(self.popup(popup));
        }
        if let Some(told) = &self.told {
            layers = layers.push(self.told(told));
        }
        let whole = container(layers)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| filled(style.background));
        carry(style, whole, self.lifted_label(), Message::Lift(None))
    }
}
