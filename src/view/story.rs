use crate::app::command::Command;
use crate::app::project::Project;
use crate::app::{App, Message};
use crate::kit::{Element, SMALL, clipped, line, muted, small, symbol_button, wrapped};
use iced::widget::{column, row};
use iced::{Fill, Top};
use quill_book::{Pad, Relation, Step};

impl App {
    fn pad_beside<'a>(&self, project: &'a Project) -> Option<&'a Pad> {
        let slips = self.desk().slips;
        let mut open = slips.iter().filter(|slip| slip.is_open);
        let only = open.next().filter(|_| open.next().is_none());
        let id = project.pad_shown().or(only.map(|slip| slip.id))?;
        project.book.pad(id)
    }

    fn step<'a>(
        &'a self,
        project: &'a Project,
        (place, step): (usize, &'a Step),
        is_later: bool,
    ) -> Element<'a> {
        let style = self.style;
        let drop = Some(Message::Do(Command::RemoveStep(place)));
        let drop = symbol_button(style, "x", "This is not right", false, drop);
        let own = project.book.place_of(step.from);
        let own = own.map(|own| project.book.pieces[own].chapter);
        let from = own.map(|own| project.book.heading(own)).unwrap_or_default();
        let colour = if is_later { style.muted } else { style.text };
        let text = column![
            wrapped(style, step.text.as_str()).color(colour),
            clipped(muted(style, from).size(style.size * SMALL)),
        ];
        row![text.spacing(2).width(Fill), drop]
            .spacing(4)
            .align_y(Top)
            .into()
    }

    pub(super) fn steps<'a>(
        &'a self,
        project: &'a Project,
        title: &'a str,
        steps: &'a [Step],
    ) -> Element<'a> {
        let style = self.style;
        let pad = self.pad_beside(project);
        let pin = pad.and_then(|pad| pad.pin.as_ref());
        let is_told = pin.map(|pin| project.book.told_before(pin));
        let is_later = |step: &Step| is_told.as_ref().is_some_and(|told| !told(step.from));
        let all = steps.iter().enumerate();
        let (later, before): (Vec<_>, Vec<_>) = all.partition(|own| is_later(own.1));
        let mut parts = column![small(style, title)].spacing(6);
        if before.is_empty() {
            parts = parts.push(muted(style, "Nothing yet"));
        }
        for own in before {
            parts = parts.push(self.step(project, own, false));
        }
        if let Some(pad) = pad.filter(|_| !later.is_empty()) {
            let name = format!("Later than the place of {}", pad.name);
            parts = parts.push(line(style)).push(small(style, name));
        }
        for own in later {
            parts = parts.push(self.step(project, own, true));
        }
        parts.into()
    }

    pub(super) fn stood_then<'a>(
        &'a self,
        project: &'a Project,
        relation: &'a Relation,
    ) -> Option<Element<'a>> {
        let pad = self.pad_beside(project).filter(|_| relation.is_found)?;
        let is_told = project.book.told_before(pad.pin.as_ref()?);
        let known = relation.steps.iter().rfind(|step| is_told(step.from));
        if relation.steps.last().is_none_or(|last| is_told(last.from)) {
            return None;
        }
        let known = known.map_or("nothing yet", |step| step.text.as_str());
        let text = format!("At the place of {}: {known}", pad.name);
        let style = self.style;
        Some(
            wrapped(style, text)
                .size(style.size * SMALL)
                .color(style.muted)
                .into(),
        )
    }
}
