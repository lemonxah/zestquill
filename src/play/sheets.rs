use super::{Message, avoid, lengths, plan};
use crate::app::{self, App};
use crate::kit::{Element, Look, SMALL, check, input, muted, scroll, text_button, wrapped};
use crate::view::popups::{line_of, sheet, title};
use iced::widget::{Id, column, container, row};
use iced::{Center, Fill, Right};
use quill_book::book::By;
use quill_book::mark::unmarked;
use quill_book::words::short;
use quill_book::{Degree, Guests, Mode};

const AROUND: f32 = 9.0;
const LEAST: f32 = 12.0;
const WISH: &str = "play wish";
const STYLES: &str = "Story: Jem opens the door. \u{201c}Is anyone here?\u{201d}\n\
                          Script: Jem: *opens the door* Is anyone here?";
const STYLE_NOTE: &str = "In a role play, this decides how the AI writes its answers. The words \
                          of your own text stay as you typed them, and what is already in the \
                          book does not change.";

const STAYS: &str = "Stay in the scene: a sex scene goes on step by step until you end it, with \
                     your own text or a wish such as \u{201c}the next morning\u{201d}. The AI \
                     leaves out the plot and does not jump ahead in time. It does not begin such \
                     a scene by itself either. For all books with adult stories on.";

const NOTES: &str = "By itself: the AI reads what you and it have written and fills in \
                     characters, relationships, places, things, history, rules, languages and \
                     events. It starts when nothing was typed for 20 seconds. What you wrote on \
                     a page yourself stays. For all books.";

pub const GUESTS: &str = "How often the AI brings in somebody who is not in the scene, known or \
                          new: seldom in about 1 of 20 answers, sometimes in 1 of 8, often in 1 \
                          of 3. With \u{201c}Never\u{201d} only you bring people in. Nobody comes \
                          into a sex scene that is kept.";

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

fn open_name(openness: Degree) -> &'static str {
    match openness {
        Degree::Low => "Hinted",
        Degree::Middle => "Like the text",
        Degree::High => "Every detail",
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
    pub(super) fn pick_button(
        &self,
        name: &'static str,
        is_on: bool,
        message: Message,
    ) -> Element<'_> {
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

    pub(super) fn guest_row(&self, now: Guests, is_play: bool) -> Element<'_> {
        let all = Guests::ALL.map(|own| -> Element<'_> {
            let look = if own == now {
                Look::Selected
            } else {
                Look::Outlined
            };
            let message = is_play.then_some(app::Message::Play(Message::Guests(own)));
            text_button(self.style, own.name(), look, message).into()
        });
        row(all).spacing(6).into()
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
        let is_staying = self.settings.is_scene_kept;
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
        let openness = self.settings.openness;
        let open = Degree::ALL.map(|own| -> Element<'_> {
            let look = if own == openness {
                Look::Selected
            } else {
                Look::Outlined
            };
            let message = is_adult.then_some(app::Message::Play(Message::Open(own)));
            text_button(style, open_name(own), look, message).into()
        });
        let is_noting = self.settings.is_noting;
        let notes = row![
            self.pick_button("By itself", is_noting, Message::Noting(true)),
            self.pick_button("Off", !is_noting, Message::Noting(false)),
        ];
        let notes = notes.spacing(6);
        let parts = column![
            line_of(style, "Written as", self.mode_row(way.mode)),
            about,
            line_of(style, "Who writes", self.mind_name()),
            self.private_part(book.is_some_and(|book| book.is_private)),
            line_of(style, "Style", forms.spacing(6)),
            faint(STYLES),
            faint(STYLE_NOTE),
            line_of(
                style,
                "New people",
                self.guest_row(way.guests, way.mode == Mode::Play)
            ),
            faint(GUESTS),
            line_of(style, "Length of answers", self.length_rows(way.turns)),
            wrapped(style, lengths::hint())
                .size(style.size * SMALL)
                .color(style.muted),
            line_of(style, "Pace", self.pace_row(book)),
            line_of(style, "Planned length", self.plan_row(book)),
            muted(style, plan::page_now(book)).size(style.size * SMALL),
            faint(plan::PACES),
            line_of(style, "Adult stories", adult.spacing(6)),
            faint(adults),
            line_of(style, "Sex scenes", row(stay).spacing(6)),
            line_of(style, "How they are told", row(open).spacing(6)),
            faint(STAYS),
            line_of(style, "Phrases to avoid", self.avoid_row()),
            faint(avoid::ABOUT),
            line_of(style, "Take notes", notes),
            faint(NOTES),
        ];
        let room = (self.size.height - style.size * AROUND).max(style.size * LEAST);
        let parts = parts.spacing(12).padding(iced::Padding {
            right: 16.0,
            ..iced::Padding::ZERO
        });
        let parts = container(scroll(style, parts)).max_height(room);
        let name = title(style, "How this book is written");
        sheet(style, 560.0, column![name, parts])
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
        let has_mind = self.has_writer();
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
