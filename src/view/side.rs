use crate::app::command::Command;
use crate::app::fields::{Chosen, Key, card, note};
use crate::app::popup::{Target, line_id};
use crate::app::project::{Project, Section, labels};
use crate::app::{App, Line, Message};
use crate::kit::{
    Element, Named, SMALL, Style, adder, calm, choice, clipped, fade, input, input_style, label,
    muted, named, row_button, scroll, small, spot, symbol, symbol_button, wrapped,
};
use crate::spelling::{Where, asks};
use crate::view::list::face;
use crate::view::times::is_event;
use iced::advanced::text::highlighter::PlainText;
use iced::keyboard::key::{Key as Pressed, Named as Press};
use iced::widget::text_editor::{self, Binding, KeyPress, TextEditor};
use iced::widget::{column, container, row, space};
use iced::{Background, Border, Center, Color, Fill, Top};
use quill_book::{Card, Field, Kind, Note, Shift, State, Step};

const FIELDS: [(Field, &str, &str); 8] = [
    (Field::Age, "Age", ""),
    (Field::Who, "Who this is", "In one or two sentences"),
    (Field::Look, "Looks", "What one sees first"),
    (Field::Speech, "Speaks", "Words, tone, habits"),
    (Field::Wants, "Wants", ""),
    (Field::Hides, "Hides", "What nobody knows"),
    (Field::History, "History", ""),
    (
        Field::Arc,
        "Way through the book",
        "How this person changes",
    ),
];

pub fn field_style(style: Style, status: text_editor::Status, is_bare: bool) -> text_editor::Style {
    let has_focus = matches!(status, text_editor::Status::Focused { .. });
    let is_over = matches!(status, text_editor::Status::Hovered);
    let edge = match (has_focus, is_bare, is_over) {
        (true, _, _) => style.accent,
        (false, true, false) => Color::TRANSPARENT,
        _ => style.border,
    };
    let ground = if is_bare && !has_focus {
        Color::TRANSPARENT
    } else {
        style.surface
    };
    text_editor::Style {
        background: Background::Color(ground),
        border: Border {
            color: edge,
            width: 1.0,
            radius: style.radius.into(),
        },
        placeholder: fade(style.muted, 0.7),
        value: style.text,
        selection: fade(style.accent, 0.35),
    }
}

fn inset(is_bare: bool) -> [u16; 2] {
    if is_bare { [4, 6] } else { [6, 10] }
}

fn has_focus(press: &KeyPress) -> bool {
    matches!(press.status, text_editor::Status::Focused { .. })
}

fn bound(press: KeyPress) -> Option<Binding<Message>> {
    if has_focus(&press) && press.key == Pressed::Named(Press::Tab) {
        return Some(Binding::Custom(Message::Next(press.modifiers.shift())));
    }
    Binding::from_key_press(press)
}

fn point_command(press: &KeyPress, id: u32, is_empty: bool) -> Option<Command> {
    let Pressed::Named(key) = press.key else {
        return None;
    };
    let keys = press.modifiers;
    Some(match key {
        Press::Enter => Command::NewPoint(Some(id)),
        Press::Tab if keys.shift() => Command::ShiftPoint(id, Shift::Out),
        Press::Tab => Command::ShiftPoint(id, Shift::In),
        Press::ArrowUp if keys.alt() => Command::ShiftPoint(id, Shift::Up),
        Press::ArrowDown if keys.alt() => Command::ShiftPoint(id, Shift::Down),
        Press::ArrowUp if keys.is_empty() => Command::Beside(id, true),
        Press::ArrowDown if keys.is_empty() => Command::Beside(id, false),
        Press::Backspace if is_empty => Command::RemovePoint(id),
        _ => return None,
    })
}

impl App {
    pub(super) fn editor<'a>(
        &'a self,
        project: &'a Project,
        key: &Key,
        hint: &'a str,
        is_bare: bool,
    ) -> Option<TextEditor<'a, PlainText, Message>> {
        let style = self.style;
        let own = key.clone();
        let editor = iced::widget::text_editor(project.fields.content(key)?)
            .id(key.id())
            .placeholder(hint)
            .size(style.size)
            .font(style.font)
            .padding(inset(is_bare))
            .on_action(move |action| Message::Field(own.clone(), action))
            .key_binding(bound)
            .style(move |_, status| field_style(style, status, is_bare));
        Some(editor)
    }

    pub(super) fn checked<'a>(
        &self,
        editor: Option<TextEditor<'a, PlainText, Message>>,
        key: Key,
        is_bare: bool,
    ) -> Element<'a> {
        match editor {
            Some(editor) => {
                let own = Where::Field(key);
                calm(asks(self.marked(editor, &own), own, inset(is_bare)))
            }
            None => space().into(),
        }
    }

    pub(super) fn boxed<'a>(
        &'a self,
        project: &'a Project,
        key: &Key,
        hint: &'a str,
    ) -> Element<'a> {
        let editor = self.editor(project, key, hint, false);
        self.checked(editor, key.clone(), false)
    }

    pub(crate) fn field<'a>(
        &'a self,
        project: &'a Project,
        key: Key,
        title: &'a str,
        hint: &'a str,
    ) -> Element<'a> {
        let title = small(self.style, title);
        column![title, self.boxed(project, &key, hint)]
            .spacing(4)
            .width(Fill)
            .into()
    }

    pub(super) fn line_field<'a>(
        &'a self,
        project: &'a Project,
        key: Key,
        hint: &'a str,
    ) -> Element<'a> {
        let editor = self.editor(project, &key, hint, true);
        self.checked(editor, key, true)
    }

    pub(super) fn point_field<'a>(&'a self, project: &'a Project, id: u32) -> Element<'a> {
        let key = Key::Point(id);
        let Some(editor) = self.editor(project, &key, "What happens", true) else {
            return space().width(Fill).into();
        };
        let is_empty = project.fields.text(&key).is_empty();
        let editor = editor.key_binding(move |press| {
            let command = point_command(&press, id, is_empty).filter(|_| has_focus(&press));
            match command {
                Some(command) => Some(Binding::Custom(Message::Do(command))),
                None => Binding::from_key_press(press),
            }
        });
        self.checked(Some(editor), key, true)
    }

    pub(super) fn side<'a>(&'a self, project: &'a Project) -> Element<'a> {
        let content = match &project.chosen {
            Chosen::Nothing => None,
            Chosen::Card(name) => {
                let own = card(&project.book, name);
                own.map(|card| self.card(project, card))
            }
            Chosen::Note(id) => note(&project.book, *id).map(|note| self.note(project, note)),
            Chosen::Point(id) => {
                let own = project.book.point(*id);
                own.map(|point| self.point_details(project, point))
            }
        };
        content.unwrap_or_else(|| space().into())
    }

    pub(super) fn side_head<'a>(&'a self, title: Element<'a>, target: Target) -> Element<'a> {
        let style = self.style;
        let dots = container(symbol("ellipsis", 18.0, style.text))
            .center_x(28)
            .center_y(28);
        let more = spot(dots, true, move |at| Message::Menu(target.clone(), at));
        let close = Some(Message::Choose(Chosen::Nothing));
        let close = symbol_button(style, "x", "Close", false, close);
        row![container(title).width(Fill), more, close]
            .spacing(4)
            .align_y(Center)
            .padding([8, 10])
            .into()
    }

    fn card<'a>(&'a self, project: &'a Project, card: &'a Card) -> Element<'a> {
        let style = self.style;
        let is_free = project.is_name_free();
        let name = input(style, line_id(Line::Name), "Name", &project.name, |text| {
            Message::Type(Line::Name, text)
        })
        .on_submit(Message::Do(Command::TakeCardName))
        .style(move |_, status| {
            let mut own = input_style(style, status);
            if !is_free {
                own.border.color = style.danger;
            }
            own
        });
        let title = row![face(style, card, 34.0), name]
            .spacing(10)
            .align_y(Center);
        let taken = if is_free {
            ""
        } else {
            "This name is empty or belongs to somebody else."
        };
        let taken = small(style, taken)
            .color(style.danger)
            .height(style.size * 1.2);
        let others = self.field(project, Key::Others, "Also called", "Separated by commas");
        let mut parts = column![taken, others].spacing(12);
        for (field, title, hint) in FIELDS {
            parts = parts.push(self.field(project, Key::Card(field), title, hint));
        }
        parts = parts
            .push(self.relations(project, card))
            .push(self.steps(project, "What the story did", &card.steps))
            .push(self.field(project, Key::Page, "Free page", "Everything else"))
            .push(self.links(project))
            .push(self.places(project));
        let head = self.side_head(title.into(), Target::Card(card.name.clone()));
        let body = scroll(style, parts.padding([0, 14])).height(Fill);
        column![head, body].into()
    }

    fn relations<'a>(&'a self, project: &'a Project, card: &'a Card) -> Element<'a> {
        let style = self.style;
        let mut parts = column![small(style, "Relations")].spacing(6);
        for (place, relation) in card.relations.iter().enumerate() {
            let drop = Some(Message::Do(Command::RemoveRelation(place)));
            let drop = symbol_button(style, "x", "Remove this relation", false, drop);
            let to = container(label(style, relation.to.as_str()))
                .width(96)
                .padding([5, 0])
                .clip(true);
            let hint = "sister, owes her money \u{2026}";
            let field = self.line_field(project, Key::Relation(place), hint);
            parts = parts.push(row![to, field, drop].spacing(4).align_y(Top));
        }
        let is_free = |other: &&Card| {
            let mut known = card.relations.iter();
            other.name != card.name && !known.any(|own| own.to == other.name)
        };
        let others = project.book.stage.cast.iter().filter(is_free);
        let others = others.map(|other| named(other.name.clone(), other.name.as_str()));
        let hint = "Add a relation to \u{2026}";
        let add = adder(style, hint, others.collect(), Message::Relate);
        parts.push(add).into()
    }

    fn steps<'a>(&'a self, project: &'a Project, title: &'a str, steps: &'a [Step]) -> Element<'a> {
        let style = self.style;
        let mut parts = column![small(style, title)].spacing(6);
        if steps.is_empty() {
            parts = parts.push(muted(style, "Nothing yet"));
        }
        for (place, step) in steps.iter().enumerate() {
            let drop = Some(Message::Do(Command::RemoveStep(place)));
            let drop = symbol_button(style, "x", "This is not right", false, drop);
            let own = project.book.place_of(step.from);
            let own = own.map(|own| project.book.pieces[own].chapter);
            let from = own.map(|own| project.book.heading(own)).unwrap_or_default();
            let text = column![
                wrapped(style, step.text.as_str()),
                clipped(muted(style, from).size(style.size * SMALL)),
            ];
            parts = parts.push(
                row![text.spacing(2).width(Fill), drop]
                    .spacing(4)
                    .align_y(Top),
            );
        }
        parts.into()
    }

    fn places<'a>(&'a self, project: &'a Project) -> Element<'a> {
        let style = self.style;
        let mut parts = column![small(style, "In the text")].spacing(1);
        if project.around.places.is_empty() {
            parts = parts.push(muted(style, "Not named yet"));
        }
        for own in &project.around.places {
            let count = muted(style, format!("{}\u{d7}", own.count)).size(style.size * SMALL);
            let name = clipped(label(style, project.book.heading(own.chapter)));
            let content = row![name, count].align_y(Center);
            let go = Message::Do(Command::GoTo(own.first));
            parts = parts.push(row_button(style, content, false, go));
        }
        parts.push(space().height(20)).into()
    }

    fn note<'a>(&'a self, project: &'a Project, own: &'a Note) -> Element<'a> {
        let style = self.style;
        let kinds = Section::of(own.kind).kinds().iter();
        let kinds: Vec<Named<Kind>> = kinds.map(|kind| named(*kind, kind.name())).collect();
        let kind = kinds.iter().find(|kind| kind.0 == own.kind).cloned();
        let title = choice(style, kinds, kind, |kind| Message::Kind(kind.0));
        let hint = "What matters most, in a few sentences";
        let mut parts = column![
            self.field(project, Key::Name, "Name", ""),
            self.field(project, Key::Text, "In short", hint),
        ]
        .spacing(12);
        if own.kind.is_line() || own.kind == Kind::Promise {
            let states = State::ALL.map(|state| named(state, state.name())).to_vec();
            let state = states.iter().find(|state| state.0 == own.state).cloned();
            let pick = choice(style, states, state, |state| Message::State(state.0));
            parts = parts.push(column![small(style, "State"), pick].spacing(4));
        }
        let id = own.id;
        if Kind::WORLD.contains(&own.kind) {
            parts = parts.push(self.steps(project, "Later in the story", &own.steps));
        }
        if is_event(own) {
            let hint = "A date, a year, or \u{201c}before the war\u{201d}";
            let to = move |chapter| Command::NoteChapter(id, chapter);
            parts = parts
                .push(self.field(project, Key::When, "When", hint))
                .push(self.chapter_choice(project, "Comes up in", own.chapter, to))
                .push(self.lines_touched(project, own));
        }
        if is_event(own) || own.kind == Kind::Promise {
            let to = move |name, is_in| Command::Knows(id, name, is_in);
            parts = parts.push(self.people(project, "Who knows it", &own.knows, to));
        }
        for name in labels(own) {
            let title = wrapped(style, name.clone())
                .size(style.size * SMALL)
                .color(style.muted);
            let field = self.boxed(project, &Key::Extra(name), "");
            parts = parts.push(column![title, field].spacing(4));
        }
        parts = parts
            .push(self.field(project, Key::Page, "Free page", "Everything else"))
            .push(self.links(project))
            .push(self.places(project));
        let head = self.side_head(title, Target::Note(own.id));
        let body = scroll(style, parts.padding([4, 14])).height(Fill);
        column![head, body].into()
    }
}
