use super::{Message, lengths};
use crate::app::{self, App};
use crate::kit::{Element, Look, SMALL, check, input, muted, scroll, text_button, wrapped};
use crate::view::popups::{line_of, sheet, title};
use iced::widget::{Id, column, container, row};
use iced::{Center, Fill, Right};
use quill_book::book::By;
use quill_book::mark::unmarked;
use quill_book::words::short;
use quill_book::{Degree, Mode};

const AROUND: f32 = 9.0;
const LEAST: f32 = 12.0;
const WISH: &str = "play wish";
pub const STYLES: &str = "Story: Jem opens the door. \u{201c}Is anyone here?\u{201d}\n\
                          Script: Jem: *opens the door* Is anyone here?";
const STYLE_NOTE: &str = "In a role play, this decides how the AI writes its answers. Your own \
                          text stays as you typed it, and what is already in the book does not \
                          change.";

const STAYS: &str = "Stay in the scene: the AI goes on with the scene step by step. It leaves out \
                     the plot, does not jump ahead in time and does not end the scene. You end it \
                     with your own text or a wish, for example \u{201c}the next morning\u{201d}. \
                     For all books with adult stories on.";

fn about(mode: Mode) -> &'static str {
    match mode {
        Mode::Play => {
            "You write your character. The other side answers as its characters and then waits \
             for you."
        }
        Mode::Help => "You say what happens. The next passage is written for you to correct.",
        Mode::Alone => {
            "Nothing is written for you. The panel (F8) has only the side chat, for questions \
             about the story."
        }
    }
}

pub fn length(turns: Degree) -> &'static str {
    match turns {
        Degree::Low => "Short",
        Degree::Middle => "Medium",
        Degree::High => "Long",
    }
}

impl App {
    fn pick_button(&self, name: &'static str, is_on: bool, message: Message) -> Element<'_> {
        let look = if is_on {
            Look::Selected
        } else {
            Look::Outlined
        };
        let message = Some(app::Message::Play(message));
        text_button(self.style, name, look, message).into()
    }

    pub(crate) fn mode_row(&self, now: Mode) -> Element<'_> {
        let modes =
            Mode::ALL.map(|mode| self.pick_button(mode.name(), mode == now, Message::Mode(mode)));
        row(modes).spacing(6).into()
    }

    pub(crate) fn way_sheet(&self) -> Element<'_> {
        let style = self.style;
        let book = self.project.as_ref().map(|project| &project.book);
        let way = book.map(|book| book.way).unwrap_or_default();
        let is_adult = book.is_some_and(|book| book.is_adult);
        let is_for_adults = book.is_some_and(|book| book.genre.is_for_adults());
        let faint = |text: &'static str| {
            wrapped(style, text)
                .size(style.size * SMALL)
                .color(style.muted)
        };
        let about = container(faint(about(way.mode))).height(style.size * SMALL * 2.8);
        let form = |name: &'static str, is_script: bool| {
            let look = if way.is_script == is_script {
                Look::Selected
            } else {
                Look::Outlined
            };
            let message = (way.mode == Mode::Play).then_some(Message::Script(is_script));
            text_button(style, name, look, message.map(app::Message::Play))
        };
        let forms = row![form("Story", false), form("Script", true)];
        let adult_on = (is_adult || is_for_adults).then_some(Message::Adult(true));
        let adult_on = adult_on.map(app::Message::Play);
        let look = if is_adult {
            Look::Selected
        } else {
            Look::Outlined
        };
        let adult = row![
            self.pick_button("Off", !is_adult, Message::Adult(false)),
            text_button(style, "On", look, adult_on),
        ];
        let adults = "On: violence and sex between adults are told openly. The readers have to be \
                      adults, see \u{201c}Idea and storyline\u{201d}. Two limits always hold: \
                      nobody under 18, or described as or acting like a child, is part of anything \
                      sexual, and nothing sexual is told about real people.";
        let is_staying = self.settings.is_staying;
        let stay = [("Follow the story", false), ("Stay in the scene", true)];
        let stay = stay.map(|(name, is_on)| -> Element<'_> {
            let look = if is_staying == is_on {
                Look::Selected
            } else {
                Look::Outlined
            };
            let message = is_adult.then_some(Message::Stay(is_on));
            text_button(style, name, look, message.map(app::Message::Play)).into()
        });
        let parts = column![
            line_of(style, "Written as", self.mode_row(way.mode)),
            about,
            line_of(style, "Style", forms.spacing(6)),
            faint(STYLES),
            faint(STYLE_NOTE),
            line_of(style, "Length of answers", self.length_rows(way.turns)),
            wrapped(style, lengths::hint())
                .size(style.size * SMALL)
                .color(style.muted),
            line_of(style, "Adult stories", adult.spacing(6)),
            faint(adults),
            line_of(style, "Sex scenes", row(stay).spacing(6)),
            faint(STAYS),
            line_of(style, "Who writes", self.mind_name()),
        ];
        let room = (self.size.height - style.size * AROUND).max(style.size * LEAST);
        let parts = container(scroll(style, parts.spacing(12))).max_height(room);
        let name = title(style, "How this book is written");
        sheet(style, 520.0, column![name, parts])
    }

    pub(crate) fn again_sheet<'a>(&'a self, ids: &'a [u32], wish: &'a str) -> Element<'a> {
        let style = self.style;
        let project = self.project.as_ref();
        let pieces = project.map(|project| {
            let book = &project.book;
            book.pieces[book.range(book.now)].iter()
        });
        let pieces = pieces.into_iter().flatten();
        let rows = pieces.filter(|piece| piece.by == By::Mate).map(|piece| {
            let id = piece.id;
            let text = short(&unmarked(&piece.text), 72);
            check(style, text, ids.contains(&id), move |is_on| {
                app::Message::Play(Message::Pick(id, is_on))
            })
        });
        let rows = scroll(style, column(rows).spacing(8).width(Fill)).height(style.size * 18.0);
        let hint = "What should be different (may stay empty)";
        let send = app::Message::Play(Message::AskSeveral);
        let wish = input(style, Id::new(WISH), hint, wish, |text| {
            app::Message::Play(Message::Wish(text))
        });
        let has_mind = self.partner.mind(&self.settings).is_some();
        let message = (has_mind && !ids.is_empty()).then_some(send.clone());
        let wish = wish.on_submit_maybe(message.clone());
        let count = match ids.len() {
            1 => "1 answer".to_owned(),
            many => format!("{many} answers"),
        };
        let buttons = row![
            container(muted(style, count)).width(Fill),
            text_button(style, "Cancel", Look::Outlined, Some(app::Message::Close)),
            text_button(style, "Write again", Look::Primary, message),
        ];
        let about = "Each one is written anew in its own place, one after the other. The versions \
                     that are there stay.";
        let parts = column![
            title(style, "Write answers again"),
            wrapped(style, about)
                .size(style.size * SMALL)
                .color(style.muted),
            rows,
            wish,
            container(buttons.spacing(8).align_y(Center)).align_x(Right),
        ];
        sheet(style, 560.0, parts)
    }
}
