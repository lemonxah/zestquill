use super::seat::{Seat, Tab};
use super::{HEAD, Message};
use crate::app::project::Project;
use crate::app::windows::What;
use crate::app::{self, App};
use crate::kit::{
    Element, Look, ROW, Style, button_style, choice, fit, hinted, label, muted, symbol_button,
};
use iced::widget::{Row, button, column, container, row, space, tooltip};
use iced::{Center, Fill, border};
use quill_book::{Chat, Desk, Mode};

const DOT: f32 = 6.0;
const GAP: f32 = 4.0;
pub(super) const SIDE: f32 = 10.0;
const NEW: &str = "New chat";

#[derive(Clone)]
pub(super) struct Choice<T>(pub T, pub String);

impl<T> Choice<T> {
    pub fn fit(mut self, style: Style, wide: f32) -> Self {
        self.1 = fit(style, &self.1, wide - 2.0 * SIDE - style.size - 6.0);
        self
    }
}

impl<T: PartialEq> PartialEq for Choice<T> {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl<T> std::fmt::Display for Choice<T> {
    fn fmt(&self, text: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        text.write_str(&self.1)
    }
}

fn title(chat: &Chat) -> String {
    if chat.title.is_empty() {
        NEW.into()
    } else {
        chat.title.clone()
    }
}

impl App {
    pub(crate) fn way_button<'a>(&'a self, project: &'a Project) -> Element<'a> {
        let style = self.style;
        let name = muted(style, project.book.way.mode.name());
        let title = button(container(name).center_x(style.size * 5.5))
            .padding([5, 8])
            .on_press(app::Message::Play(Message::Way))
            .style(move |_, status| button_style(style, Look::Flat, status));
        let hint = "How this book is written";
        container(hinted(style, title, hint, tooltip::Position::Bottom))
            .center_x(Fill)
            .into()
    }

    pub(crate) fn play_tools(&self, is_own: bool) -> Row<'_, app::Message> {
        let style = self.style;
        let tool = |symbol: &str, hint: &'static str, is_on: bool, message: app::Message| {
            symbol_button(style, symbol, hint, is_on, Some(message))
        };
        let beside = app::Message::Beside(What::Play, !is_own);
        if is_own {
            return row![tool("app-window", "Back to the book", true, beside)];
        }
        let own = |message: Message| app::Message::Play(message);
        let side = "To the other side of the page";
        row![
            tool("arrow-left-right", side, false, own(Message::Side)),
            tool("app-window", "Own window", false, beside),
            tool("x", "Close (F8)", false, own(Message::Panel)),
        ]
    }

    fn tab_button<'a>(&self, seat: &Seat, tab: Tab, now: Tab, is_alone: bool) -> Element<'a> {
        let style = self.style;
        let (name, width, hint) = match tab {
            Tab::Story if is_alone => (
                "Story",
                4.3,
                "This book is written by you alone. The gear changes that",
            ),
            Tab::Story => ("Story", 4.3, "The turns of the chapter (Ctrl+Shift+Space)"),
            Tab::Talk => (
                "Side chat",
                6.2,
                "Questions about the story. Nothing of it gets into the book (Ctrl+Shift+Space)",
            ),
        };
        let is_busy = match tab {
            Tab::Story => seat.is_busy_at(Desk::Story),
            Tab::Talk => seat.is_talking(),
        };
        let has_dot = is_busy && tab != now;
        let dot = container(space()).width(DOT).height(DOT);
        let dot = dot.style(move |_| container::Style {
            background: has_dot.then_some(style.accent.into()),
            border: border::rounded(DOT / 2.0),
            ..container::Style::default()
        });
        let look = if tab == now {
            Look::Selected
        } else {
            Look::Flat
        };
        let is_possible = tab == Tab::Talk || !is_alone;
        let status = if is_possible {
            button::Status::Active
        } else {
            button::Status::Disabled
        };
        let colour = button_style(style, look, status).text_color;
        let name = row![label(style, name).color(colour), dot]
            .spacing(3)
            .align_y(Center);
        let message = is_possible.then_some(app::Message::Play(Message::Tab(tab)));
        let button = button(container(name).center_x(Fill))
            .padding([6, 0])
            .width((style.size * width).round())
            .on_press_maybe(message)
            .style(move |_, status| button_style(style, look, status));
        hinted(style, button, hint, tooltip::Position::Bottom)
    }

    fn story_choice<'a>(&'a self, project: &'a Project, wide: f32) -> Element<'a> {
        let book = &project.book;
        let chapters = book.chapters.iter();
        let chapters = chapters.map(|own| Choice(own.id, book.heading(own.id)));
        let chapters: Vec<Choice<u32>> = chapters.collect();
        let now = chapters.iter().find(|own| own.0 == book.now).cloned();
        let now = now.map(|own| own.fit(self.style, wide));
        choice(self.style, chapters, now, |own| {
            app::Message::Play(Message::Chapter(own.0))
        })
    }

    fn chat_choice<'a>(&'a self, project: &'a Project, seat: &'a Seat, wide: f32) -> Element<'a> {
        let style = self.style;
        let mut chats: Vec<&Chat> = project.book.chats.iter().collect();
        chats.sort_by_key(|chat| std::cmp::Reverse((chat.changed, chat.id)));
        let chats = chats.into_iter();
        let chats: Vec<Choice<u32>> = chats.map(|chat| Choice(chat.id, title(chat))).collect();
        let now = chats.iter().find(|own| Some(own.0) == seat.chat).cloned();
        let now = now.unwrap_or_else(|| Choice(0, NEW.into()));
        let now = now.fit(style, wide - GAP - 3.0 * ROW);
        let is_open = seat.chat.is_some();
        let tool = |symbol: &str, hint: &'static str, message: Message| {
            let message = is_open.then_some(app::Message::Play(message));
            symbol_button(style, symbol, hint, false, message)
        };
        let chats = choice(style, chats, Some(now), |own| {
            app::Message::Play(Message::Chat(Some(own.0)))
        });
        row![
            container(chats).width(Fill),
            space().width(GAP),
            tool("plus", "New side chat", Message::Chat(None)),
            tool("pencil", "Rename", Message::NameChat),
            tool("trash-2", "Delete", Message::RemoveChat),
        ]
        .align_y(Center)
        .into()
    }

    pub(super) fn play_head<'a>(
        &'a self,
        project: &'a Project,
        seat: &'a Seat,
        wide: f32,
        tools: Row<'a, app::Message>,
    ) -> Element<'a> {
        let style = self.style;
        let now = seat.tab(&project.book);
        let is_alone = project.book.way.mode == Mode::Alone;
        let way = Some(app::Message::Play(Message::Way));
        let way = symbol_button(style, "settings", "How this book is written", false, way);
        let first = row![
            self.tab_button(seat, Tab::Story, now, is_alone),
            self.tab_button(seat, Tab::Talk, now, is_alone),
            space().width(Fill),
            way,
            tools,
        ];
        let second = match now {
            Tab::Story => self.story_choice(project, wide - 2.0 * SIDE),
            Tab::Talk => self.chat_choice(project, seat, wide - 2.0 * SIDE),
        };
        let second = container(second).center_y((style.size * 1.3 + 12.0).max(32.0).ceil());
        column![first.align_y(Center), second.id(HEAD)]
            .spacing(4)
            .padding([6.0, SIDE])
            .into()
    }
}
