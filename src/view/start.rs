use crate::app::command::Command;
use crate::app::{App, Message};
use crate::kit::{Element, Look, heading, muted, scroll, symbol_button, text_button, wrapped};
use crate::settings::short_path;
use crate::symbols;
use iced::widget::{column, container, row, space, stack, svg};
use iced::{Center, Fill};

impl App {
    pub(super) fn start_page(&self) -> Element<'_> {
        let style = self.style;
        let settings = Some(Message::Do(Command::Settings));
        let settings = symbol_button(style, "settings", "Settings", false, settings);
        let button = |name: &'static str, look: Look, command: Command| {
            text_button(style, name, look, Some(Message::Do(command)))
        };
        let buttons = row![
            button("New book", Look::Primary, Command::NewBook),
            button("Open \u{2026}", Look::Outlined, Command::OpenOther),
            button("From a lore text", Look::Outlined, Command::LoreBook),
        ];
        let name = heading(style, "zestquill").size(style.size * 1.7);
        let title = row![
            svg(symbols::mark()).width(72).height(72),
            column![name, muted(style, crate::VERSION)],
            space().width(Fill),
            buttons.spacing(10),
        ]
        .spacing(16)
        .align_y(Center);
        let books: Element = if self.shelf.books.is_empty() {
            let home = self.settings.home(&self.dirs);
            let text = format!("No books yet. New ones are kept in {}.", short_path(&home));
            container(wrapped(style, text).color(style.muted))
                .padding([8, 8])
                .into()
        } else {
            self.book_rows()
        };
        let sheet = column![title, scroll(style, books).height(Fill)]
            .spacing(24)
            .max_width(720);
        let sheet = container(sheet)
            .center_x(Fill)
            .padding([36, 28])
            .height(Fill);
        let corner = container(settings).align_right(Fill).padding(8);
        stack![sheet, corner].into()
    }
}
