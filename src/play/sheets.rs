use super::Message;
use crate::app::{self, App};
use crate::kit::{Element, Look, SMALL, check, input, muted, scroll, text_button, wrapped};
use crate::view::popups::{line_of, sheet, title};
use iced::widget::{Id, column, container, row};
use iced::{Center, Fill, Right};
use quill_book::book::By;
use quill_book::mark::unmarked;
use quill_book::words::short;
use quill_book::{Degree, Mode};

const WISH: &str = "play wish";

fn about(mode: Mode) -> &'static str {
    match mode {
        Mode::Play => {
            "You write your character. The other side answers as its characters and then waits \
             for you."
        }
        Mode::Help => "You say what happens. The next passage is written for you to correct.",
        Mode::Alone => "Nothing is written for you, and there is no panel for it.",
    }
}

pub fn length(turns: Degree) -> &'static str {
    match turns {
        Degree::Low => "Short",
        Degree::Middle => "Middle",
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
        let forms = row![
            self.pick_button("Prose", !way.is_script, Message::Script(false)),
            self.pick_button("Chat", way.is_script, Message::Script(true)),
        ];
        let turns = Degree::ALL
            .map(|own| self.pick_button(length(own), own == way.turns, Message::Turns(own)));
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
        let form = "Prose has speech in quotation marks. Chat has what happens *between stars* \
                    and speech without marks.";
        let parts = column![
            title(style, "How this book is written"),
            line_of(style, "Written as", self.mode_row(way.mode)),
            about,
            line_of(style, "Style", forms.spacing(6)),
            faint(form),
            line_of(style, "Answers", row(turns).spacing(6)),
            line_of(style, "Adult stories", adult.spacing(6)),
            faint(adults),
            line_of(style, "Who writes", self.mind_name()),
        ];
        sheet(style, 520.0, parts)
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
