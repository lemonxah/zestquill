use crate::app::command::Command;
use crate::app::fields::{Chosen, Key, card};
use crate::app::popup::Target;
use crate::app::project::Project;
use crate::app::{App, Message, SIDE_POINT};
use crate::kit::{
    Element, SMALL, adder, choice, ended, label, muted, named, row_button, scroll, small, symbol,
    tag,
};
use crate::view::list::face;
use iced::widget::{Id, column, row, space};
use iced::{Center, Fill};
use quill_book::words::short;
use quill_book::{Book, Entry, Kind, Point, Stand};

const NAME: usize = 26;

fn symbol_of(book: &Book, entry: &Entry) -> &'static str {
    match entry {
        Entry::Card(_) => "user",
        Entry::Point(_) => "circle-half",
        Entry::Note(id) => {
            let own = book.notes.iter().find(|note| note.id == *id);
            own.map_or("file-text", |note| {
                crate::app::project::Section::of(note.kind).symbol()
            })
        }
    }
}

impl App {
    pub fn titled_part<'a>(&self, title: &'a str, content: Element<'a>) -> Element<'a> {
        let title = small(self.style, title);
        column![title, content].spacing(4).width(Fill).into()
    }

    pub(super) fn chapter_choice<'a>(
        &self,
        project: &Project,
        title: &'a str,
        known: Option<u32>,
        to: impl Fn(Option<u32>) -> Command + 'a,
    ) -> Element<'a> {
        let mut all = vec![named(None, "none")];
        let headings = project.book.headings().into_iter();
        all.extend(headings.map(|(id, name)| named(Some(id), short(&name, 48))));
        let own = all.iter().find(|own| own.0 == known);
        let own = own.or(all.first()).cloned();
        let content = choice(self.style, all, own, move |own| Message::Do(to(own.0)));
        self.titled_part(title, content)
    }

    pub(super) fn people<'a>(
        &self,
        project: &Project,
        title: &'a str,
        names: &[String],
        to: impl Fn(String, bool) -> Command + 'a,
    ) -> Element<'a> {
        let style = self.style;
        let book = &project.book;
        let tags = names.iter().map(|name| {
            let sign = match card(book, name) {
                Some(own) => face(style, own, 18.0),
                None => symbol("user", 14.0, style.muted),
            };
            let go = Command::GoToEntry(Entry::Card(name.clone()));
            let drop = Message::Do(to(name.clone(), false));
            tag(style, sign, short(name, NAME), Message::Do(go), drop)
        });
        let tags = row(tags).spacing(4).wrap().vertical_spacing(4);
        let others = book.stage.cast.iter().map(|card| &card.name);
        let others = others.filter(|name| !names.contains(name));
        let others = others.map(|name| named(name.clone(), name.as_str()));
        let hint = "Add somebody \u{2026}";
        let add = adder(style, hint, others.collect(), move |name| {
            Message::Do(to(name, true))
        });
        self.titled_part(title, column![tags, add].spacing(6).into())
    }

    fn lines_of<'a>(&self, project: &Project, point: &Point) -> Element<'a> {
        let style = self.style;
        let id = point.id;
        let lines = project.book.notes.iter();
        let lines = lines.filter(|note| Kind::LINES.contains(&note.kind) && note.over.is_none());
        let (own, others): (Vec<_>, Vec<_>) = lines.partition(|own| point.lines.contains(&own.id));
        let tags = own.into_iter().map(|line| {
            let sign = symbol("git-branch", 14.0, style.muted);
            let go = Command::GoToEntry(Entry::Note(line.id));
            let drop = Message::Do(Command::PointLine(id, line.id, false));
            let name = short(&line.words(), NAME);
            tag(style, sign, name, Message::Do(go), drop)
        });
        let tags = row(tags).spacing(4).wrap().vertical_spacing(4);
        let others = others.into_iter();
        let others = others.map(|line| named(line.id, short(&line.words(), 48)));
        let hint = "Add a story line \u{2026}";
        let add = adder(style, hint, others.collect(), move |line| {
            Message::Do(Command::PointLine(id, line, true))
        });
        self.titled_part("Story lines", column![tags, add].spacing(6).into())
    }

    fn entry_row<'a>(&self, project: &Project, entry: &Entry) -> Element<'a> {
        let style = self.style;
        let sign = symbol(symbol_of(&project.book, entry), 14.0, style.muted);
        let name = ended(style, &project.book.entry_name(entry), style.text);
        let content = row![sign, name].spacing(8).align_y(Center);
        let go = Message::Do(Command::GoToEntry(entry.clone()));
        row_button(style, content, false, go).into()
    }

    pub(super) fn links<'a>(&self, project: &Project) -> Element<'a> {
        let style = self.style;
        let list = |title: &'static str, empty: &'static str, all: &[Entry]| {
            let mut parts = column![small(style, title)].spacing(1);
            if all.is_empty() {
                let empty = muted(style, empty).size(style.size * SMALL);
                parts = parts.push(iced::widget::container(empty).padding([5, 8]));
            }
            parts.extend(all.iter().map(|own| self.entry_row(project, own)))
        };
        let around = &project.around;
        column![
            list(
                "Links from here",
                "Write @ and a name to link it",
                &around.links
            ),
            list("Linked from", "Nothing links here", &around.named_by),
        ]
        .spacing(12)
        .into()
    }

    pub(super) fn point_details<'a>(
        &'a self,
        project: &'a Project,
        point: &'a Point,
    ) -> Element<'a> {
        let style = self.style;
        let id = point.id;
        let text = self.editor(project, &Key::Point(id), "What happens", false);
        let text = text.map(|own| own.id(Id::new(SIDE_POINT)));
        let text = self.checked(text, Key::Point(id), false);
        let stands: Vec<_> = Stand::ALL.map(|own| named(own, own.name())).to_vec();
        let stand = stands.iter().find(|own| own.0 == point.stand).cloned();
        let stand = choice(style, stands, stand, move |own| {
            Message::Do(Command::StandPoint(id, own.0))
        });
        let mut parts = column![
            self.titled_part("What happens", text),
            self.titled_part("State", stand),
            self.chapter_choice(project, "In the chapter", point.chapter, move |chapter| {
                Command::LinkPoint(id, chapter)
            }),
            self.people(project, "Characters", &point.cards, move |name, is_in| {
                Command::PointCard(id, name, is_in)
            }),
            self.lines_of(project, point),
        ]
        .spacing(12);
        let inside = point.points.iter().map(|own| {
            let text = if own.text.trim().is_empty() {
                "What happens?".into()
            } else {
                short(&own.text, 80)
            };
            let choose = Message::Choose(Chosen::Point(own.id));
            row_button(style, ended(style, &text, style.text), false, choose).into()
        });
        let inside = column(inside).push(
            crate::kit::text_button(
                style,
                "New point inside",
                crate::kit::Look::Outlined,
                Some(Message::Do(Command::PointUnder(id))),
            )
            .width(Fill),
        );
        parts = parts
            .push(self.titled_part("Inside", inside.spacing(4).into()))
            .push(self.links(project))
            .push(self.lore_places(project, &Entry::Point(id)))
            .push(space().height(20));
        let title = label(style, "Point of the storyline").font(style.strong);
        let head = self.side_head(title.into(), Target::Point(id));
        let body = scroll(style, parts.padding([4, 14])).height(Fill);
        column![head, body].into()
    }
}
