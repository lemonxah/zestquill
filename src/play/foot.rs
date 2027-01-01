use super::head::{Choice, SIDE};
use super::lengths::LENGTHS;
use super::minds::{NO_MIND, NO_PROGRAM, Need};
use super::place::{NAME, pin_name};
use super::seat::{AsOf, Seat, Tab};
use super::sheets::{GUESTS, length};
use super::{DRAFT, FOOT, MEASURE, Message};
use crate::app::command::Command;
use crate::app::project::Project;
use crate::app::{self, App};
use crate::kit::{
    Element, Look, ROW, SMALL, Style, button_style, choice, clipped, fade, hinted, label, mix,
    sized_button, small, text_button,
};
use crate::pads::Take;
use crate::spelling::{Where, asks};
use crate::view::side::field_style;
use iced::keyboard::key::{Key, Named};
use iced::widget::text::Wrapping;
use iced::widget::text_editor::{self, Binding, KeyPress};
use iced::widget::{button, column, container, row, space, tooltip};
use iced::{Background, Center, Color, Fill, FillPortion, Size};
use quill_book::{Degree, Guests, Mode, Owner};

const LINES: f32 = 5.0;
const DRAFT_PART: f32 = 0.22;
const BUTTON: f32 = 5.4;
const NARROW: f32 = 25.0;
const TO_PAD: &str = "Write in a scratch pad. What stands in the field goes along";
const NOTHING: &str = "Nothing of this gets into the book.";
const PLACES: &str = "The answers know the book up to the end of this chapter and nothing that \
                      comes later";
const PAD: &str = "The answers know the text of the pad and the book up to its place, and nothing \
                   that comes later";

pub(super) fn bound(press: KeyPress, is_draft: bool) -> Option<Binding<app::Message>> {
    let has_focus = matches!(press.status, text_editor::Status::Focused { .. });
    let keys = press.modifiers;
    let own = |message| Some(Binding::Custom(app::Message::Play(message)));
    match press.key {
        _ if !has_focus => return None,
        Key::Named(Named::Tab) => {
            return Some(Binding::Custom(app::Message::Next(keys.shift())));
        }
        Key::Named(Named::Space) if keys.command() && keys.shift() => {
            return own(Message::Switch);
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

pub(super) fn talk_ground(style: Style) -> Color {
    mix(
        style.surface,
        style.accent,
        if style.is_dark { 0.13 } else { 0.11 },
    )
}

pub(super) fn guests_told(guests: Guests) -> String {
    match guests.one_in() {
        None => "Never, only you bring people in".to_owned(),
        Some(many) => format!("{}, 1 of {many} answers", guests.name()),
    }
}

impl App {
    fn play_stand<'a>(&'a self, project: &'a Project, seat: &'a Seat, tab: Tab) -> Element<'a> {
        let style = self.style;
        let open = |name: &'static str| -> Element<'a> {
            let message = Some(app::Message::Play(Message::Minds));
            text_button(style, name, Look::Outlined, message).into()
        };
        let ask = || self.play_button(project, seat, tab);
        let trouble = &seat.slate(tab).trouble;
        let stand = seat.stand(seat.desk(tab));
        let need = self.partner.need(&self.settings, &project.book);
        let is_told = trouble.is_some() && stand.is_none() && !self.asks_ages(tab);
        let next = is_told
            .then(|| self.next_place(project, seat, tab))
            .flatten();
        let (text, colour, button) = match (need, trouble, stand) {
            (Some(Need::Program), ..) => (NO_PROGRAM.to_owned(), style.warning, ask()),
            (Some(Need::Coming(mind, percent)), ..) => {
                let text = format!("{} is downloaded: {percent} %", mind.entry().name);
                (text, style.text, open("Show"))
            }
            (Some(Need::Mind), ..) => (NO_MIND.to_owned(), style.warning, open("Get one")),
            (None, _, Some(stand)) => (stand, style.text, ask()),
            (None, Some(trouble), None) if self.asks_ages(tab) => {
                let message = Some(app::Message::Play(Message::Ages));
                let button = text_button(style, "Set the age", Look::Outlined, message);
                (trouble.clone(), style.warning, button.into())
            }
            (None, Some(trouble), None) => (trouble.clone(), style.warning, ask()),
            (None, None, None) => {
                let who = self.next_writer(project, seat, tab);
                let text = match tab {
                    Tab::Story => who,
                    Tab::Talk => format!("{NOTHING} {who}"),
                };
                (text, style.muted, ask())
            }
        };
        let text = small(style, text)
            .color(colour)
            .wrapping(Wrapping::WordOrGlyph);
        let text = column![text].push(next.map(|next| small(style, next)));
        container(row![clipped(text), button].spacing(8).align_y(Center))
            .center_y((style.size * SMALL * 1.3 * 3.0 + 2.0).max(32.0).round())
            .clip(true)
            .into()
    }

    fn play_hint(&self, project: &Project, seat: &Seat, tab: Tab) -> String {
        let book = &project.book;
        if tab == Tab::Talk {
            let what = match self.pad_asked() {
                Some(_) => "about the text on the pad or anything in the story",
                None => "anything about the story",
            };
            return format!("Ask {what}.");
        }
        if seat.is_start(book) {
            return "How it begins: your first lines. Left empty, the other side begins.".into();
        }
        if book.way.mode == Mode::Help {
            return "What happens next? Left empty, the text goes on by itself.".into();
        }
        let own = book.stage.of(Owner::Writer).next();
        let name = own.map_or("your character", |card| card.name.as_str());
        format!(
            "Write for {name}. Enter sends, Shift+Enter starts a new line. A wish in brackets at \
             the end stays out of the book."
        )
    }

    fn small_style(&self) -> Style {
        Style {
            size: self.style.size * SMALL,
            ..self.style
        }
    }

    pub(super) fn guest_choice(&self, style: Style, now: Guests, name: String) -> Element<'_> {
        let all = Guests::ALL.map(|own| Choice(own, guests_told(own)));
        let all = choice(style, all.to_vec(), Some(Choice(now, name)), |own| {
            app::Message::Play(Message::Guests(own.0))
        });
        hinted(self.style, all, GUESTS, tooltip::Position::Top)
    }

    fn story_options<'a>(&'a self, project: &'a Project, wide: f32) -> Element<'a> {
        let (style, way) = (self.small_style(), project.book.way);
        let above = tooltip::Position::Top;
        let lengths = self.settings.lengths();
        let turns = Degree::ALL.map(|own| {
            let name = format!("{}, {} words", length(own), lengths.of(own));
            Choice(own, name)
        });
        let name = format!("Answers: {}", length(way.turns).to_lowercase());
        let turns = choice(
            style,
            turns.to_vec(),
            Some(Choice(way.turns, name)),
            |own| app::Message::Play(Message::Turns(own.0)),
        );
        let turns = container(hinted(self.style, turns, LENGTHS, above));
        if way.mode == Mode::Help {
            return row![turns.width(Fill), space().width(Fill)].into();
        }
        let name = way.guests.name().to_lowercase();
        let is_narrow = wide < self.style.size * NARROW;
        let (now, part) = if is_narrow {
            (format!("New: {name}"), 7)
        } else {
            (format!("New people: {name}"), 9)
        };
        let guests = container(self.guest_choice(style, way.guests, now));
        let to_pad = app::Message::Do(Command::Take(Take::Draft));
        row![
            turns.width(FillPortion(7)),
            space().width(6),
            guests.width(FillPortion(part)),
            space().width(6),
            sized_button(
                self.style,
                "notebook-pen",
                18.0,
                TO_PAD,
                false,
                Some(to_pad),
                above
            ),
        ]
        .align_y(Center)
        .into()
    }

    pub(crate) fn here_name(&self, project: &Project) -> String {
        let book = &project.book;
        let Some(pad) = self.pad_asked().and_then(|id| book.pad(id)) else {
            let here = project.chapter_here();
            let here = here.map_or("the whole book".into(), |id| book.heading(id));
            return format!("{here} (where I am)");
        };
        let place = pad.pin.as_ref().map(|pin| pin_name(book, pin, NAME));
        let place = place.unwrap_or("the end of the book".into());
        format!("{}, {place}", pad.name)
    }

    fn talk_options<'a>(&'a self, project: &'a Project, seat: &'a Seat, wide: f32) -> Element<'a> {
        let style = self.small_style();
        let book = &project.book;
        let mut places = vec![Choice(AsOf::Here, self.here_name(project))];
        let chapters = book.chapters.iter();
        places.extend(chapters.map(|own| Choice(AsOf::Chapter(own.id), book.heading(own.id))));
        places.push(Choice(AsOf::Whole, "The whole book".into()));
        let now = places.iter().find(|own| own.0 == seat.as_of);
        let now = now.or(places.first()).cloned();
        let now = now.map(|own| Choice(own.0, format!("As of: {}", own.1)).fit(style, wide));
        let places = choice(style, places, now, |own| {
            app::Message::Play(Message::AsOf(own.0))
        });
        let is_pad = seat.as_of == AsOf::Here && self.pad_asked().is_some();
        let hint = if is_pad { PAD } else { PLACES };
        hinted(self.style, places, hint, tooltip::Position::Top)
    }

    pub(super) fn play_foot<'a>(
        &'a self,
        project: &'a Project,
        seat: &'a Seat,
        tab: Tab,
        size: Size,
    ) -> Element<'a> {
        let style = self.style;
        let least = style.size * 1.3 * LINES + 14.0;
        let height = (size.height * DRAFT_PART).max(least).round();
        let wide = size.width.min(style.size * MEASURE) - 2.0 * SIDE;
        let field = iced::widget::text_editor(seat.slate(tab).draft.content())
            .id(tab.id(DRAFT))
            .placeholder(self.play_hint(project, seat, tab))
            .size(style.size)
            .font(style.font)
            .padding([6, 10])
            .height(height)
            .on_action(|action| app::Message::Play(Message::Draft(action)))
            .key_binding(|press| bound(press, true))
            .style(move |_, status| {
                let mut look = field_style(style, status, false);
                if tab == Tab::Talk {
                    look.background = Background::Color(talk_ground(style));
                    look.border.color = mix(look.border.color, style.accent, 0.4);
                }
                look
            });
        let own = Where::Draft(tab);
        let field = asks(self.marked(field, &own), own, [6, 10]);
        let options = match tab {
            Tab::Story => self.story_options(project, wide),
            Tab::Talk => self.talk_options(project, seat, wide),
        };
        let high = ROW.max(self.small_style().size * 1.3 + 12.0);
        let options = container(options).center_y(high);
        let foot = column![options, field, self.play_stand(project, seat, tab)];
        let foot = foot.spacing(6).padding([6.0, SIDE]);
        container(foot.max_width(style.size * MEASURE))
            .id(tab.id(FOOT))
            .center_x(Fill)
            .into()
    }

    fn play_button<'a>(&self, project: &Project, seat: &Seat, tab: Tab) -> Element<'a> {
        let style = self.style;
        let book = &project.book;
        let is_empty = seat.slate(tab).draft.is_empty();
        let is_busy = seat.is_busy_at(seat.desk(tab));
        let is_open = seat.has_open_question(book);
        let has_words = tab == Tab::Story || !is_empty || is_open;
        let is_possible = is_busy || has_words && self.has_writer();
        let name = match tab {
            _ if is_busy => "Stop",
            Tab::Talk if is_empty && is_open => "Answer",
            Tab::Talk => "Ask",
            Tab::Story if seat.is_start(book) => "Begin",
            Tab::Story if book.way.mode == Mode::Help => "Write",
            Tab::Story if is_empty => "Go on",
            Tab::Story => "Send",
        };
        let look = if is_busy {
            Look::Outlined
        } else {
            Look::Primary
        };
        let colour = if is_possible {
            button_style(style, look, button::Status::Active).text_color
        } else {
            fade(style.text, 0.5)
        };
        let name = label(style, name).color(colour);
        let message = is_possible.then_some(app::Message::Play(Message::Press));
        button(container(name).center_x(Fill))
            .padding([6, 4])
            .width(style.size * BUTTON)
            .on_press_maybe(message)
            .style(move |_, status| button_style(style, look, status))
            .into()
    }
}
