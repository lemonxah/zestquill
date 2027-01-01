use super::Message;
use super::field::Field;
use crate::app::popup::Popup;
use crate::app::{self, App};
use crate::kit::{Element, Look, SMALL, calm, clipped, small, text_button, wrapped};
use crate::view::popups::{sheet, title};
use crate::view::side::field_style;
use iced::widget::text_editor::Action;
use iced::widget::{Id, column, container, row};
use iced::{Center, Fill, Task};
use quill_mate::{first_phrases, pattern, phrases};

pub const LIST: &str = "phrases to avoid";
const ROOM: f32 = 26.0;
const AROUND: f32 = 26.0;
const LEADING: f32 = 1.3;
const LEAST: f32 = 5.0;
const LONGEST: usize = 24_000;
pub const ABOUT: &str = "Phrases that stand in every second book. When an answer of the AI has one \
                         of them, that sentence is told anew, and if that fails twice, it is left \
                         out. Your own text is never changed. For all books.";
const HOW: &str = "One phrase on each line, in any form of the words: \u{201c}trace\u{201d} also \
                   finds \u{201c}traced\u{201d} and \u{201c}tracing\u{201d}. A name or anything \
                   else in between is written as XX or \u{2026}, and a / stands between words that \
                   mean the same: XX finger/hand traces YY\u{2019}s spine/back. An empty list \
                   switches it off.";

fn told(many: usize) -> String {
    match many {
        0 => "Off, the list is empty".into(),
        1 => "1 phrase".into(),
        many => format!("{many} phrases"),
    }
}

impl App {
    pub(super) fn open_avoided(&mut self) -> Task<app::Message> {
        self.fetch_avoided();
        self.partner.avoided = Field::new(&self.settings.avoided());
        self.open_popup(Popup::Avoid)
    }

    fn take_avoided(&mut self) {
        let text = self.partner.avoided.text();
        let text = text.trim_end();
        self.settings.avoided = (text != first_phrases()).then(|| text.to_owned());
    }

    pub(super) fn change_avoided(&mut self, action: Action) {
        let is_edit = self.partner.avoided.act(action);
        if is_edit && self.partner.avoided.text().len() > LONGEST {
            self.partner.avoided.back();
        }
        if is_edit {
            self.take_avoided();
        }
    }

    pub(super) fn reset_avoided(&mut self) {
        self.settings.avoided = None;
        self.partner.avoided = Field::new(&self.settings.avoided());
    }

    pub(crate) fn phrase_here(&self) -> Option<String> {
        let project = self.project.as_ref()?;
        let text = project.page_of(self.paper_in_use()).selected();
        let cast = &project.book.stage.cast;
        let names: Vec<&str> = cast.iter().map(|card| card.name.as_str()).collect();
        pattern(&text, &names)
    }

    pub(crate) fn avoid_here(&mut self) -> Task<app::Message> {
        let Some(phrase) = self.phrase_here() else {
            return Task::none();
        };
        self.fetch_avoided();
        let known = self.settings.avoided();
        if !known.lines().any(|line| line == phrase) {
            self.settings.avoided = Some(format!("{phrase}\n{known}").trim_end().to_owned());
        }
        self.open_avoided()
    }

    pub(super) fn avoid_row(&self) -> Element<'_> {
        let style = self.style;
        let many = told(phrases(&self.settings.avoided()));
        let open = Some(app::Message::Play(Message::Avoid));
        let open = text_button(style, "Edit the list", Look::Outlined, open);
        row![clipped(small(style, many).size(style.size)), open]
            .spacing(8)
            .align_y(Center)
            .into()
    }

    pub(crate) fn avoid_sheet(&self) -> Element<'_> {
        let style = self.style;
        let faint = |text: &'static str| {
            wrapped(style, text)
                .size(style.size * SMALL)
                .color(style.muted)
        };
        let line = style.size * LEADING;
        let room = self.size.height - style.size * AROUND;
        let rows = (room.min(style.size * ROOM) / line).floor().max(LEAST);
        let editor = iced::widget::text_editor(self.partner.avoided.content())
            .id(Id::new(LIST))
            .placeholder("XX finger traces YY\u{2019}s spine")
            .size(style.size)
            .font(style.font)
            .padding([6, 10])
            .line_height(LEADING)
            .height(rows * line + 12.0)
            .on_action(|action| app::Message::Play(Message::Avoided(action)))
            .style(move |_, status| field_style(style, status, false));
        let many = told(phrases(&self.partner.avoided.text()));
        let reset = self.settings.avoided.is_some();
        let reset = reset.then_some(app::Message::Play(Message::FirstAvoided));
        let buttons = row![
            container(small(style, many)).width(Fill),
            text_button(style, "Back to the first list", Look::Outlined, reset),
            text_button(style, "Done", Look::Primary, Some(app::Message::Close)),
        ];
        let parts = column![
            title(style, "Phrases to avoid"),
            faint(ABOUT),
            calm(editor),
            faint(HOW),
            buttons.spacing(8).align_y(Center),
        ];
        sheet(style, 560.0, parts.spacing(12))
    }
}
