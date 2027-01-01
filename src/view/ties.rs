use crate::app::around::Web;
use crate::app::carry::{Goal, Thing, lift};
use crate::app::fields::{Chosen, card};
use crate::app::popup::Target;
use crate::app::project::Project;
use crate::app::{App, Message};
use crate::kit::{
    Element, Look, SMALL, Way, button_style, clipped, ended, face_ring, grab, heading, label,
    muted, row_button, scatter, scroll, small, spot,
};
use crate::view::list::face;
use iced::widget::text::Wrapping;
use iced::widget::{button, column, container, responsive, row, space, stack, svg};
use iced::{Center, Color, Fill, FillPortion, Point, Size};
use quill_book::ties::first_line;
use quill_book::words::short;
use std::fmt::Write as _;

const SIDE: f32 = 80.0;
const TOP: f32 = 46.0;
const FEW: usize = 14;
const LABEL: usize = 28;
const NAME: f32 = 130.0;

fn css(colour: Color) -> String {
    let part = |own: f32| (own * 255.0).round() as u8;
    let (red, green, blue) = (part(colour.r), part(colour.g), part(colour.b));
    format!("rgb({red},{green},{blue})")
}

fn point_in(size: Size, place: (f32, f32)) -> Point {
    let part = |part: f32, edge: f32, long: f32| edge + part * (long - 2.0 * edge).max(0.0);
    let x = part(place.0, SIDE, size.width);
    Point::new(x, part(place.1, TOP, size.height))
}

impl App {
    pub(super) fn relationships<'a>(&'a self, project: &'a Project) -> Element<'a> {
        let style = self.style;
        let web = project.web();
        let title = heading(style, "Relationships").size(style.size * 1.5);
        let hint = "Drag one face onto another to note a relationship. A click opens the card, \
                    where each side can say its own word about it: the first line is the kind, \
                    the lines below it are the history.";
        let hint = small(style, hint).wrapping(Wrapping::WordOrGlyph);
        let rows = self.tie_rows(project, &web);
        let picture: Element = if web.places.is_empty() {
            let text = "There is no relationship yet.";
            container(muted(style, text)).center(Fill).into()
        } else {
            responsive(move |size| self.web(project, &web, size)).into()
        };
        let picture = container(picture).width(Fill).height(FillPortion(3));
        let rows = scroll(style, rows).height(FillPortion(2));
        column![
            column![title, hint].spacing(8).padding([28, 28]),
            picture,
            crate::kit::line(style),
            rows
        ]
        .into()
    }

    fn web<'a>(&'a self, project: &'a Project, web: &Web, size: Size) -> Element<'a> {
        let style = self.style;
        let is_chosen = |place: usize| matches!(&project.chosen, Chosen::Card(name) if *name == web.ties.names[place]);
        let mut lines = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {} {}\">",
            size.width, size.height
        );
        let mut parts = Vec::new();
        for tie in &web.ties.ties {
            let (from, to) = (
                point_in(size, web.places[tie.from]),
                point_in(size, web.places[tie.to]),
            );
            let is_near = is_chosen(tie.from) || is_chosen(tie.to);
            let (colour, wide) = if is_near {
                (style.accent, 2.0)
            } else {
                (crate::kit::mix(style.border, style.muted, 0.45), 1.2)
            };
            let _ = write!(
                lines,
                "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" \
                 stroke-width=\"{wide}\"/>",
                from.x,
                from.y,
                to.x,
                to.y,
                css(colour)
            );
            let words = tie.label();
            if (is_near || web.ties.ties.len() <= FEW) && !words.is_empty() {
                let words = small(style, short(&words, LABEL));
                let words = container(words)
                    .padding([1, 6])
                    .style(move |_| container::Style {
                        background: Some(style.background.into()),
                        border: iced::border::rounded(6),
                        ..container::Style::default()
                    });
                let centre = Point::new(f32::midpoint(from.x, to.x), f32::midpoint(from.y, to.y));
                parts.push((centre, words.into()));
            }
        }
        lines.push_str("</svg>");
        for (place, name) in web.ties.names.iter().enumerate() {
            let centre = point_in(size, web.places[place]);
            parts.push((centre, self.web_face(project, name, is_chosen(place))));
        }
        let lines = svg(svg::Handle::from_memory(lines.into_bytes()))
            .width(size.width)
            .height(size.height);
        stack![lines, scatter(size, parts)].into()
    }

    fn web_face<'a>(&'a self, project: &'a Project, name: &str, is_chosen: bool) -> Element<'a> {
        let style = self.style;
        let Some(own) = card(&project.book, name) else {
            return space().into();
        };
        let ring = face_ring(style, face(style, own, 38.0), is_chosen);
        let words = label(style, short(name, 18)).size(style.size * SMALL);
        let content = column![ring, words].align_x(Center).spacing(2);
        let button = button(content)
            .padding([3, 6])
            .on_press(Message::Choose(Chosen::Card(own.name.clone())))
            .style(move |_, status| {
                let mut own = button_style(style, Look::Flat, status);
                if status == button::Status::Active {
                    own.background = Some(crate::kit::fade(style.background, 0.8).into());
                }
                own
            });
        self.person(project, button.into(), name)
    }

    fn person<'a>(&'a self, project: &'a Project, own: Element<'a>, name: &str) -> Element<'a> {
        let target = Target::Card(name.to_owned());
        let own = spot(own, false, move |at| Message::Menu(target.clone(), at));
        let own = grab(own, lift(Thing::Card(name.to_owned())));
        self.target(project, own, Way::Down, Goal::Card(name.to_owned()))
    }

    fn tie_rows<'a>(&'a self, project: &'a Project, web: &Web) -> Element<'a> {
        let style = self.style;
        let mut parts = column![].spacing(2).padding([14, 22]);
        for own in &project.book.stage.cast {
            for relation in &own.relations {
                if !project.is_wanted(&[&own.name, &relation.to, &relation.text]) {
                    continue;
                }
                parts = parts.push(self.tie_row(project, own, relation));
            }
        }
        if !web.ties.alone.is_empty() {
            let people = web.ties.alone.iter().map(|name| self.alone(project, name));
            let title = small(style, "Without a relationship").font(style.strong);
            parts = parts
                .push(space().height(8))
                .push(container(title).padding([0, 8]))
                .push(row(people).spacing(4).wrap());
        }
        parts.into()
    }

    fn tie_row<'a>(
        &'a self,
        project: &'a Project,
        own: &'a quill_book::Card,
        relation: &'a quill_book::Relation,
    ) -> Element<'a> {
        let style = self.style;
        let name = |own: &'a str| container(ended(style, own, style.text)).width(NAME);
        let text = relation.text.trim();
        let kind = first_line(text);
        let history = short(text[kind.len()..].trim(), 160);
        let mut words = row![label(style, kind)].spacing(10);
        if !history.is_empty() {
            words = words.push(ended(style, &history, style.muted));
        }
        let content = row![
            face(style, own, 22.0),
            name(&own.name),
            muted(style, "\u{2192}"),
            name(&relation.to),
            clipped(words),
        ];
        let is_chosen = project.chosen == Chosen::Card(own.name.clone());
        let choose = Message::Choose(Chosen::Card(own.name.clone()));
        let content = content.spacing(10).align_y(Center);
        row_button(style, content, is_chosen, choose).into()
    }

    fn alone<'a>(&'a self, project: &'a Project, name: &str) -> Element<'a> {
        let style = self.style;
        let Some(own) = card(&project.book, name) else {
            return space().into();
        };
        let words = label(style, short(name, 24));
        let content = row![face(style, own, 22.0), words].spacing(8);
        let button = button(content.align_y(Center))
            .padding([4, 8])
            .on_press(Message::Choose(Chosen::Card(own.name.clone())))
            .style(move |_, status| button_style(style, Look::Flat, status));
        self.person(project, button.into(), name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn faces_stay_inside_the_picture() {
        let size = Size::new(600.0, 300.0);
        assert_eq!(point_in(size, (0.0, 0.0)), Point::new(SIDE, TOP));
        let last = point_in(size, (1.0, 1.0));
        assert_eq!(last, Point::new(600.0 - SIDE, 300.0 - TOP));
        let narrow = point_in(Size::new(20.0, 10.0), (1.0, 1.0));
        assert!(narrow.x.is_finite() && narrow.y.is_finite());
        assert_eq!(css(Color::from_rgb(1.0, 0.0, 0.5)), "rgb(255,0,128)");
    }
}
