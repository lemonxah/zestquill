use crate::app::command::Command;
use crate::app::fields::Chosen;
use crate::app::popup::Target;
use crate::app::project::{Board, Finding, Project, Section};
use crate::app::{App, Line, Message, PAGE, Told};
use crate::kit::{
    Element, Look, clipped, filled, input, line, raised, small, symbol_button, text_button,
    upright, wrapped,
};
use crate::pads::Paper;
use crate::page::{Page, page};
use crate::view::list::number;
use iced::widget::{Id, column, container, opaque, row, space, stack};
use iced::{Bottom, Center, Fill};

const TOOL: f32 = 40.0;

impl App {
    pub(crate) fn page<'a>(&'a self, project: &'a Project) -> Element<'a> {
        if project.page.is_empty() {
            return self.empty_book();
        }
        let paint = self.style.paint();
        let shown = page(&project.page, Id::new(PAGE), paint, Message::Act)
            .on_menu(|at| Message::Menu(Target::Text, at))
            .on_flag(|id| Message::Do(Command::OpenPad(id)))
            .quiet(self.is_menu_in(self.home));
        let mut layers = stack![iced::Element::new(shown)];
        if project.finding.is_open {
            layers = layers.push(self.find_bar(&project.finding, &project.page, Paper::Page));
        }
        layers.into()
    }

    pub(super) fn centre<'a>(&'a self, project: &'a Project) -> Element<'a> {
        let content = match project.board() {
            _ if project.section == Section::Idea => self.idea(project),
            _ if project.section == Section::Export => self.press_pages(project),
            Some(Board::Outline) => self.outline(project),
            Some(Board::Ties) => self.relationships(project),
            Some(Board::Times) => self.timeline(project),
            None => self.writing(project),
        };
        let mut layers = stack![container(content).width(Fill).height(Fill)];
        if let Some(question) = self.question(project) {
            layers = layers.push(question);
        }
        layers.into()
    }

    pub(crate) fn tool<'a>(
        &self,
        name: &str,
        hint: &'a str,
        is_on: bool,
        command: Command,
        is_possible: bool,
    ) -> Element<'a> {
        let message = is_possible.then_some(Message::Do(command));
        symbol_button(self.style, name, hint, is_on, message)
    }

    pub(super) fn tools<'a>(&'a self, project: &'a Project) -> Element<'a> {
        let style = self.style;
        let is_book = project.is_page_shown();
        let has_card = project.chosen != Chosen::Nothing && !self.is_press_open();
        let paper = project.pad_in_use().map_or(Paper::Page, Paper::Pad);
        let (has_back, has_ahead) = (project.has_back_on(paper), project.has_ahead_on(paper));
        let is_finding = match paper {
            Paper::Page => project.finding.is_open,
            Paper::Pad(id) => project.open(id).is_some_and(|own| own.finding.is_open),
        };
        let is_plain = self.settings.is_manuscript;
        let divider = || container(upright(style)).padding([10, 4]);
        let title = self.way_button(project);
        let size = small(style, format!("{:.0} %", self.settings.page_size * 100.0));
        let list = self.settings.list.is_open;
        let look = "Look of a manuscript or of a book";
        let tools = row![
            self.tool("panel-left", "List (F9)", list, Command::ListPanel, true),
            divider(),
            self.tool("undo-2", "Undo (Ctrl+Z)", false, Command::Back, has_back),
            self.tool("redo-2", "Redo (Ctrl+Y)", false, Command::Ahead, has_ahead),
            divider(),
            self.look_tools(project.page_of(paper), is_book),
            title,
            self.tool(
                "search",
                "Find in the text (Ctrl+F)",
                is_finding,
                Command::Find,
                is_book
            ),
            self.spelling_tool(),
            self.tool("type", look, is_plain, Command::Dress, true),
            self.tool("minus", "Smaller (Ctrl+-)", false, Command::Zoom(-1), true),
            container(size).center_x(style.size * 3.4),
            self.tool("plus", "Larger (Ctrl++)", false, Command::Zoom(1), true),
            divider(),
            self.tool(
                "maximize",
                "Only the page (F11)",
                false,
                Command::OnlyPage,
                is_book
            ),
            self.tool(
                "panel-right",
                "Card (F10)",
                self.is_card_open(),
                Command::SidePanel,
                has_card
            ),
        ]
        .align_y(Center)
        .padding([0, 6])
        .height(TOOL);
        let tools = container(tools)
            .id(super::TOOLS)
            .style(move |_| filled(style.sidebar));
        column![tools, line(style)].into()
    }

    pub(super) fn status<'a>(&'a self, project: &'a Project) -> Element<'a> {
        let style = self.style;
        let size = style.size;
        let count = |name: &'static str, count: usize| {
            let text = format!("{name}: {} words", number(count));
            container(small(style, text)).width(size * 12.5).clip(true)
        };
        let here = project.chapter_here().map_or(0, |id| project.words_in(id));
        let selected = project.words_selected();
        let state = match &project.trouble {
            None if project.is_saved() => "Saved",
            _ => "Not saved yet",
        };
        let state = container(small(style, state)).width(size * 7.5).clip(true);
        let trouble = project.trouble.as_deref().unwrap_or_default();
        let trouble = clipped(small(style, trouble).color(style.danger));
        let here = if selected > 0 {
            count("Selected", selected)
        } else {
            count("Chapter", here)
        };
        let status = row![state, here, count("Book", project.words()), trouble]
            .align_y(Center)
            .spacing(8)
            .padding([0, 12])
            .height((size * 1.9).round());
        let status = container(status)
            .id(super::STATUS)
            .style(move |_| filled(style.sidebar));
        column![line(style), status].into()
    }

    pub(crate) fn find_bar<'a>(
        &'a self,
        finding: &'a Finding,
        page: &'a Page,
        paper: Paper,
    ) -> Element<'a> {
        let style = self.style;
        let many = page.hits.len();
        let count = match (finding.words.is_empty(), many) {
            (true, _) => String::new(),
            (false, 0) => "none".into(),
            (false, many) => format!("{} of {}", page.hit + 1, number(many)),
        };
        let has_hits = many > 0;
        let words = input(
            style,
            paper.line(Line::Find),
            "Find",
            &finding.words,
            |text| Message::Type(Line::Find, text),
        )
        .on_submit(Message::Do(Command::NextHit(false)));
        let new = input(
            style,
            paper.line(Line::New),
            "Replace with",
            &finding.new,
            |text| Message::Type(Line::New, text),
        )
        .on_submit(Message::Do(Command::Replace(false)));
        let button = |name: &'static str, look: Look, command: Command, is_possible: bool| {
            let message = is_possible.then_some(Message::Do(command));
            text_button(style, name, look, message)
        };
        let on = |is_on: bool| {
            if is_on {
                Look::Selected
            } else {
                Look::Outlined
            }
        };
        let (before, after) = (Command::NextHit(true), Command::NextHit(false));
        let first = row![
            words.width(210),
            container(small(style, count)).center_x(style.size * 6.0),
            self.tool(
                "chevron-up",
                "The one before (Shift+F3)",
                false,
                before,
                has_hits
            ),
            self.tool("chevron-down", "The next one (F3)", false, after, has_hits),
            symbol_button(style, "x", "Close (Escape)", false, Some(Message::Escape)),
        ];
        let second = row![
            new.width(210),
            button("Replace", Look::Outlined, Command::Replace(false), has_hits),
            button("All", Look::Outlined, Command::Replace(true), has_hits),
            button("Aa", on(finding.how.is_exact), Command::Exact, true),
            button("Word", on(finding.how.is_whole), Command::Whole, true),
        ];
        let lines = column![
            first.spacing(4).align_y(Center),
            second.spacing(4).align_y(Center)
        ];
        let bar = container(lines.spacing(6))
            .padding(8)
            .style(move |_| raised(style));
        container(opaque(bar))
            .align_right(Fill)
            .padding([10, 22])
            .into()
    }

    fn question<'a>(&'a self, project: &'a Project) -> Option<Element<'a>> {
        let style = self.style;
        let button = |name: &'static str, look: Look, command: Command| {
            text_button(style, name, look, Some(Message::Do(command)))
        };
        let (text, buttons) = if let Some(outside) = project.outside.first() {
            let text = format!(
                "{} was changed by another program. The version that is not taken is kept in \
                 the folder versions/aside.",
                outside.path
            );
            let buttons = row![
                button("Take that one", Look::Primary, Command::Outside(true)),
                button("Keep mine", Look::Outlined, Command::Outside(false)),
            ];
            (text, buttons)
        } else if !project.damages.is_empty() {
            let mut text = String::from("Some files could not be read as they are:\n");
            for damage in project.damages.iter().take(6) {
                text.push_str(&format!("{}: {}\n", damage.path, damage.what));
            }
            text.push_str("A damaged file is kept under another name before a new one is written.");
            let close = button("Close", Look::Outlined, Command::SeenDamages);
            (text, row![close])
        } else {
            return None;
        };
        let content = column![wrapped(style, text), buttons.spacing(8)].spacing(10);
        let card = container(content)
            .padding(14)
            .max_width(520)
            .style(move |_| raised(style));
        let place = container(opaque(card))
            .width(Fill)
            .height(Fill)
            .align_x(Center)
            .align_y(Bottom)
            .padding([24, 20]);
        Some(place.into())
    }

    pub(super) fn told<'a>(&'a self, told: &'a Told) -> Element<'a> {
        let style = self.style;
        let text = container(wrapped(style, told.text.as_str())).max_width(520);
        let mut content = row![text].spacing(12).align_y(Center);
        if let Some(way) = &told.way {
            let undo = Some(Message::Do(way.clone()));
            content = content.push(text_button(style, "Undo", Look::Outlined, undo));
        }
        let card = container(content)
            .padding([8, 14])
            .style(move |_| raised(style));
        let has_foot = self
            .project
            .as_ref()
            .is_some_and(|own| own.pad_shown().is_some());
        let low = if has_foot || told.at != self.home {
            96
        } else {
            44
        };
        let place = container(opaque(card)).center_x(Fill).padding([low, 0]);
        column![space().height(Fill), place].into()
    }
}
