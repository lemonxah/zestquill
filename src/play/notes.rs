use super::Message;
use super::field::Field;
use super::seat::Seat;
use crate::app::project::{Project, Section};
use crate::app::{self, App};
use crate::kit::{
    Element, Look, Named, SMALL, calm, check, choice, input, muted, named, scroll, text_button,
    wrapped,
};
use crate::view::popups::{sheet, title};
use crate::view::side::field_style;
use iced::widget::{Id, column, container, row};
use iced::{Center, Fill};
use quill_mate::{Proposal, Slot};
use serde_json::Value;

const ROOM: f32 = 24.0;

pub struct Entry {
    is_on: bool,
    name: String,
    text: Field,
    own: Proposal,
}

fn name_of(slot: Slot) -> String {
    let name = slot.name();
    let mut letters = name.chars();
    let first = letters.next().map(|first| first.to_uppercase().to_string());
    first.unwrap_or_default() + letters.as_str()
}

fn section_of(slot: Slot) -> Section {
    match slot {
        Slot::Person => Section::Characters,
        Slot::Note(kind) => Section::of(kind),
    }
}

impl Entry {
    fn new(own: Proposal) -> Self {
        Self {
            is_on: true,
            name: own.name.clone(),
            text: Field::new(&own.text),
            own,
        }
    }

    fn is_wanted(&self) -> bool {
        self.is_on && !(self.name.trim().is_empty() && self.text.is_empty())
    }

    fn proposal(&self) -> Proposal {
        Proposal {
            name: self.name.trim().to_owned(),
            text: self.text.text().trim().to_owned(),
            ..self.own.clone()
        }
    }
}

impl Seat {
    pub fn is_reading(&self) -> bool {
        self.play.is_keeping()
    }

    pub fn keep_text(&mut self, project: &mut Project, id: u32, has_mind: bool) {
        let text = self.taken(&project.book, id);
        let pieces = project.book.leaf(self.talk_desk());
        let piece = pieces.iter().find(|piece| piece.id == id);
        let chapter = piece.map(|piece| piece.chapter).filter(|own| *own > 0);
        self.entries.clear();
        self.play.book = project.book.clone();
        self.play.keep(&text, self.chat, chapter);
        self.wake();
        if !has_mind {
            self.play.propose(&Value::Null);
            self.take_entries();
        }
    }

    pub(super) fn take_entries(&mut self) {
        let new = std::mem::take(&mut self.play.proposals).into_iter();
        self.entries.extend(new.map(Entry::new));
    }

    pub fn drop_entries(&mut self) -> bool {
        self.entries.clear();
        let is_reading = self.is_reading();
        if is_reading {
            self.play.drop_keep();
        }
        is_reading
    }

    pub fn change_entry(&mut self, message: Message) {
        match message {
            Message::Entry(place, is_on) => {
                if let Some(entry) = self.entries.get_mut(place) {
                    entry.is_on = is_on;
                }
            }
            Message::EntrySlot(place, slot) => {
                if let Some(entry) = self.entries.get_mut(place) {
                    entry.own.slot = slot;
                }
            }
            Message::EntryName(place, name) => {
                if let Some(entry) = self.entries.get_mut(place) {
                    entry.name = name.chars().take(60).collect();
                }
            }
            Message::EntryText(place, action) => {
                if let Some(entry) = self.entries.get_mut(place) {
                    entry.text.act(action);
                }
            }
            _ => {}
        }
    }

    pub fn accept(&mut self, project: &mut Project) -> Option<String> {
        let entries = std::mem::take(&mut self.entries);
        let wanted = entries.iter().filter(|entry| entry.is_wanted());
        let wanted: Vec<Proposal> = wanted.map(Entry::proposal).collect();
        let first = wanted.first()?;
        let text = match wanted.len() {
            1 => format!("Kept under {}.", section_of(first.slot).name()),
            many => format!("{many} entries were kept."),
        };
        self.play.proposals = wanted;
        self.lend(project, |play| {
            while !play.proposals.is_empty() {
                play.accept_proposal(0);
            }
        });
        Some(text)
    }
}

impl App {
    fn keep_row<'a>(&'a self, place: usize, entry: &'a Entry) -> Element<'a> {
        let style = self.style;
        let own = |message: Message| app::Message::Play(message);
        let tick = check(style, "", entry.is_on, move |is_on| {
            own(Message::Entry(place, is_on))
        });
        let slots: Vec<Named<Slot>> = Slot::ALL
            .iter()
            .map(|(_, slot)| named(*slot, name_of(*slot)))
            .collect();
        let slot = slots.iter().find(|slot| slot.0 == entry.own.slot).cloned();
        let slots = choice(style, slots, slot, move |slot| {
            own(Message::EntrySlot(place, slot.0))
        });
        let id = Id::from(format!("entry name {place}"));
        let name = input(style, id, "Name", &entry.name, move |name| {
            own(Message::EntryName(place, name))
        });
        let text = iced::widget::text_editor(entry.text.content())
            .id(Id::from(format!("entry text {place}")))
            .placeholder("What is kept")
            .size(style.size)
            .font(style.font)
            .padding([6, 10])
            .on_action(move |action| own(Message::EntryText(place, action)))
            .style(move |_, status| field_style(style, status, false));
        let first = row![container(slots).width(style.size * 10.0), name].spacing(6);
        row![
            container(tick).padding([6, 0]),
            column![first, calm(text)].spacing(6).width(Fill)
        ]
        .into()
    }

    pub(crate) fn entries_sheet(&self) -> Element<'_> {
        let style = self.style;
        let seat = self.partner.seat.as_ref();
        let entries = seat.map_or(&[][..], |seat| &seat.entries);
        let is_reading = seat.is_some_and(Seat::is_reading);
        let list: Element = if entries.is_empty() {
            let stand = seat.and_then(|seat| seat.stand(seat.talk_desk()));
            let stand = stand.filter(|_| is_reading);
            let text = stand.map_or("There is nothing to keep.".to_owned(), |own| {
                format!("{own} \u{2026}")
            });
            container(muted(style, text))
                .center_x(Fill)
                .center_y(Fill)
                .into()
        } else {
            let rows = entries.iter().enumerate();
            let rows = rows.map(|(place, entry)| self.keep_row(place, entry));
            let rows = column(rows).spacing(14).padding(iced::Padding {
                right: 14.0,
                ..iced::Padding::ZERO
            });
            scroll(style, rows).into()
        };
        let about = "What is ticked goes to the characters, the world, the events or the story \
                     lines. It can be changed here first. Nothing is written into the text.";
        let many = entries.iter().filter(|entry| entry.is_wanted()).count();
        let count = match many {
            _ if is_reading => String::new(),
            1 => "1 entry".into(),
            many => format!("{many} entries"),
        };
        let keep = (many > 0).then_some(app::Message::Play(Message::Accept));
        let buttons = row![
            container(muted(style, count)).width(Fill),
            text_button(style, "Cancel", Look::Outlined, Some(app::Message::Close)),
            text_button(style, "Keep", Look::Primary, keep),
        ];
        let parts = column![
            title(style, "Keep in the book notes"),
            wrapped(style, about)
                .size(style.size * SMALL)
                .color(style.muted),
            container(list).height(style.size * ROOM),
            buttons.spacing(8).align_y(Center),
        ];
        sheet(style, 600.0, parts)
    }
}
