use super::{Message, Press, Shown};
use crate::app::command::Command;
use crate::app::fields::{Key, Leaf};
use crate::app::project::Project;
use crate::app::{self, App};
use crate::kit::{
    Element, Look, Named, SMALL, button_style, check_if, choice_if, clipped, ended, fade, input,
    label, line, named, scroll, small, symbol_button, text_button, wrapped,
};
use crate::view::list::head;
use iced::widget::text::Wrapping;
use iced::widget::{Id, button, column, container, progress_bar, row, space};
use iced::{Background, Border, Center, Fill, Padding};
use quill_export::{Choice, Face, Kind, Mark, Numbers, Paper, Script, Size, Start};

const TONGUES: [(&str, &str); 15] = [
    ("en", "English"),
    ("en-GB", "English (Britain)"),
    ("en-US", "English (America)"),
    ("af", "Afrikaans"),
    ("nl", "Dutch"),
    ("de", "German"),
    ("fr", "French"),
    ("es", "Spanish"),
    ("it", "Italian"),
    ("pt", "Portuguese"),
    ("sv", "Swedish"),
    ("da", "Danish"),
    ("nb", "Norwegian"),
    ("fi", "Finnish"),
    ("pl", "Polish"),
];

const FIRST: [(Leaf, &str, &str); 2] = [
    (Leaf::Subtitle, "Subtitle", ""),
    (Leaf::Author, "Author", ""),
];

const REST: [(Leaf, &str, &str); 8] = [
    (Leaf::Series, "Series", "Name and number"),
    (Leaf::Publisher, "Publisher", ""),
    (Leaf::Year, "Year", ""),
    (Leaf::Isbn, "ISBN", ""),
    (
        Leaf::Copyright,
        "Copyright page",
        "\u{a9} \u{2026} All rights reserved.",
    ),
    (Leaf::Dedication, "Dedication", "For \u{2026}"),
    (Leaf::Epigraph, "Epigraph", "A quotation before the story"),
    (Leaf::About, "About the author", "At the end of the book"),
];

type Part<T> = fn(&mut Choice) -> &mut T;

fn options<T: Copy>(all: &[T], name: fn(T) -> &'static str) -> Vec<Named<T>> {
    all.iter().map(|own| named(*own, name(*own))).collect()
}

fn tongues(known: &str) -> Vec<Named<String>> {
    let all = TONGUES.iter();
    let mut all: Vec<_> = all.map(|(tag, name)| named((*tag).into(), *name)).collect();
    if !all.iter().any(|own| own.0 == known) {
        let name = if known.is_empty() {
            "Not chosen"
        } else {
            known
        };
        all.insert(0, named(known.to_owned(), name));
    }
    all
}

impl App {
    fn setting<'a, T: Copy + PartialEq + 'static>(
        &self,
        title: &'a str,
        all: Vec<Named<T>>,
        own: &Choice,
        (part, is_possible): (Part<T>, bool),
    ) -> Element<'a> {
        let (style, number, base) = (self.style, self.count, own.clone());
        let chosen = *part(&mut own.clone());
        let pick = choice_if(style, all, &chosen, is_possible, move |value| {
            let mut new = base.clone();
            *part(&mut new) = value;
            app::Message::Export(number, Message::Choice(Box::new(new)))
        });
        column![small(style, title), pick].spacing(4).into()
    }

    fn switched<'a>(
        &self,
        title: &'a str,
        own: &Choice,
        (part, is_possible): (Part<bool>, bool),
    ) -> Element<'a> {
        let (number, base) = (self.count, own.clone());
        let is_on = *part(&mut own.clone());
        let change = is_possible.then_some(move |is_on| {
            let mut new = base.clone();
            *part(&mut new) = is_on;
            app::Message::Export(number, Message::Choice(Box::new(new)))
        });
        check_if(self.style, title, is_on, change)
    }

    fn part_of<'a>(&'a self, project: &'a Project, press: &'a Press) -> Element<'a> {
        let (style, number) = (self.style, self.count);
        let chapters = project.book.chapters.iter().filter(|own| !own.is_out);
        let chapters: Vec<Named<Option<u32>>> = chapters
            .map(|own| named(Some(own.id), project.book.heading(own.id)))
            .collect();
        let list = |first: &str| {
            let mut all = vec![named(None, first)];
            all.extend(chapters.iter().cloned());
            all
        };
        let from = choice_if(style, list("The beginning"), &press.from, true, move |id| {
            app::Message::Export(number, Message::From(id))
        });
        let until = choice_if(style, list("The end"), &press.until, true, move |id| {
            app::Message::Export(number, Message::Until(id))
        });
        let title = |name: &'a str| container(small(style, name)).width(style.size * 2.8);
        column![
            row![title("From"), from].align_y(Center),
            row![title("To"), until].align_y(Center),
        ]
        .spacing(4)
        .into()
    }

    fn own_size<'a>(&'a self, press: &'a Press, is_possible: bool) -> Element<'a> {
        let (style, number) = (self.style, self.count);
        let field = |name: &'static str, text: &'a str, to: fn(String) -> Message| {
            let own = input(style, Id::new(name), name, text, |_| app::Message::Nothing);
            let change = move |text| app::Message::Export(number, to(text));
            own.on_input_maybe(is_possible.then_some(change))
        };
        row![
            field("Width", &press.wide, Message::Wide),
            small(style, "x"),
            field("Height", &press.high, Message::High),
        ]
        .spacing(6)
        .align_y(Center)
        .into()
    }

    fn group<'a>(&self, title: &'a str) -> Element<'a> {
        let title = label(self.style, title).font(self.style.strong);
        container(title).padding(Padding::ZERO.top(12)).into()
    }

    fn cover_row<'a>(&'a self, project: &'a Project) -> Element<'a> {
        let (style, number) = (self.style, self.count);
        let name = project.book.matter.cover.as_str();
        let has_cover = !name.is_empty();
        let text = if has_cover { name } else { "No picture" };
        let own = small(style, text).color(style.text);
        let drop = has_cover.then(|| app::Message::Export(number, Message::DropCover));
        let choose = app::Message::Export(number, Message::AskCover);
        let choose = text_button(style, "Choose \u{2026}", Look::Outlined, Some(choose));
        let row = row![
            clipped(own),
            symbol_button(style, "x", "Without a cover", false, drop),
            choose
        ];
        let title = small(style, "Cover, for e-book, screen and web page");
        column![title, row.spacing(4).align_y(Center)]
            .spacing(4)
            .into()
    }

    fn matter<'a>(&'a self, project: &'a Project) -> Element<'a> {
        let (style, number) = (self.style, self.count);
        let name = Some(app::Message::Do(Command::NameBook(project.folder.clone())));
        let name = symbol_button(style, "pencil", "Change the title", false, name);
        let title = row![ended(style, &project.book.title, style.text), name];
        let title = column![small(style, "Title"), title.align_y(Center)];
        let known = &project.book.language;
        let tongue = choice_if(style, tongues(known), known, true, move |tag| {
            app::Message::Export(number, Message::Language(tag))
        });
        let field = |(leaf, name, hint)| self.field(project, Key::Leaf(leaf), name, hint);
        let first = column(FIRST.into_iter().map(field)).spacing(8);
        let rest = column(REST.into_iter().map(field)).spacing(8);
        column![
            title,
            first,
            column![small(style, "Language"), tongue].spacing(4),
            rest,
            self.cover_row(project)
        ]
        .spacing(8)
        .into()
    }

    fn looks<'a>(&'a self, press: &'a Press, own: &Choice) -> Element<'a> {
        let style = self.style;
        let kind = own.format;
        let is_print = kind == Kind::Print;
        let has_paper = matches!(
            kind,
            Kind::Submission | Kind::WordSubmission | Kind::Word | Kind::OpenDocument
        );
        let has_font = is_print || kind == Kind::Screen;
        let has_looks = kind.has_looks();
        let sizes = options(&Size::ALL, Size::name);
        let fonts = options(&Face::ALL, Face::name);
        let papers = options(&Paper::ALL, Paper::name);
        let numbers = options(&Numbers::ALL, Numbers::name);
        let starts = options(&Start::ALL, Start::name);
        let marks = options(&Mark::ALL, Mark::name);
        let right = "Chapters begin at the right";
        column![
            self.group("Pages"),
            self.setting("Size", sizes, own, (|own| &mut own.size, is_print)),
            small(style, "Own size, in inches or with mm"),
            self.own_size(press, is_print && own.size == Size::Own),
            self.setting("Font", fonts, own, (|own| &mut own.font, has_font)),
            self.switched(right, own, (|own| &mut own.is_right, is_print)),
            self.setting("Paper", papers, own, (|own| &mut own.paper, has_paper)),
            self.group("Chapters"),
            self.setting(
                "Above a chapter",
                numbers,
                own,
                (|own| &mut own.numbers, true)
            ),
            self.setting(
                "First words",
                starts,
                own,
                (|own| &mut own.start, has_looks)
            ),
            self.setting(
                "Between scenes",
                marks,
                own,
                (|own| &mut own.scenes, has_looks)
            ),
            self.switched(
                "Table of contents",
                own,
                (|own| &mut own.has_contents, has_looks)
            ),
        ]
        .spacing(8)
        .into()
    }

    pub(crate) fn press_panel<'a>(&'a self, project: &'a Project) -> Element<'a> {
        let style = self.style;
        let Some(press) = &self.press else {
            return space().into();
        };
        let own = Choice::read(&project.book.export);
        let kind = own.format;
        let is_manuscript = matches!(kind, Kind::Submission | Kind::WordSubmission);
        let small_size = style.size * SMALL;
        let hint = small(style, kind.hint()).wrapping(Wrapping::Word);
        let hint = container(hint).height(small_size * 1.3 * 2.0).clip(true);
        let formats = options(&Kind::ALL, Kind::name);
        let scripts = options(&Script::ALL, Script::name);
        let script: Part<Script> = |own| &mut own.script;
        let contact = "Name, address and e-mail for the first page";
        let parts = column![
            self.setting("Format", formats, &own, (|own| &mut own.format, true)),
            hint,
            self.group("Part of the book"),
            self.part_of(project, press),
            self.looks(press, &own),
            self.group("Front and back"),
            self.matter(project),
            self.group("Manuscript"),
            self.setting("Letters", scripts, &own, (script, is_manuscript)),
            self.field(project, Key::Contact, "Contact", contact),
            space().height(16),
        ]
        .spacing(8)
        .padding([0, 14]);
        column![
            head(style, "Export", Vec::new()),
            scroll(style, parts).height(Fill),
            line(style),
            self.press_foot(project, press)
        ]
        .into()
    }

    fn press_word(press: &Press) -> String {
        match (&press.run, &press.told, &press.shown) {
            (Some(_), ..) => "Writing the file \u{2026}".into(),
            (None, Some(told), _) => told.text.clone(),
            (None, None, Shown::Pages(pages)) => {
                let notes: Vec<String> = pages.notes.iter().map(ToString::to_string).collect();
                notes.join("\n")
            }
            _ => String::new(),
        }
    }

    fn press_foot<'a>(&'a self, project: &'a Project, press: &'a Press) -> Element<'a> {
        let (style, number) = (self.style, self.count);
        let part = press.run.as_ref().map_or(0.0, quill_export::Work::part);
        let bar = progress_bar(0.0..=1.0, part)
            .girth(3)
            .style(move |_| progress_bar::Style {
                background: Background::Color(fade(style.text, 0.12)),
                bar: Background::Color(style.accent),
                border: Border::default(),
            });
        let is_bad = press.told.as_ref().is_some_and(|told| told.is_bad);
        let colour = if is_bad && press.run.is_none() {
            style.danger
        } else {
            style.muted
        };
        let small_size = style.size * SMALL;
        let word = wrapped(style, Self::press_word(press))
            .size(small_size)
            .color(colour)
            .width(Fill);
        let word = scroll(style, word).height(small_size * 1.3 * 4.0);
        let has_text = project.book.chapters.iter().any(|own| !own.is_out);
        let (name, look, message) = if press.run.is_some() {
            ("Stop", Look::Outlined, Some(Message::Stop))
        } else {
            let ask = has_text.then_some(Message::Ask);
            ("Export \u{2026}", Look::Primary, ask)
        };
        let name = iced::widget::text(name).size(style.size).font(style.font);
        let go = button(name.width(Fill).align_x(Center))
            .padding([6, 12])
            .width(Fill)
            .on_press_maybe(message.map(|own| app::Message::Export(number, own)))
            .style(move |_, status| button_style(style, look, status));
        let folder = press.folder.clone();
        let folder = folder.map(|own| app::Message::Do(Command::ShowFolder(own)));
        let folder = symbol_button(style, "folder-open", "Show the folder", false, folder);
        column![bar, word, row![go, folder].spacing(6).align_y(Center)]
            .spacing(8)
            .padding([10, 14])
            .into()
    }
}
