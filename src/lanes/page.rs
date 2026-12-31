use super::board::Board;
use super::pane::Pane;
use super::{Act, Hit};
use crate::app::carry::Thing;
use crate::app::fields::Chosen;
use crate::app::project::Project;
use crate::app::{App, Message};
use crate::kit::{Element, Look, SMALL, muted, raised, symbol_button, text_button};
use iced::widget::{container, opaque, row, stack};
use iced::{Bottom, Center, Fill, Point, Right};
use quill_book::Kind;
use quill_book::lanes::What;
use std::collections::HashSet;

const STEP: f32 = 1.25;
pub const DRAWN: &str = "drawn timeline";

fn lifted(thing: &Thing) -> Option<What> {
    match thing {
        Thing::Note(id) => Some(What::Event(*id)),
        Thing::Point(id) => Some(What::Point(*id)),
        _ => None,
    }
}

impl Project {
    pub(super) fn hit_chosen(&self) -> Option<Hit> {
        match self.chosen {
            Chosen::Note(id) => {
                let mut notes = self.book.notes.iter();
                let own = notes.find(|note| note.id == id)?;
                Some(if matches!(own.kind, Kind::Main | Kind::Side) {
                    Hit::Line(id)
                } else {
                    Hit::Mark(What::Event(id))
                })
            }
            Chosen::Point(id) => Some(Hit::Mark(What::Point(id))),
            _ => None,
        }
    }

    fn unwanted(&self) -> HashSet<What> {
        if self.filter.trim().is_empty() {
            return HashSet::new();
        }
        let notes = self.book.notes.iter();
        let notes = notes.filter(|own| !self.is_wanted(&[&own.name, &own.text, &own.when]));
        let points = quill_book::points::walk(&self.book.points).into_iter();
        let points = points.filter(|(_, own)| !self.is_wanted(&[&own.text]));
        let points = points.map(|(_, own)| What::Point(own.id));
        notes.map(|own| What::Event(own.id)).chain(points).collect()
    }

    pub fn spot_of(&self, hit: Hit, text: f32) -> Option<Point> {
        let (drawing, sight) = (self.drawing(), self.sight(text));
        match hit {
            Hit::Mark(what) => {
                let own = drawing.mark(what)?;
                Some(sight.point((own.x, own.lane)))
            }
            Hit::Line(id) => {
                let lane = drawing.lane_of(quill_book::lanes::Row::Line(id))?;
                Some(Point::new(sight.names(), sight.y(lane)))
            }
        }
    }
}

impl App {
    pub fn drawn_or_list<'a>(&self, project: &Project) -> Element<'a> {
        let style = self.style;
        let is_drawn = project.is_drawn();
        let button = |name: &'static str, own: bool| {
            let look = if own == is_drawn {
                Look::Selected
            } else {
                Look::Outlined
            };
            text_button(style, name, look, Some(Message::Lanes(Act::Draw(own))))
        };
        row![button("Drawn", true), button("List", false)]
            .spacing(8)
            .into()
    }

    fn zoom_of_lanes<'a>(&self, project: &Project) -> Element<'a> {
        let style = self.style;
        let act = |act: Act| Some(Message::Lanes(act));
        let zoom = format!("{:.0} %", project.lanes.zoom * 100.0);
        let zoom = muted(style, zoom).size(style.size * SMALL);
        let buttons = row![
            symbol_button(
                style,
                "minus",
                "Smaller (Ctrl and the wheel)",
                false,
                act(Act::Zoom(1.0 / STEP, None))
            ),
            container(zoom).center_x(style.size * 3.6),
            symbol_button(
                style,
                "plus",
                "Larger (Ctrl and the wheel)",
                false,
                act(Act::Zoom(STEP, None))
            ),
            text_button(style, "Fit", Look::Flat, act(Act::Fit)),
        ];
        let buttons = container(buttons.spacing(4).align_y(Center));
        let buttons = opaque(buttons.padding(3).style(move |_| raised(style)));
        let place = container(buttons).padding(14).width(Fill).height(Fill);
        place.align_x(Right).align_y(Bottom).into()
    }

    pub fn drawn<'a>(&'a self, project: &'a Project) -> Element<'a> {
        let drawing = project.drawing();
        let board = Board {
            style: self.style,
            sight: project.sight(self.style.size),
            chosen: project.hit_chosen(),
            over: project.lanes.over,
            here: project.here_in(&drawing),
            faded: project.unwanted(),
            lifted: self.lifted.as_ref().and_then(lifted),
            drawing,
        };
        let layers = stack![
            Element::from(Pane(board)),
            self.zoom_of_lanes(project),
            self.lanes_card(project)
        ];
        container(layers).id(DRAWN).width(Fill).height(Fill).into()
    }
}
