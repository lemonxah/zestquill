use super::marks::{GROUPS, UNSORTED, of_group};
use super::{ENTRIES, FIELDS, Message};
use crate::app::{self, App};
use crate::kit::{
    Element, Look, SMALL, adder, calm, check, choice, clipped, ended, ended_small, fade, hinted,
    input, label, line, named, row_button, scroll, small, symbol, text_button, upright, wrapped,
};
use crate::play::Field;
use crate::view::list::number;
use crate::view::side::field_style;
use iced::widget::{Id, column, container, row, space, text_editor, tooltip};
use iced::{Center, Fill, Padding, Right};
use quill_book::words::short;
use quill_mate::lore::{
    Choice, Clash, Filled, Found, Lore, Pick, Slot, Sort, Spot, Target, spoken,
};

const GROUP: f32 = 16.0;
const LIST: f32 = 21.0;
const ROW: f32 = 2.3;
const NAME: f32 = 10.0;
const QUOTES: usize = 3;
const LONG: usize = 240;
const AROUND: usize = 1500;
const MOST: usize = 2000;

fn own(message: Message) -> app::Message {
    app::Message::Lore(message)
}

fn hidden(count: usize) -> Option<String> {
    let more = count.checked_sub(MOST).filter(|more| *more > 0)?;
    Some(format!("Not shown here: {} more", number(more)))
}

fn title(found: &Found) -> String {
    let title = short(found.title(), 80);
    if title.is_empty() {
        "Without a name".into()
    } else {
        title
    }
}

fn aim(found: &Found, target: Option<&Target>, name: &dyn Fn(u32) -> String) -> String {
    match target {
        None | Some(Target::New) if found.sort == Sort::Person => "A new character".into(),
        None | Some(Target::New) => "A new entry".into(),
        Some(Target::Card(card)) => format!(
            "Adds to \u{201c}{card}\u{201d}, which is in the book. What stands there stays."
        ),
        Some(Target::Note(id)) => format!(
            "Adds to \u{201c}{}\u{201d}, which is in the book. What stands there stays.",
            short(&name(*id), 50)
        ),
        Some(Target::Part(part)) => {
            format!("Goes to \u{201c}{}\u{201d} on the page Idea", part.name())
        }
        Some(Target::Genre) => "Goes to the genre of the book".into(),
        Some(Target::There) => "This is in the book already. Nothing changes.".into(),
    }
}

fn option<'a>(
    style: crate::kit::Style,
    text: String,
    is_on: bool,
    message: Message,
) -> Element<'a> {
    let colour = if is_on {
        style.selection_text
    } else {
        style.text
    };
    let sign = if is_on { "circle-check" } else { "circle" };
    let sign = symbol(sign, 14.0, colour);
    let text = wrapped(style, text).color(colour).width(Fill);
    let content = row![sign, text].spacing(8).align_y(Center);
    row_button(style, content, is_on, own(message)).into()
}

impl App {
    fn group_rows(&self, lore: &Lore) -> Element<'_> {
        let style = self.style;
        let reader = &self.reader;
        let row_of = |place: usize, name: &'static str, count: usize| -> Element<'_> {
            let is_chosen = reader.group == place;
            let colour = match (is_chosen, count) {
                (true, _) => style.selection_text,
                (false, 0) => fade(style.text, 0.45),
                (false, _) => style.text,
            };
            let count = label(style, number(count)).color(fade(colour, 0.7));
            let content = row![
                clipped(label(style, name).color(colour)),
                container(count).width(style.size * 3.0).align_x(Right),
            ]
            .align_y(Center)
            .height(Fill);
            row_button(style, content, is_chosen, own(Message::Group(place)))
                .height(style.size * ROW)
                .into()
        };
        let groups = GROUPS.iter().enumerate();
        let groups =
            groups.map(|(place, group)| row_of(place, group.name, of_group(lore, place).count()));
        let open = row_of(UNSORTED, "Not sorted in", reader.marks.unsorted.len());
        let parts = column![
            column(groups).spacing(1),
            container(line(style)).padding([6, 4]),
            open
        ];
        let parts = container(parts).padding(8);
        scroll(style, parts)
            .width(style.size * GROUP)
            .height(Fill)
            .into()
    }

    fn entry_mark(&self, found: &Found) -> Element<'_> {
        let style = self.style;
        let mark = self.reader.marks.all.get(&found.id);
        let has_clash = mark.is_some_and(|mark| !mark.clashes.is_empty());
        let is_old = mark.is_some_and(|mark| {
            matches!(
                mark.target,
                Target::Card(_) | Target::Note(_) | Target::There
            )
        });
        let (sign, hint) = match (found.has_doubts() || has_clash, is_old) {
            (true, _) => (
                "message-circle-question-mark",
                "There is something to choose here",
            ),
            (false, true) => ("link", "Goes to something that is in the book already"),
            (false, false) => return space().width(18).into(),
        };
        let sign = container(symbol(sign, 14.0, style.muted)).center_x(18);
        hinted(style, sign, hint, tooltip::Position::Left)
    }

    fn entry_rows(&self, lore: &Lore) -> Element<'_> {
        let style = self.style;
        let all = || of_group(lore, self.reader.group);
        let count = all().count();
        let ticked = all().filter(|found| !found.is_out).count();
        let every = check(
            style,
            "All of them",
            count > 0 && ticked == count,
            |is_in| own(Message::OutAll(is_in)),
        );
        let sum = small(style, format!("{} of {}", number(ticked), number(count)));
        let head = row![
            container(every).width(Fill),
            container(sum).width(style.size * 6.0).align_x(Right)
        ]
        .padding(Padding {
            right: 10.0,
            ..Padding::ZERO
        });
        let rows = all().take(MOST).map(|found| {
            let is_chosen = self.reader.open.id == Some(found.id);
            let id = found.id;
            let tick = check(style, "", !found.is_out, move |is_in| {
                own(Message::Out(id, is_in))
            });
            let colour = match (is_chosen, found.is_out) {
                (true, _) => style.selection_text,
                (false, true) => fade(style.text, 0.5),
                (false, false) => style.text,
            };
            let name = container(ended(style, &title(found), colour)).center_y(Fill);
            let name = row_button(style, name, is_chosen, own(Message::Entry(id)))
                .padding([0, 8])
                .height(style.size * ROW);
            row![tick, name, self.entry_mark(found)]
                .spacing(2)
                .align_y(Center)
                .into()
        });
        let more = hidden(count).map(|text| small(style, text).into());
        let rows = column(rows.chain(more)).spacing(1).padding(Padding {
            right: 10.0,
            ..Padding::ZERO
        });
        column![
            container(head.align_y(Center)).height(style.size * ROW),
            scroll(style, rows).id(Id::new(ENTRIES)).height(Fill)
        ]
        .spacing(6)
        .into()
    }

    fn spot_rows(&self, lore: &Lore) -> Element<'_> {
        let style = self.style;
        let spots = self.reader.marks.unsorted.iter().enumerate();
        let more = hidden(spots.len()).map(|text| small(style, text).into());
        let rows = spots.take(MOST).map(|(place, spot)| {
            let is_chosen = self.reader.open.spot == Some(place);
            let colour = if is_chosen {
                style.selection_text
            } else {
                style.text
            };
            let text = short(&spoken(*spot, &lore.sources), 80);
            let text = container(ended(style, &text, colour)).center_y(Fill);
            row_button(style, text, is_chosen, own(Message::Spot(place)))
                .padding([0, 8])
                .height(style.size * ROW)
                .into()
        });
        let rows = column(rows.chain(more)).spacing(1).padding(Padding {
            right: 10.0,
            ..Padding::ZERO
        });
        let about = small(style, "What led to no entry");
        column![
            container(about).center_y(style.size * ROW),
            scroll(style, rows).id(Id::new(ENTRIES)).height(Fill)
        ]
        .spacing(6)
        .into()
    }

    fn quotes(&self, lore: &Lore, field: &Filled) -> Option<Element<'_>> {
        let style = self.style;
        let facts = field.facts.iter().filter(|fact| !field.ways.contains(fact));
        let mut spots: Vec<Spot> = facts.map(|fact| fact.spot).collect();
        if spots.is_empty() {
            return None;
        }
        spots.sort_unstable();
        spots.dedup();
        let more = spots.len().saturating_sub(QUOTES);
        let quotes = spots.iter().take(QUOTES).map(|spot| {
            let text = short(&spoken(*spot, &lore.sources), LONG);
            format!("\u{201c}{text}\u{201d}")
        });
        let mut text = quotes.collect::<Vec<_>>().join(" ");
        if more > 0 {
            text.push_str(&format!(" and {more} more"));
        }
        let text = wrapped(style, text).size(style.size * SMALL);
        Some(text.color(style.muted).into())
    }

    fn ways(&self, lore: &Lore, place: usize, field: &Filled) -> Element<'_> {
        let style = self.style;
        let about = small(style, "The text contradicts itself here. What is right?");
        let mut rows = column![about.color(style.warning)].spacing(2);
        for (at, way) in field.ways.iter().enumerate() {
            let text = short(&spoken(way.spot, &lore.sources), LONG);
            let text = if field.slot.is_one() {
                format!("{}: \u{201c}{text}\u{201d}", way.text)
            } else {
                format!("\u{201c}{text}\u{201d}")
            };
            let pick = Pick::One(at);
            let message = Message::FieldPick(place, pick);
            rows = rows.push(option(style, text, field.is_picked(pick), message));
        }
        if !field.slot.is_one() {
            let message = Message::FieldPick(place, Pick::All);
            let is_on = field.is_picked(Pick::All);
            rows = rows.push(option(style, "All of it".into(), is_on, message));
        }
        let later = "Decide later. It becomes an open question in the book.";
        let message = Message::FieldPick(place, Pick::Open);
        let is_on = field.is_picked(Pick::Open);
        rows.push(option(style, later.into(), is_on, message))
            .into()
    }

    fn clash(&self, place: usize, field: &Filled, clash: &Clash) -> Element<'_> {
        let style = self.style;
        let about = small(style, "The book has something else here:").color(style.warning);
        let book = wrapped(
            style,
            format!("\u{201c}{}\u{201d}", short(&clash.book, LONG)),
        );
        let button = |name: &'static str, choice: Choice| {
            let look = if field.choice == choice {
                Look::Selected
            } else {
                Look::Outlined
            };
            let message = own(Message::FieldChoice(place, choice));
            text_button(style, name, look, Some(message))
        };
        let mut buttons = row![button("Keep what is there", Choice::Book)].spacing(6);
        if !field.slot.is_one() {
            buttons = buttons.push(button("Add this to it", Choice::Both));
        }
        let buttons = buttons.push(button("Take this instead", Choice::Text));
        column![about, book, buttons].spacing(6).into()
    }

    fn field_row<'a>(
        &'a self,
        lore: &Lore,
        found: &Found,
        place: usize,
        content: &'a Field,
    ) -> Element<'a> {
        let style = self.style;
        let Some(field) = found.fields.get(place) else {
            return space().into();
        };
        let slots = found.sort.slots().iter();
        let slots: Vec<_> = slots
            .filter(|slot| **slot != Slot::Tie || field.slot == Slot::Tie)
            .map(|slot| named(*slot, slot.name(found.sort)))
            .collect();
        let chosen = slots.iter().find(|own| own.0 == field.slot).cloned();
        let slots = choice(style, slots, chosen, move |slot| {
            own(Message::FieldSlot(place, slot.0))
        });
        let to = if field.to.is_empty() {
            String::new()
        } else {
            format!("To {}", field.to)
        };
        let tick = check(style, "", !field.is_out, move |is_in| {
            own(Message::FieldOut(place, is_in))
        });
        let head = row![
            tick,
            container(slots).width(style.size * 16.0),
            ended_small(style, &to, style.muted),
        ]
        .spacing(4)
        .align_y(Center);
        let editor = text_editor(content.content())
            .id(Id::from(format!("lore field {place}")))
            .placeholder("Empty")
            .size(style.size)
            .font(style.font)
            .padding([6, 10])
            .on_action(move |action| own(Message::FieldText(place, action)))
            .style(move |_, status| field_style(style, status, false));
        let mut parts = column![calm(editor)].spacing(6);
        parts = parts.push(self.quotes(lore, field));
        if !field.ways.is_empty() {
            parts = parts.push(self.ways(lore, place, field));
        }
        let mark = self.reader.marks.all.get(&found.id);
        let clash = mark.and_then(|mark| {
            let mut all = mark.clashes.iter();
            all.find(|own| own.slot == field.slot && own.to == field.to)
        });
        if let Some(clash) = clash {
            parts = parts.push(self.clash(place, field, clash));
        }
        let inset = Padding {
            left: style.size * 1.2 + 12.0,
            ..Padding::ZERO
        };
        column![head, container(parts).padding(inset)]
            .spacing(6)
            .into()
    }

    fn entry_sheet<'a>(&'a self, lore: &Lore, found: &Found) -> Element<'a> {
        let style = self.style;
        let open = &self.reader.open;
        let sorts: Vec<_> = Sort::ALL.iter().map(|own| named(*own, own.one())).collect();
        let sort = sorts.iter().find(|own| own.0 == found.sort).cloned();
        let sorts = choice(style, sorts, sort, |sort| own(Message::Sort(sort.0)));
        let others = of_group(lore, self.reader.group).filter(|other| other.id != found.id);
        let others = others.map(|other| named(other.id, title(other)));
        let join = adder(style, "Is the same as \u{2026}", others.collect(), |id| {
            own(Message::Join(id))
        });
        let note = |id: u32| {
            let notes = self.project.as_ref().map(|own| &own.book.notes);
            let note = notes.and_then(|notes| notes.iter().find(|note| note.id == id));
            note.map(|note| note.words()).unwrap_or_default()
        };
        let mark = self.reader.marks.all.get(&found.id);
        let aim = aim(found, mark.map(|mark| &mark.target), &note);
        let row_of = |name: &'static str, content: Element<'a>| {
            row![
                container(label(style, name)).width(style.size * NAME),
                content
            ]
            .align_y(Center)
        };
        let mut parts = column![
            clipped(ended(style, &aim, style.muted)).height(style.size * 1.6),
            row![container(sorts).width(Fill), container(join).width(Fill)].spacing(8),
        ]
        .spacing(10);
        if found.sort.is_named() {
            let name = input(style, Id::new("lore name"), "Name", &open.name, |text| {
                own(Message::Name(text))
            });
            parts = parts.push(row_of("Name", name.into()));
        }
        if found.sort.is_asked() {
            let others = input(
                style,
                Id::new("lore others"),
                "Separated by commas",
                &open.others,
                |text| own(Message::Others(text)),
            );
            parts = parts.push(row_of("Other names", others.into()));
        }
        if found.fields.is_empty() {
            let first = found.first().map(|spot| spoken(spot, &lore.sources));
            let text = format!("Only named: \u{201c}{}\u{201d}", first.unwrap_or_default());
            parts = parts.push(wrapped(style, text).color(style.muted));
        }
        let fields = open.fields.iter().enumerate();
        for (place, content) in fields {
            parts = parts.push(self.field_row(lore, found, place, content));
        }
        parts.into()
    }

    fn spot_sheet(&self, lore: &Lore, spot: Spot) -> Element<'_> {
        let style = self.style;
        let text = wrapped(style, spoken(spot, &lore.sources));
        let sorts = Sort::ALL.iter().map(|own| named(*own, own.one()));
        let new = adder(
            style,
            "Make an entry of it \u{2026}",
            sorts.collect(),
            |sort| own(Message::Put(sort)),
        );
        let found = lore.found().iter().filter(|found| found.sort.is_named());
        let found = found.map(|found| named(found.id, title(found)));
        let to = adder(style, "Belongs to \u{2026}", found.collect(), |id| {
            own(Message::PutTo(id))
        });
        let about = "It stays in the book in any case: the whole text is kept as a page under \
                     Notes, Research.";
        let quiet = |text: String| wrapped(style, text).size(style.size * SMALL);
        let around = self.reader.open.around.as_ref().map(|text| {
            let text = quiet(short(text, AROUND)).color(style.muted);
            column![small(style, "The paragraph it stands in"), text].spacing(4)
        });
        column![
            row![container(new).width(Fill), container(to).width(Fill)].spacing(8),
            text,
            around,
            quiet(about.into()).color(style.muted),
        ]
        .spacing(14)
        .into()
    }

    pub(super) fn lore_review(&self) -> Element<'_> {
        let style = self.style;
        let reader = &self.reader;
        let Some(lore) = &reader.lore else {
            return space().into();
        };
        let is_open = reader.group == UNSORTED;
        let list = if is_open {
            self.spot_rows(lore)
        } else {
            self.entry_rows(lore)
        };
        let found = reader.open.id.and_then(|id| lore.entry(id));
        let spot = reader
            .open
            .spot
            .and_then(|at| reader.marks.unsorted.get(at));
        let sheet = match (found, spot) {
            (Some(found), _) => self.entry_sheet(lore, found),
            (None, Some(spot)) => self.spot_sheet(lore, *spot),
            (None, None) => {
                let has_entries = of_group(lore, reader.group).next().is_some();
                let text = match (is_open, reader.marks.unsorted.is_empty()) {
                    (true, true) => "Nothing is left to sort in.",
                    (true, false) => "Choose a sentence on the left.",
                    (false, _) if has_entries => "Choose an entry on the left.",
                    (false, _) => "Nothing of this kind was found.",
                };
                wrapped(style, text).color(style.muted).into()
            }
        };
        let sheet = container(sheet)
            .max_width(style.size * 54.0)
            .padding(Padding {
                top: 12.0,
                right: 22.0,
                bottom: 24.0,
                left: 18.0,
            });
        row![
            self.group_rows(lore),
            upright(style),
            container(list)
                .width(style.size * LIST)
                .height(Fill)
                .padding(Padding {
                    right: 2.0,
                    ..Padding::new(8.0)
                }),
            upright(style),
            scroll(style, sheet)
                .id(Id::new(FIELDS))
                .width(Fill)
                .height(Fill)
        ]
        .into()
    }

    pub(super) fn lore_review_foot(&self) -> Element<'_> {
        let style = self.style;
        let marks = &self.reader.marks;
        let mut text = vec![match marks.ticked {
            1 => "1 entry".into(),
            many => format!("{} entries", number(many)),
        }];
        if marks.adds > 0 {
            text.push(format!(
                "{} of them add to pages of the book",
                number(marks.adds)
            ));
        }
        if marks.open > 0 {
            text.push(match marks.open {
                1 => "1 question stays open".into(),
                many => format!("{} questions stay open", number(many)),
            });
        }
        let text: String = if self.reader.is_taken {
            "This text was taken over. It can be looked through and taken again.".into()
        } else {
            text.join(", ")
        };
        let take = (marks.ticked > 0).then(|| own(Message::Take));
        row![
            ended(style, &text, style.muted),
            self.away_button(),
            text_button(style, "Take over", Look::Primary, take),
        ]
        .spacing(8)
        .align_y(Center)
        .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_that_are_not_shown_are_counted() {
        assert_eq!(hidden(MOST), None);
        let told = hidden(MOST + 1).unwrap();
        assert_eq!(told, "Not shown here: 1 more");
    }
}
