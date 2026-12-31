use super::minds::Need;
use super::seat::Seat;
use super::sheets::length;
use super::{DRAFT, FOOT, Message, NEAR, TURNS};
use crate::app::project::Project;
use crate::app::windows::What;
use crate::app::{self, App};
use crate::kit::{
    Element, Look, SMALL, button_style, calm, choice, clipped, fade, heading, hinted, line, muted,
    scroll, small, symbol_button, text_button, wrapped,
};
use crate::view::side::field_style;
use iced::keyboard::key::{Key, Named};
use iced::widget::text::Wrapping;
use iced::widget::text_editor::{self, Binding, KeyPress};
use iced::widget::{
    Id, Row, button, column, container, keyed_column, row, scrollable, space, tooltip,
};
use iced::{Center, Color, Fill, Size};
use quill_book::genre::GUIDES;
use quill_book::{By, Degree, Mode, Owner};

const LINES: f32 = 5.0;
const DRAFT_PART: f32 = 0.22;
const MEASURE: f32 = 50.0;
const START: [(&str, &str); 4] = [
    ("You play", "Jem, 26, carries letters"),
    ("The other side plays", "Mara, 51, keeps the inn"),
    ("Others who are there", "One in each line, or nobody"),
    ("Where and when", "An inn at the ford, rain"),
];

#[derive(Clone, PartialEq)]
struct Entry<T>(T, String);

impl<T> std::fmt::Display for Entry<T> {
    fn fmt(&self, text: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        text.write_str(&self.1)
    }
}

fn start_id(place: usize) -> Id {
    Id::from(format!("play start {place}"))
}

fn bound(press: KeyPress, is_draft: bool) -> Option<Binding<app::Message>> {
    let has_focus = matches!(press.status, text_editor::Status::Focused { .. });
    let keys = press.modifiers;
    let own = |message| Some(Binding::Custom(app::Message::Play(message)));
    match press.key {
        _ if !has_focus => return None,
        Key::Named(Named::Tab) => {
            return Some(Binding::Custom(app::Message::Next(keys.shift())));
        }
        Key::Named(Named::Enter) if is_draft && !keys.shift() => return own(Message::Enter),
        _ => {}
    }
    let letter = press.key.to_latin(press.physical_key);
    if is_draft && letter == Some('z') && keys.command() && !keys.shift() {
        return own(Message::Back);
    }
    Binding::from_key_press(press)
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

    pub(crate) fn play_panel<'a>(
        &'a self,
        project: &'a Project,
        size: Size,
        tools: Row<'a, app::Message>,
    ) -> Element<'a> {
        let style = self.style;
        let Some(seat) = &self.partner.seat else {
            return space().into();
        };
        let body = if seat.is_start(&project.book) {
            self.play_start(project, seat)
        } else {
            self.play_turns(project, seat)
        };
        column![
            self.play_head(project, tools),
            body,
            line(style),
            self.play_foot(project, seat, size)
        ]
        .into()
    }

    fn play_head<'a>(&'a self, project: &'a Project, tools: Row<'a, app::Message>) -> Element<'a> {
        let style = self.style;
        let book = &project.book;
        let chapters = book.chapters.iter();
        let chapters = chapters.map(|own| Entry(own.id, book.heading(own.id)));
        let chapters: Vec<Entry<u32>> = chapters.collect();
        let now = chapters.iter().find(|own| own.0 == book.now).cloned();
        let chapters = choice(style, chapters, now, |own| {
            app::Message::Play(Message::Chapter(own.0))
        });
        let way = Some(app::Message::Play(Message::Way));
        let way = symbol_button(style, "settings", "How this book is written", false, way);
        row![container(chapters).width(Fill), way, tools]
            .spacing(4)
            .align_y(Center)
            .padding([6, 10])
            .into()
    }

    fn play_start<'a>(&'a self, project: &'a Project, seat: &'a Seat) -> Element<'a> {
        let style = self.style;
        let about = "One line is enough for each, for example \u{201c}Jem, 26, carries \
                     letters\u{201d}. The name of a card from \u{201c}Characters\u{201d} is \
                     enough as well. What stays empty is thought up.";
        let about = wrapped(style, about)
            .size(style.size * SMALL)
            .color(style.muted);
        let mut parts = column![heading(style, "The play begins"), about].spacing(12);
        for (place, (title, hint)) in START.into_iter().enumerate() {
            let editor = iced::widget::text_editor(seat.start[place].content())
                .id(start_id(place))
                .placeholder(hint)
                .size(style.size)
                .font(style.font)
                .padding([6, 10])
                .on_action(move |action| app::Message::Play(Message::Start(place, action)))
                .key_binding(|press| bound(press, false))
                .style(move |_, status| field_style(style, status, false));
            parts = parts.push(column![small(style, title), calm(editor)].spacing(4));
        }
        if project.book.genre.main.is_empty() {
            let names = GUIDES.iter().map(|(name, _)| (*name).to_owned()).collect();
            let genre = choice(style, names, None::<String>, |name| {
                app::Message::Genre(0, name)
            });
            parts = parts.push(column![small(style, "Genre"), genre].spacing(4));
        }
        let parts = parts.padding([6, 14]).max_width(style.size * MEASURE);
        scroll(style, container(parts).center_x(Fill))
            .height(Fill)
            .into()
    }

    fn play_turns<'a>(&'a self, project: &'a Project, seat: &'a Seat) -> Element<'a> {
        let style = self.style;
        let book = &project.book;
        let is_help = book.way.mode == Mode::Help;
        let has_mind = self.partner.mind(&self.settings).is_some();
        let own = book.pieces[book.range(book.now)].iter();
        let own = own.filter(|piece| !piece.is_out && (!is_help || piece.by == By::Mate));
        let own: Vec<_> = own.collect();
        let from = own.len().saturating_sub(seat.many);
        let mut rows: Vec<(u32, Element)> = Vec::new();
        if from > 0 {
            let earlier = Some(app::Message::Play(Message::Earlier));
            let earlier = text_button(style, "Earlier turns", Look::Flat, earlier);
            rows.push((0, container(earlier).center_x(Fill).into()));
        }
        let turns = own[from..].iter();
        rows.extend(turns.map(|piece| (piece.id, self.turn(project, seat, piece, has_mind))));
        if seat.is_answering() {
            rows.push((u32::MAX, self.coming_turn(project, seat)));
        }
        if rows.is_empty() {
            let text = if is_help {
                "Write on the page, or say below what happens next. What is written for you comes \
                 here and onto the page."
            } else {
                "The turns of this chapter come here. They are the text of the page."
            };
            let text = wrapped(style, text).color(style.muted);
            rows.push((0, container(text).padding([8, 10]).into()));
        }
        let turns = keyed_column(rows).spacing(10).padding([6, 10]);
        let turns = turns.max_width(style.size * MEASURE);
        scroll(style, container(turns).center_x(Fill))
            .id(TURNS)
            .on_scroll(|seen: scrollable::Viewport| {
                let (offset, view) = (seen.absolute_offset().y, seen.bounds().height);
                let is_near = offset + view + NEAR >= seen.content_bounds().height;
                app::Message::Play(Message::At(offset, is_near))
            })
            .height(Fill)
            .into()
    }

    fn play_stand<'a>(&'a self, seat: &'a Seat) -> Element<'a> {
        let style = self.style;
        let open = |name: &'static str| {
            let message = Some(app::Message::Play(Message::Minds));
            text_button(style, name, Look::Outlined, message)
        };
        let need = self.partner.need(&self.settings);
        let (text, colour, button) = match (need, &seat.trouble, seat.stand()) {
            (Some(Need::Program), ..) => {
                let text = "The program \u{201c}ollama\u{201d} is missing. Install the package.";
                (text.to_owned(), style.warning, None)
            }
            (Some(Need::Coming(mind, percent)), ..) => {
                let text = format!("{} is downloaded: {percent} %", mind.entry().name);
                (text, style.text, Some(open("Show")))
            }
            (Some(Need::Mind), ..) => {
                let text = "There is no model on this computer yet that could answer.";
                (text.to_owned(), style.warning, Some(open("Get one")))
            }
            (None, _, Some(stand)) => (stand, style.text, None),
            (None, Some(trouble), None) => (trouble.clone(), style.warning, None),
            (None, None, None) => {
                let mind = self.partner.mind(&self.settings);
                let name = mind.map_or("", |mind| mind.entry().name);
                (format!("{name}, on this computer"), style.muted, None)
            }
        };
        let text = small(style, text)
            .color(colour)
            .wrapping(Wrapping::WordOrGlyph);
        let mut parts = row![clipped(text)].spacing(8).align_y(Center);
        if let Some(button) = button {
            parts = parts.push(button);
        }
        container(parts)
            .center_y((style.size * SMALL * 2.7).max(32.0))
            .clip(true)
            .into()
    }

    fn play_hint(&self, project: &Project, seat: &Seat) -> String {
        if seat.is_start(&project.book) {
            return "How it begins: your first lines. Left empty, the other side begins.".into();
        }
        if project.book.way.mode == Mode::Help {
            return "What happens next? Left empty, the text goes on by itself.".into();
        }
        let own = project.book.stage.of(Owner::Writer).next();
        let name = own.map_or("your character", |card| card.name.as_str());
        format!(
            "Write for {name}. Enter sends, Shift+Enter starts a new line. A wish in brackets at \
             the end stays out of the book."
        )
    }

    fn play_foot<'a>(&'a self, project: &'a Project, seat: &'a Seat, size: Size) -> Element<'a> {
        let style = self.style;
        let way = project.book.way;
        let least = style.size * 1.3 * LINES + 14.0;
        let height = (size.height * DRAFT_PART).max(least).round();
        let field = iced::widget::text_editor(seat.draft.content())
            .id(DRAFT)
            .placeholder(self.play_hint(project, seat))
            .size(style.size)
            .font(style.font)
            .padding([6, 10])
            .height(height)
            .on_action(|action| app::Message::Play(Message::Draft(action)))
            .key_binding(|press| bound(press, true))
            .style(move |_, status| field_style(style, status, false));
        let forms = [false, true].map(|own| {
            let name = if own { "Chat" } else { "Prose" };
            Entry(own, name.into())
        });
        let form = forms.iter().find(|own| own.0 == way.is_script).cloned();
        let forms = choice(style, forms.to_vec(), form, |own| {
            app::Message::Play(Message::Script(own.0))
        });
        let turns = Degree::ALL.map(|own| Entry(own, length(own).into()));
        let turn = turns.iter().find(|own| own.0 == way.turns).cloned();
        let turns = choice(style, turns.to_vec(), turn, |own| {
            app::Message::Play(Message::Turns(own.0))
        });
        let first: Element = if way.mode == Mode::Help {
            space().width(Fill).into()
        } else {
            container(forms).width(Fill).into()
        };
        let options = row![
            first,
            container(turns).width(Fill),
            self.play_button(project, seat)
        ];
        let foot = column![
            self.play_stand(seat),
            field,
            options.spacing(6).align_y(Center)
        ];
        let foot = foot.spacing(6).padding([6, 10]);
        container(foot.max_width(style.size * MEASURE))
            .id(FOOT)
            .center_x(Fill)
            .into()
    }

    fn play_button<'a>(&self, project: &Project, seat: &Seat) -> Element<'a> {
        let style = self.style;
        let is_busy = seat.is_busy();
        let is_possible = is_busy || self.partner.mind(&self.settings).is_some();
        let name = if is_busy {
            "Stop"
        } else if seat.is_start(&project.book) {
            "Begin"
        } else if project.book.way.mode == Mode::Help {
            "Write"
        } else if seat.draft.is_empty() {
            "Go on"
        } else {
            "Send"
        };
        let look = if is_busy {
            Look::Outlined
        } else {
            Look::Primary
        };
        let status = if is_possible {
            button::Status::Active
        } else {
            button::Status::Disabled
        };
        let colour: Color = button_style(style, look, status).text_color;
        let name = crate::kit::label(style, name).color(fade(colour, 1.0));
        let message = is_possible.then_some(app::Message::Play(Message::Press));
        button(container(name).center_x(Fill))
            .padding([6, 4])
            .width(style.size * 5.4)
            .on_press_maybe(message)
            .style(move |_, status| button_style(style, look, status))
            .into()
    }
}
