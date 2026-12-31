use crate::app::carry::{Goal, Thing};
use crate::app::command::Command;
use crate::app::fields::Key;
use crate::app::popup::{NO_GENRE, Target};
use crate::app::project::Project;
use crate::app::{App, Message};
use crate::kit::{
    Element, Look, SMALL, Style, Way, button_style, calm, choice, heading, hinted, label, muted,
    scroll, small, spot, symbol, symbol_button, text_button,
};
use iced::widget::text::Wrapping;
use iced::widget::{button, column, container, row, space, tooltip};
use iced::{Center, Color, Fill, Top};
use quill_book::genre::GUIDES;
use quill_book::words::short;
use quill_book::{Audience, Degree, Part, Point, Stand};

const WIDEST: f32 = 760.0;
const STEP: f32 = 24.0;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub id: u32,
    pub deep: usize,
    pub has_inside: bool,
    pub is_folded: bool,
    pub stand: Stand,
    pub chapter: Option<u32>,
}

#[derive(Clone, Copy, PartialEq)]
struct Named<T>(T, &'static str);

impl<T> std::fmt::Display for Named<T> {
    fn fmt(&self, text: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        text.write_str(self.1)
    }
}

pub fn shown_points(points: &[Point]) -> Vec<Row> {
    fn go(points: &[Point], deep: usize, rows: &mut Vec<Row>) {
        for point in points {
            rows.push(Row {
                id: point.id,
                deep,
                has_inside: !point.points.is_empty(),
                is_folded: point.is_folded,
                stand: point.stand,
                chapter: point.chapter,
            });
            if !point.is_folded {
                go(&point.points, deep + 1, rows);
            }
        }
    }
    let mut rows = Vec::new();
    go(points, 0, &mut rows);
    rows
}

pub fn sign_of(style: Style, stand: Stand) -> (&'static str, Color, &'static str, Stand) {
    match stand {
        Stand::Open => ("circle", style.muted, "Open", Stand::Planned),
        Stand::Planned => ("circle-half", style.mark, "Planned", Stand::Written),
        Stand::Written => ("circle-check", style.accent, "Written", Stand::Open),
    }
}

impl App {
    pub(super) fn idea<'a>(&'a self, project: &'a Project) -> Element<'a> {
        let style = self.style;
        let part = |part: Part| self.field(project, Key::Idea(part), part.name(), part.hint());
        let ways = row![part(Part::Beginning), part(Part::Middle), part(Part::End)];
        let about = row![part(Part::About), part(Part::Tone)];
        let sheet = column![
            heading(style, "Idea").size(style.size * 1.5),
            small(
                style,
                "Everything here may stay empty. It can grow while the book does."
            ),
            part(Part::Idea),
            ways.spacing(14).align_y(Top),
            about.spacing(14).align_y(Top),
            self.genre(project),
            space().height(8),
            self.storyline(project),
        ]
        .spacing(16)
        .max_width(WIDEST);
        let sheet = container(sheet).center_x(Fill).padding([28, 28]);
        scroll(style, sheet).height(Fill).into()
    }

    fn titled<'a>(&self, title: &'a str, content: Element<'a>) -> Element<'a> {
        let title = small(self.style, title);
        column![title, content].spacing(4).width(Fill).into()
    }

    fn genre_choice<'a>(&self, title: &'a str, place: usize, known: &str) -> Element<'a> {
        let mut names = vec![NO_GENRE.to_owned()];
        names.extend(GUIDES.iter().map(|(name, _)| (*name).to_owned()));
        let known = if known.is_empty() { NO_GENRE } else { known }.to_owned();
        if !names.contains(&known) {
            names.push(known.clone());
        }
        let content = choice(self.style, names, Some(known), move |name| {
            Message::Genre(place, name)
        });
        self.titled(title, content)
    }

    fn degree<'a>(
        &self,
        title: &'a str,
        names: [&'static str; 3],
        now: Degree,
        to: fn(Degree) -> Message,
    ) -> Element<'a> {
        let all = Degree::ALL.into_iter().zip(names);
        let all: Vec<Named<Degree>> = all.map(|(own, name)| Named(own, name)).collect();
        let chosen = all.iter().find(|own| own.0 == now).copied();
        let content = choice(self.style, all, chosen, move |own: Named<Degree>| to(own.0));
        self.titled(title, content)
    }

    fn genre<'a>(&'a self, project: &'a Project) -> Element<'a> {
        let genre = &project.book.genre;
        let more = |place: usize| genre.more.get(place).map_or("", String::as_str);
        let genres = row![
            self.genre_choice("Genre", 0, &genre.main),
            self.genre_choice("and", 1, more(0)),
            self.genre_choice("and", 2, more(1)),
        ];
        let readers = Audience::ALL.map(|own| Named(own, own.name())).to_vec();
        let reader = readers.iter().find(|own| own.0 == genre.audience).copied();
        let readers = choice(self.style, readers, reader, |own: Named<Audience>| {
            Message::Audience(own.0)
        });
        let mood = ["dark", "between", "light"];
        let pace = ["slow", "between", "quick"];
        let detail = ["little", "between", "much"];
        let ways = row![
            self.degree("Mood", mood, genre.light, Message::Light),
            self.degree("Pace", pace, genre.pace, Message::Pace),
            self.degree("Detail", detail, genre.detail, Message::Detail),
            self.titled("For", readers),
        ];
        column![genres.spacing(14), ways.spacing(14)]
            .spacing(12)
            .into()
    }

    fn storyline<'a>(&'a self, project: &'a Project) -> Element<'a> {
        let style = self.style;
        let new = Some(Message::Do(Command::NewPoint(None)));
        let new = symbol_button(style, "plus", "New point at the end", false, new);
        let title = heading(style, "Storyline").size(style.size * 1.5);
        let title = row![title, space().width(Fill), new].align_y(Center);
        let hint = "Enter: next point. Tab: move in, Shift+Tab: move out. The sign in front \
                    says whether a point is open, planned or written.";
        let hint = small(style, hint).wrapping(Wrapping::WordOrGlyph);
        let rows = shown_points(&project.book.points);
        let rows = rows.into_iter().map(|own| self.point(project, &own));
        column![title, hint, column(rows).spacing(2)]
            .spacing(8)
            .into()
    }

    pub(super) fn sign<'a>(
        &self,
        name: &str,
        colour: Color,
        hint: &'static str,
        command: Command,
    ) -> Element<'a> {
        let style = self.style;
        let look = container(symbol(name, 14.0, colour))
            .center_x(24)
            .center_y(28);
        let button = button(look)
            .padding(0)
            .on_press(Message::Do(command))
            .style(move |_, status| button_style(style, Look::Flat, status));
        hinted(style, button, hint, tooltip::Position::Top)
    }

    fn point<'a>(&'a self, project: &'a Project, own: &Row) -> Element<'a> {
        let style = self.style;
        let id = own.id;
        let fold = if own.has_inside {
            let name = if own.is_folded {
                "chevron-right"
            } else {
                "chevron-down"
            };
            let hint = "Show or hide what is inside";
            self.sign(name, style.muted, hint, Command::FoldPoint(id))
        } else {
            space().width(24).into()
        };
        let (name, colour, hint, next) = sign_of(style, own.stand);
        let sign = self.sign(name, colour, hint, Command::StandPoint(id, next));
        let target = Target::Point(id);
        let inside = target.clone();
        let dots = container(symbol("ellipsis", 16.0, style.muted))
            .center_x(26)
            .center_y(28);
        let line = row![
            space().width(own.deep as f32 * STEP),
            self.handle(Thing::Point(id), 28.0),
            fold,
            sign,
            calm(self.point_field(project, id)),
            self.link(project, own.chapter),
            spot(dots, true, move |at| Message::Menu(inside.clone(), at)),
        ]
        .align_y(Top);
        let line = spot(line, false, move |at| Message::Menu(target.clone(), at));
        self.target(project, line, Way::Down, Goal::Point(id))
    }

    fn link<'a>(&'a self, project: &'a Project, chapter: Option<u32>) -> Element<'a> {
        let style = self.style;
        let Some(chapter) = chapter.filter(|id| project.book.chapter(*id).is_some()) else {
            return space().width(0).into();
        };
        let name = short(&project.book.heading(chapter), 22);
        button(muted(style, name).size(style.size * SMALL))
            .padding([5, 6])
            .on_press(Message::Do(Command::GoToChapter(chapter)))
            .style(move |_, status| button_style(style, Look::Flat, status))
            .into()
    }

    pub(super) fn empty_book(&self) -> Element<'_> {
        let style = self.style;
        let start = Some(Message::Do(Command::NewChapter));
        let start = text_button(style, "Start chapter one", Look::Primary, start);
        let content = column![label(style, "This book has no chapters."), start];
        container(content.spacing(14).align_x(Center))
            .center(Fill)
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folded_points_hide_what_is_inside() {
        let mut book = quill_book::Book::new("a");
        let first = book.add_point(None, "One").unwrap();
        let inside = book.add_under(first, "Two").unwrap();
        book.add_under(inside, "Three");
        book.add_point(Some(first), "Four");
        let deep = |book: &quill_book::Book| -> Vec<usize> {
            let rows = shown_points(&book.points);
            rows.iter().map(|row| row.deep).collect()
        };
        assert_eq!(deep(&book), [0, 1, 2, 0]);
        book.point_mut(first).unwrap().is_folded = true;
        assert_eq!(deep(&book), [0, 0]);
    }
}
