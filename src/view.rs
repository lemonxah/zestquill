mod bar;
mod details;
mod finding;
pub mod idea;
pub mod list;
mod middle;
mod outline;
pub mod popups;
pub mod side;
mod start;
mod story;
mod ties;
pub mod times;

pub use popups::found_row;

use crate::app::project::Project;
use crate::app::{App, Message};
use crate::kit::{Element, Panel, aimed, carry, filled, grip, hushed};
use iced::widget::{column, container, opaque, row, space, stack};
use iced::{Fill, Length, Size, window};

pub const BAR: &str = "bar";
pub const LIST_PANEL: &str = "list panel";
pub const MIDDLE: &str = "middle";
pub const SIDE: &str = "side panel";
pub const PLAY: &str = "play panel";
pub const TOOLS: &str = "tools";
pub const STATUS: &str = "status";
pub const PRESS: &str = "press";

impl App {
    pub fn view(&self) -> Element<'_> {
        let style = self.style;
        let Some(project) = &self.project else {
            return self.framed(self.home, self.start_page());
        };
        if self.is_bare {
            return self.framed(self.home, self.writing(project));
        }
        let mut parts = row![self.bar(project)];
        if self.is_lore_open() {
            return self.framed(self.home, parts.push(self.lore_page()).into());
        }
        if self.settings.list.is_open {
            let width = self.settings.list.width;
            let list = container(self.list(project))
                .id(LIST_PANEL)
                .width(width)
                .height(Fill)
                .style(move |_| filled(style.sidebar));
            let edge = grip(style, width, Panel::Left, Message::ListWidth);
            parts = parts.push(list).push(edge);
        }
        let middle = column![
            self.tools(project),
            self.centre(project),
            self.status(project)
        ];
        let middle = container(middle).id(MIDDLE).width(Fill).height(Fill);
        let (is_card, is_play) = (self.is_card_open(), self.is_play_shown());
        let is_left = self.desk().is_play_left;
        let play = (is_play && is_left).then(|| {
            let width = self.settings.play_width.max(self.play_least());
            let play = self.docked(PLAY, width, self.play_docked(project, width));
            row![play, grip(style, width, Panel::Left, Message::PlayWidth)]
        });
        let side = (is_card || is_play && !is_left).then(|| {
            let least = if is_card { 0.0 } else { self.play_least() };
            let width = self.settings.side.width.max(least);
            let side = if is_card {
                self.side(project)
            } else {
                self.play_docked(project, width)
            };
            let side = self.docked(SIDE, width, side);
            row![grip(style, width, Panel::Right, Message::SideWidth), side]
        });
        let parts = if self.is_narrow() && (play.is_some() || side.is_some()) {
            let (play, side) = (play.map(opaque), side.map(opaque));
            let over = row![play, space().width(Fill), side];
            parts.push(stack![middle, over])
        } else {
            parts.push(play).push(middle).push(side)
        };
        self.framed(self.home, parts.into())
    }

    pub(crate) fn docked<'a>(
        &self,
        id: &'static str,
        width: f32,
        content: Element<'a>,
    ) -> Element<'a> {
        let style = self.style;
        container(content)
            .id(id)
            .width(width)
            .height(Fill)
            .style(move |_| filled(style.sidebar))
            .into()
    }

    fn play_docked<'a>(&'a self, project: &'a Project, width: f32) -> Element<'a> {
        let size = Size::new(width, self.size.height);
        self.play_panel(project, self.home, size)
    }

    pub(crate) fn framed<'a>(&'a self, window: window::Id, content: Element<'a>) -> Element<'a> {
        let style = self.style;
        let mut layers = stack![hushed(content, self.is_menu_in(window))];
        if let Some(popup) = self.popup.as_ref().filter(|_| self.popup_at == window) {
            layers = layers.push(self.popup(popup));
        }
        if let Some(told) = self.told.as_ref().filter(|told| told.at == window) {
            layers = layers.push(self.told(told));
        }
        let whole = container(layers)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| filled(style.background));
        let whole = carry(style, whole, self.lifted_label(), Message::Lift(None));
        aimed(whole, &self.aim)
    }
}
