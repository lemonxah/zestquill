use super::follow::follow;
use super::foot::bound;
use super::seat::{Seat, Tab};
use super::{MEASURE, Message, NEAR, TURNS};
use crate::app::project::Project;
use crate::app::{self, App};
use crate::kit::{
    Element, Look, SMALL, calm, choice, heading, line, scroll, small, text_button, wrapped,
};
use crate::spelling::{Where, asks};
use crate::view::side::field_style;
use iced::widget::{Id, column, container, keyed_column, scrollable, space};
use iced::{Fill, Size, window};
use quill_book::genre::GUIDES;
use quill_book::{By, Desk, Mode};

const START: [(&str, &str); 4] = [
    ("You play", "Jem, 26, carries letters"),
    ("The other side plays", "Mara, 51, keeps the inn"),
    ("Others who are there", "One in each line, or nobody"),
    ("Where and when", "An inn at the ford, rain"),
];

const BEFORE: u32 = u32::MAX - 1;
const NEXT: u32 = u32::MAX - 2;

pub(crate) fn start_id(place: usize) -> Id {
    Id::from(format!("play start {place}"))
}

impl App {
    pub(crate) fn play_panel<'a>(
        &'a self,
        project: &'a Project,
        window: window::Id,
        size: Size,
    ) -> Element<'a> {
        let Some(seat) = &self.partner.seat else {
            return space().into();
        };
        let tab = self.tab_in(window);
        let body = match tab {
            Tab::Talk => self.play_talks(project, seat, size.width),
            Tab::Story if seat.is_start(&project.book) => self.play_start(project, seat),
            Tab::Story => self.play_turns(project, seat),
        };
        column![
            self.play_head(project, seat, window, size.width),
            body,
            line(self.style),
            self.play_foot(project, seat, tab, size)
        ]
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
            let own = Where::Start(place);
            let editor = calm(asks(self.marked(editor, &own), own, [6, 10]));
            parts = parts.push(column![small(style, title), editor].spacing(4));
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

    pub(super) fn earlier<'a>(&self, name: &'a str) -> (u32, Element<'a>) {
        let earlier = Some(app::Message::Play(Message::Earlier));
        let earlier = text_button(self.style, name, Look::Flat, earlier);
        (0, container(earlier).center_x(Fill).into())
    }

    pub(super) fn turn_list<'a>(
        &self,
        rows: Vec<(u32, Element<'a>)>,
        tab: Tab,
        is_at_end: bool,
    ) -> Element<'a> {
        let style = self.style;
        let rows = rows.into_iter().map(|(id, row)| (id, column![row].into()));
        let turns = keyed_column(rows).spacing(10).padding([6, 10]);
        let turns = turns.max_width(style.size * MEASURE);
        let turns = scroll(style, container(turns).center_x(Fill))
            .id(tab.id(TURNS))
            .on_scroll(|seen: scrollable::Viewport| {
                let (offset, view) = (seen.absolute_offset().y, seen.bounds().height);
                let is_near = offset + view + NEAR >= seen.content_bounds().height;
                app::Message::Play(Message::At(offset, is_near))
            })
            .height(Fill);
        follow(turns, is_at_end)
    }

    pub(super) fn nothing_yet<'a>(&self, text: &'a str) -> (u32, Element<'a>) {
        let text = wrapped(self.style, text).color(self.style.muted);
        (0, container(text).padding([8, 10]).into())
    }

    fn play_turns<'a>(&'a self, project: &'a Project, seat: &'a Seat) -> Element<'a> {
        let book = &project.book;
        let is_help = book.way.mode == Mode::Help;
        let has_mind = self.partner.mind(&self.settings).is_some();
        let here = book.here();
        let own = here.before.iter();
        let own = own.filter(|piece| !piece.is_out && (!is_help || piece.by == By::Mate));
        let own: Vec<_> = own.collect();
        let from = own.len().saturating_sub(seat.story.many);
        let mut rows: Vec<(u32, Element)> = Vec::new();
        if from > 0 {
            rows.push(self.earlier("Earlier turns"));
        }
        let turns = own[from..].iter();
        rows.extend(turns.map(|piece| (piece.id, self.turn(project, seat, piece, has_mind))));
        if !here.part.is_empty() {
            rows.push((BEFORE, self.text_before(here.part)));
        }
        if seat.is_answering(Desk::Story) {
            rows.push((u32::MAX, self.coming_turn(project, seat)));
        }
        if rows.is_empty() {
            rows.push(self.nothing_yet(if is_help {
                "Write on the page, or say below what happens next. What is written for you comes \
                 here and onto the page."
            } else {
                "The turns of this chapter come here. They are the text of the page."
            }));
        }
        if book.is_inside() {
            rows.push((NEXT, self.what_follows(&here.next)));
        }
        self.turn_list(rows, Tab::Story, seat.story.is_at_end)
    }
}
