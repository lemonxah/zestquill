use crate::app::carry::{Goal, Thing, lift};
use crate::app::command::Command;
use crate::app::fields::{Chosen, card};
use crate::app::popup::Target;
use crate::app::project::Project;
use crate::app::{App, Message};
use crate::kit::{
    Element, Look, SMALL, Style, Way, button_style, clipped, grab, heading, muted, scroll, small,
    spot, symbol, text_button, wrapped,
};
use crate::view::idea::sign_of;
use crate::view::list::{face, number};
use iced::widget::text::Wrapping;
use iced::widget::{button, column, container, row, space};
use iced::{Border, Center, Fill};
use quill_book::Point;

const WIDE: f32 = 214.0;
const HIGH: f32 = 132.0;
const GAP: f32 = 12.0;
const FACES: usize = 5;

enum Group<'a> {
    Cards(Vec<&'a Point>),
    Band(&'a Point),
}

fn groups(points: &[Point]) -> Vec<Group<'_>> {
    let mut groups = Vec::new();
    for point in points {
        if !point.points.is_empty() {
            groups.push(Group::Band(point));
        } else if let Some(Group::Cards(cards)) = groups.last_mut() {
            cards.push(point);
        } else {
            groups.push(Group::Cards(vec![point]));
        }
    }
    groups
}

fn frame(style: Style, is_chosen: bool) -> impl Fn(&iced::Theme) -> container::Style {
    move |_| container::Style {
        background: Some(style.surface.into()),
        border: Border {
            color: if is_chosen {
                style.accent
            } else {
                style.border
            },
            width: 1.0,
            radius: style.radius.into(),
        },
        ..container::Style::default()
    }
}

impl App {
    pub(super) fn outline<'a>(&'a self, project: &'a Project) -> Element<'a> {
        let style = self.style;
        let book = &project.book;
        let do_if = |is_possible: bool, own: Command| is_possible.then_some(Message::Do(own));
        let plan = do_if(!book.unplanned().is_empty(), Command::PlanChapters);
        let follow = do_if(!book.is_as_planned(), Command::FollowPlan);
        let title = heading(style, "Outline").size(style.size * 1.5);
        let buttons = row![
            text_button(style, "A card for each chapter", Look::Outlined, plan),
            text_button(
                style,
                "Put the chapters into this order",
                Look::Outlined,
                follow
            ),
        ];
        let buttons = buttons.spacing(8).wrap().vertical_spacing(8);
        let hint = "The cards are the points of the storyline. A card is moved by dragging it \
                    beside another one, or onto it to put it inside. Chapters and characters \
                    can be dragged onto a card.";
        let hint = small(style, hint).wrapping(Wrapping::WordOrGlyph);
        let mut parts = column![title, hint, buttons];
        for group in groups(&book.points) {
            parts = parts.push(match group {
                Group::Cards(points) => self.cards(project, &points, None),
                Group::Band(point) => self.band(project, point),
            });
        }
        let new = Command::NewPoint(None);
        parts = parts.push(self.new_card("New card", new));
        let parts = container(parts.spacing(16)).padding([28, 28]).width(Fill);
        scroll(style, parts).height(Fill).into()
    }

    fn new_card<'a>(&self, name: &'a str, command: Command) -> Element<'a> {
        let style = self.style;
        let sign = symbol("plus", 16.0, style.muted);
        let content = row![sign, muted(style, name)].spacing(8).align_y(Center);
        button(container(content).center(Fill))
            .width(WIDE)
            .height(style.size * 3.0)
            .on_press(Message::Do(command))
            .style(move |_, status| button_style(style, Look::Outlined, status))
            .into()
    }

    fn cards<'a>(
        &'a self,
        project: &'a Project,
        points: &[&'a Point],
        inside: Option<u32>,
    ) -> Element<'a> {
        let cards = points.iter().map(|point| self.outline_card(project, point));
        let mut cards: Vec<Element> = cards.collect();
        if let Some(id) = inside {
            cards.push(self.new_card("New card", Command::PointUnder(id)));
        }
        row(cards).spacing(GAP).wrap().vertical_spacing(GAP).into()
    }

    fn band<'a>(&'a self, project: &'a Project, point: &'a Point) -> Element<'a> {
        let style = self.style;
        let is_chosen = project.chosen == Chosen::Point(point.id);
        let title = clipped(self.point_text(point).font(style.strong));
        let words = small(style, self.point_words(project, point));
        let content = row![title, words].spacing(10).align_y(Center);
        let choose = Message::Choose(Chosen::Point(point.id));
        let title = button(content)
            .padding([4, 6])
            .width(Fill)
            .on_press(choose)
            .style(move |_, status| button_style(style, Look::Flat, status));
        let sign = self.sign_of_point(point);
        let head = row![sign, title, self.point_dots(point.id)].align_y(Center);
        let head = grab(head, lift(Thing::Point(point.id)));
        let head = self.target(project, head, Way::Down, Goal::Outline(point.id));
        let inside: Vec<&Point> = point.points.iter().collect();
        let cards = self.cards(project, &inside, Some(point.id));
        container(column![head, cards].spacing(10))
            .padding([8, 12])
            .width(Fill)
            .style(move |_| container::Style {
                background: Some(style.sidebar.into()),
                ..frame(style, is_chosen)(&style.theme())
            })
            .into()
    }

    fn point_text<'a>(&self, point: &'a Point) -> iced::widget::Text<'a> {
        let style = self.style;
        if point.text.trim().is_empty() {
            muted(style, "What happens?")
        } else {
            wrapped(style, point.text.as_str())
        }
    }

    fn point_words(&self, project: &Project, point: &Point) -> String {
        let book = &project.book;
        let chapter = point.chapter.filter(|id| book.chapter(*id).is_some());
        chapter.map_or(String::new(), |id| {
            format!("{} words", number(project.words_in(id)))
        })
    }

    fn sign_of_point<'a>(&self, point: &Point) -> Element<'a> {
        let (name, colour, hint, next) = sign_of(self.style, point.stand);
        self.sign(name, colour, hint, Command::StandPoint(point.id, next))
    }

    fn point_dots<'a>(&self, id: u32) -> Element<'a> {
        let dots = container(symbol("ellipsis", 16.0, self.style.muted))
            .center_x(26)
            .center_y(24);
        spot(dots, true, move |at| Message::Menu(Target::Point(id), at))
    }

    fn outline_card<'a>(&'a self, project: &'a Project, point: &'a Point) -> Element<'a> {
        let style = self.style;
        let is_chosen = project.chosen == Chosen::Point(point.id);
        let book = &project.book;
        let chapter = point.chapter.filter(|id| book.chapter(*id).is_some());
        let name = chapter.map(|id| book.heading(id)).unwrap_or_default();
        let name = clipped(small(style, name));
        let head = row![self.sign_of_point(point), name, self.point_dots(point.id)];
        let text = container(self.point_text(point))
            .height(Fill)
            .width(Fill)
            .padding([0, 6])
            .clip(true);
        let faces = point.cards.iter().take(FACES);
        let faces = faces.filter_map(|name| card(book, name));
        let faces = faces.map(|own| face(style, own, 18.0));
        let inside = match point.points.len() {
            0 => self.point_words(project, point),
            count => format!("{count} inside"),
        };
        let inside = muted(style, inside).size(style.size * SMALL);
        let foot = row![row(faces).spacing(3), space().width(Fill), inside]
            .align_y(Center)
            .padding([0, 6])
            .height(20);
        let content = column![head.align_y(Center).height(26), text, foot].spacing(4);
        let card = button(content)
            .padding(6)
            .width(WIDE)
            .height(HIGH * style.size / 14.0)
            .on_press(Message::Choose(Chosen::Point(point.id)))
            .style(move |_, status| {
                let mut own = button_style(style, Look::Outlined, status);
                if is_chosen {
                    own.border.color = style.accent;
                    own.background = Some(crate::kit::mix(style.surface, style.accent, 0.1).into());
                }
                own
            });
        let target = Target::Point(point.id);
        let card = spot(card, false, move |at| Message::Menu(target.clone(), at));
        let card = grab(card, lift(Thing::Point(point.id)));
        self.target(project, card, Way::Across, Goal::Outline(point.id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn points_with_something_inside_get_a_band_of_their_own() {
        let mut book = quill_book::Book::new("a");
        let ids: Vec<u32> = ["One", "Two", "Three", "Four"]
            .iter()
            .filter_map(|text| book.add_point(None, text))
            .collect();
        book.add_under(ids[2], "Inside");
        let sizes = |book: &quill_book::Book| -> Vec<usize> {
            let groups = groups(&book.points).into_iter();
            let sizes = groups.map(|own| match own {
                Group::Cards(cards) => cards.len(),
                Group::Band(_) => 0,
            });
            sizes.collect()
        };
        assert_eq!(sizes(&book), [2, 0, 1]);
        book.remove_point(ids[3]);
        assert_eq!(sizes(&book), [2, 0]);
    }
}
