use crate::app::command::Command;
use crate::app::project::{Project, Section};
use crate::app::{App, Message};
use crate::kit::{Element, filled, sized_button};
use crate::play;
use iced::widget::{column, container, mouse_area, space, tooltip};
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
            let hint = match own {
                Section::Pads => "Scratch pads (F7)",
                _ => own.name(),
            };
            let button = button(own.symbol(), hint, is_on, Message::Section(own));
            if self.lifted.is_some() && !is_on {
                mouse_area(button).on_enter(Message::Section(own)).into()
            } else {
                button
            }
        };
        let mut parts = column![].spacing(4).align_x(Center);
        for own in Section::ALL {
            parts = parts.push(section(own));
            if own == Section::Chapters {
                let is_on = self.is_play_shown() || self.is_play_own();
                let play = Message::Play(play::Message::Panel);
                parts = parts.push(button("message", "Role play (F8)", is_on, play));
            }
        }
        let seek = Message::Do(Command::Seek);
        let settings = Message::Do(Command::Settings);
        let parts = parts
            .push(space().height(Fill))
            .push(button("search", "Find anything (Ctrl+K)", false, seek))
            .push(section(Section::Export))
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
