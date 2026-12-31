use crate::app::command::Command;
use crate::app::project::{Project, Section};
use crate::app::{App, Message};
use crate::kit::{Element, filled, sized_button};
use iced::widget::{column, container, space, tooltip};
use iced::{Center, Fill};

impl App {
    pub(super) fn bar(&self, project: &Project) -> Element<'_> {
        let style = self.style;
        let button = |symbol: &str, hint: &'static str, is_on: bool, message: Message| {
            let side = tooltip::Position::Right;
            sized_button(style, symbol, 20.0, hint, is_on, Some(message), side)
        };
        let section = |own: Section| {
            let is_on = project.section == own && self.settings.list.is_open;
            button(own.symbol(), own.name(), is_on, Message::Section(own))
        };
        let mut parts = column![].spacing(4).align_x(Center);
        for own in Section::SHOWN {
            parts = parts.push(section(own));
        }
        let seek = Message::Do(Command::Seek);
        let settings = Message::Do(Command::Settings);
        let parts = parts
            .push(space().height(Fill))
            .push(button("search", "Find anything (Ctrl+K)", false, seek))
            .push(section(Section::Books))
            .push(button("settings", "Settings", false, settings));
        container(parts)
            .id(super::BAR)
            .center_x(48)
            .height(Fill)
            .padding([8, 0])
            .style(move |_| filled(style.background))
            .into()
    }
}
