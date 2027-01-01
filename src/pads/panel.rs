use super::{Open, Paper, Take};
use crate::app::command::Command;
use crate::app::popup::Target;
use crate::app::project::Project;
use crate::app::windows::What;
use crate::app::{App, Message};
use crate::kit::{
    Element, Look, Panel, clipped, filled, grip, hinted, label, line, raised, row_button, scroll,
    small, symbol, symbol_button, text_button, upright, wrapped,
};
use crate::page::page;
use crate::settings::Split;
use crate::view::list::{dots, head, number, two_lines, with_menu};
use iced::widget::{column, container, opaque, responsive, row, space, stack, tooltip};
use iced::{Bottom, Center, Fill, Point, Size};
use quill_book::Pad;
use quill_book::pages::Pick;

const WIDE: f32 = 760.0;
const STATE: f32 = 1000.0;
const NAMES: f32 = 600.0;
const WORDS: f32 = 750.0;
const USED: f32 = 880.0;
const TOOLS: f32 = 400.0;
const SEND: &str = "The text becomes your turn at the place of the pad, and the other side answers";
const ASK: &str = "Ask about the book as of the place of this pad. What is selected is quoted";
const CHECK: &str = "Check the spelling, or compare the text with the book";
const HIGH: f32 = 40.0;
const OTHERS: f32 = 80.0;
const LEAST_PAGE: Size = Size::new(200.0, 110.0);
const LEAST_PAD: Size = Size::new(320.0, 220.0);
const SPLITS: [(Split, &str, &str); 3] = [
    (Split::Whole, "square", "Only the pad"),
    (Split::Below, "rows-2", "The page above the pad"),
    (Split::Beside, "columns-2", "The page beside the pad"),
];

fn part(whole: f32, part: f32, page: f32, pad: f32) -> f32 {
    let most = (whole - page).max(0.0);
    (whole * part).clamp(pad.min(most), most).round()
}

fn first_words(pad: &Pad) -> String {
    let text = quill_book::mark::unmarked(&quill_book::words::short(&pad.text, 200));
    if text.trim().is_empty() {
        "Empty".into()
    } else {
        text
    }
}

impl App {
    pub(crate) fn writing<'a>(&'a self, project: &'a Project) -> Element<'a> {
        let Some(id) = project.pad_shown() else {
            let page = self.page_to_pin(project);
            let room = self.size.height - OTHERS;
            return self.with_checks(project, Paper::Page, page, self.middle_width(), room);
        };
        let style = self.style;
        let (split, pads) = (project.split, self.settings.pads);
        responsive(move |size| {
            let on_page = |message| Message::On(Paper::Page, Box::new(message));
            let page = |room: f32| {
                let page = self.page_to_pin(project);
                let page = self.with_checks(project, Paper::Page, page, size.width, room);
                container(page.map(on_page))
            };
            match split {
                Split::Whole => self.pad_panel(project, id, size, false),
                Split::Below => {
                    let height = part(size.height, pads.below, LEAST_PAGE.height, LEAST_PAD.height);
                    let own = Size::new(size.width, height);
                    let whole = size.height;
                    let edge = grip(style, height, Panel::Below, move |height| {
                        Message::PadPart(height / whole)
                    });
                    let pad = self.pad_panel(project, id, own, false);
                    column![
                        page(whole - height).height(Fill),
                        edge,
                        container(pad).height(height)
                    ]
                    .into()
                }
                Split::Beside => {
                    let width = part(size.width, pads.beside, LEAST_PAGE.width, LEAST_PAD.width);
                    let own = Size::new(width, size.height);
                    let whole = size.width;
                    let edge = grip(style, width, Panel::Right, move |width| {
                        Message::PadPart(width / whole)
                    });
                    let pad = self.pad_panel(project, id, own, false);
                    row![
                        page(size.height).width(Fill),
                        edge,
                        container(pad).width(width)
                    ]
                    .into()
                }
            }
        })
        .into()
    }

    fn page_to_pin<'a>(&'a self, project: &'a Project) -> Element<'a> {
        let page = self.page(project);
        let Some(pad) = project.moving.and_then(|id| project.book.pad(id)) else {
            return page;
        };
        let style = self.style;
        let text = format!(
            "Click the place in the book for \u{201c}{}\u{201d}. The line shows where it goes.",
            pad.name
        );
        let cancel = Some(Message::Do(Command::MovePin(pad.id)));
        let cancel = text_button(style, "Cancel (Escape)", Look::Outlined, cancel);
        let hint = row![container(wrapped(style, text)).max_width(420), cancel];
        let hint = container(hint.spacing(12).align_y(Center))
            .padding([8, 14])
            .style(move |_| raised(style));
        let place = container(opaque(hint))
            .width(Fill)
            .height(Fill)
            .align_x(Center)
            .align_y(Bottom)
            .padding([24, 20]);
        stack![page, place].into()
    }

    pub(crate) fn pad_panel<'a>(
        &'a self,
        project: &'a Project,
        id: u32,
        size: Size,
        is_own: bool,
    ) -> Element<'a> {
        let (Some(own), Some(pad)) = (project.open(id), project.book.pad(id)) else {
            return space().into();
        };
        let paper = Paper::Pad(id);
        let window = self.window_of(What::Pad(id)).unwrap_or(self.home);
        let shown = page(&own.page, paper.id(), self.style.paint(), Message::Act)
            .on_menu(|at| Message::Menu(Target::Text, at))
            .quiet(self.is_menu_in(window));
        let mut layers = stack![iced::Element::new(shown)];
        if own.finding.is_open {
            layers = layers.push(self.find_bar(project, &own.finding, &own.page, paper));
        }
        let room = size.height - HIGH * 3.0;
        let parts = column![
            is_own.then(|| self.pad_tools(project, own)),
            self.pad_head(project, pad, size, is_own),
            self.with_checks(project, paper, layers, size.width, room),
            self.pad_foot(project, own, pad, size, is_own)
        ];
        Element::from(parts).map(move |message| Message::On(paper, Box::new(message)))
    }

    fn has_width(&self, size: Size, wide: f32) -> bool {
        size.width >= wide * self.style.size / 14.0
    }

    fn pad_band<'a>(&self, content: impl Into<Element<'a>>, rows: f32) -> Element<'a> {
        let style = self.style;
        container(content)
            .height(HIGH * rows)
            .center_y(HIGH * rows)
            .width(Fill)
            .padding([0, 8])
            .style(move |_| filled(style.sidebar))
            .into()
    }

    fn pad_tools<'a>(&'a self, project: &'a Project, own: &'a Open) -> Element<'a> {
        let style = self.style;
        let paper = Paper::Pad(own.id);
        let (has_back, has_ahead) = (project.has_back_on(paper), project.has_ahead_on(paper));
        let divider = || container(upright(style)).padding([10, 4]);
        let size = small(style, format!("{:.0} %", self.settings.page_size * 100.0));
        let back = Message::Beside(What::Pad(own.id), false);
        let hint = "Back into the window of the book";
        let tools = row![
            self.tool("undo-2", "Undo (Ctrl+Z)", false, Command::Back, has_back),
            self.tool("redo-2", "Redo (Ctrl+Y)", false, Command::Ahead, has_ahead),
            divider(),
            self.look_tools(&own.page, true),
            space().width(Fill),
            self.tool(
                "search",
                "Find in the pad (Ctrl+F)",
                own.finding.is_open,
                Command::Find,
                true
            ),
            self.spelling_tool(),
            self.tool("minus", "Smaller (Ctrl+-)", false, Command::Zoom(-1), true),
            container(size).center_x(style.size * 3.4),
            self.tool("plus", "Larger (Ctrl++)", false, Command::Zoom(1), true),
            divider(),
            symbol_button(style, "app-window", hint, true, Some(back)),
        ];
        let tools = self.pad_band(tools.align_y(Center), 1.0);
        column![tools, line(style)].into()
    }

    pub(crate) fn look_tools<'a>(
        &self,
        page: &crate::page::Page,
        is_possible: bool,
    ) -> Element<'a> {
        let is_on = |pick: Pick| is_possible && page.is_picked(pick);
        let (italic, bold) = (is_on(Pick::Italic), is_on(Pick::Bold));
        let scene = "Scene break (Ctrl+Enter)";
        row![
            self.tool(
                "italic",
                "Italics (Ctrl+E)",
                italic,
                Command::Italic,
                is_possible
            ),
            self.tool("bold", "Bold (Ctrl+B)", bold, Command::Bold, is_possible),
            self.tool("asterisk", scene, false, Command::Scene, is_possible),
        ]
        .into()
    }

    fn pad_head<'a>(
        &'a self,
        project: &'a Project,
        pad: &'a Pad,
        size: Size,
        is_own: bool,
    ) -> Element<'a> {
        let style = self.style;
        let id = pad.id;
        let is_wide = self.has_width(size, WIDE);
        let taken = if is_own { 40.0 } else { 210.0 };
        let taken = taken + if is_wide { style.size * 24.0 } else { 0.0 };
        let letters = ((size.width - taken) / (style.size * 0.54)).max(8.0) as usize;
        let is_moving = project.moving == Some(id);
        let place = if is_moving {
            "Click the place in the book".to_owned()
        } else {
            quill_book::words::short(&project.pin_name(id), letters)
        };
        let colour = if pad.is_moved || is_moving {
            style.mark
        } else {
            style.muted
        };
        let place = row![
            symbol("pin", 16.0, colour),
            clipped(label(style, place).color(colour))
        ];
        let place = place.spacing(6).align_y(Center).width(Fill);
        let button = |name: &'static str, look: Look, command: Command, is_possible: bool| {
            let message = is_possible.then_some(Message::Do(command));
            text_button(style, name, look, message)
        };
        let moving = if is_moving {
            Look::Selected
        } else {
            Look::Flat
        };
        let ways = row![
            button("Show", Look::Flat, Command::ShowPin(id), true),
            button("Move", moving, Command::MovePin(id), true),
            button(
                "To the end of the book",
                Look::Flat,
                Command::PinToEnd(id),
                pad.pin.is_some()
            ),
        ];
        let mut looks = row![];
        if !is_own {
            for (split, name, hint) in SPLITS {
                let is_on = project.split == split;
                looks = looks.push(self.tool(name, hint, is_on, Command::SplitPads(split), true));
            }
            let own = Some(Message::Beside(What::Pad(id), true));
            looks = looks
                .push(symbol_button(style, "app-window", "Own window", false, own))
                .push(self.tool(
                    "x",
                    "Back to the page (F7)",
                    false,
                    Command::ClosePad(id),
                    true,
                ));
        }
        let band = if is_wide {
            self.pad_band(row![place, ways, looks].spacing(6).align_y(Center), 1.0)
        } else {
            let first = row![place, looks].spacing(6).align_y(Center).height(HIGH);
            self.pad_band(column![first, ways.height(HIGH).align_y(Center)], 2.0)
        };
        column![band, line(style)].into()
    }

    fn pad_foot<'a>(
        &'a self,
        project: &'a Project,
        own: &'a Open,
        pad: &'a Pad,
        size: Size,
        is_own: bool,
    ) -> Element<'a> {
        let style = self.style;
        let id = pad.id;
        let has_text = !pad.is_empty();
        let does = |command: Command| has_text.then_some(Message::Do(command));
        let (name, put) = if pad.passage.is_some() {
            ("Back into the chapter", Command::Take(Take::Back(id)))
        } else {
            ("Put into the book", Command::PutPad(id))
        };
        let put = does(put).filter(|_| !project.is_waiting);
        let words = match own.words_selected() {
            0 => format!("{} words", number(own.words)),
            selected => format!("Selected: {} words", number(selected)),
        };
        let used = if pad.is_used { "In the book" } else { "" };
        let slot = |text: String, wide: f32, least: f32| {
            let text = clipped(small(style, text));
            let has_room = self.has_width(size, least);
            has_room.then(|| container(text).width(style.size * wide))
        };
        let state = if project.is_saved() {
            "Saved"
        } else {
            "Not saved yet"
        };
        let has_tools = self.has_width(size, TOOLS);
        let tool = |symbol: &str, hint: &'static str, command: Command, is_possible: bool| {
            has_tools.then(|| self.tool(symbol, hint, false, command, is_possible))
        };
        let more = || dots(Target::Pad(id), style.muted, 30.0);
        let foot = row![
            text_button(style, name, Look::Primary, put),
            self.send_button(id, size),
            self.ask_button(size),
            self.check_button(has_text, size),
            tool("copy", "Copy the text", Command::CopyPad(id), has_text),
            space().width(Fill),
            slot(used.into(), 8.5, USED),
            slot(words, 11.0, WORDS),
            is_own.then(|| slot(state.into(), 7.0, STATE)),
            tool("eraser", "Empty the pad", Command::EmptyPad(id), has_text),
            tool("trash-2", "Delete the pad", Command::RemovePad(id), true),
            (!has_tools).then(more),
        ];
        let foot = self.pad_band(foot.spacing(6).align_y(Center), 1.1);
        column![line(style), foot].into()
    }

    fn send_button(&self, id: u32, size: Size) -> Element<'_> {
        let style = self.style;
        let send = self
            .can_send(id)
            .then_some(Message::Do(Command::SendPad(id)));
        if !self.has_width(size, NAMES) {
            return symbol_button(style, "message", SEND, false, send);
        }
        let button = text_button(style, "Send to the role play", Look::Outlined, send);
        hinted(style, button, SEND, tooltip::Position::Top)
    }

    fn ask_button(&self, size: Size) -> Element<'_> {
        let style = self.style;
        let ask = Some(Message::Do(Command::Ask));
        if !self.has_width(size, NAMES) {
            return symbol_button(style, "message-circle-question-mark", ASK, false, ask);
        }
        let button = text_button(style, "Ask", Look::Outlined, ask);
        hinted(style, button, ASK, tooltip::Position::Top)
    }

    fn check_button(&self, has_text: bool, size: Size) -> Element<'_> {
        let style = self.style;
        let menu = has_text.then_some(Message::Menu(Target::Checks, Point::ORIGIN));
        if !self.has_width(size, NAMES) {
            return symbol_button(style, "spell-check", CHECK, false, menu);
        }
        let button = text_button(style, "Check", Look::Outlined, menu);
        hinted(style, button, CHECK, tooltip::Position::Top)
    }

    pub(crate) fn pads_list<'a>(&'a self, project: &'a Project) -> Element<'a> {
        let style = self.style;
        let new = self.tool("plus", "New scratch pad", false, Command::NewPad, true);
        let top = head(style, "Scratch pads", vec![new]);
        if project.book.pads.is_empty() {
            let text = "A scratch pad is a page to write and correct on. It is not part of the \
                        book until its text is put in. It is kept with the book.";
            let first = Some(Message::Do(Command::NewPad));
            let first = text_button(style, "New scratch pad", Look::Primary, first);
            let parts = column![wrapped(style, text).color(style.muted), first];
            return column![top, parts.spacing(12).padding([4, 14])].into();
        }
        let pads = project.book.pads.iter().rev();
        let pads = pads.filter(|pad| project.is_wanted(&[&pad.name, &pad.text]));
        let rows = pads.map(|pad| self.pad_row(project, pad));
        let rows = column(rows).spacing(1).padding([0, 6]);
        column![
            top,
            self.filter(project),
            space().height(6),
            scroll(style, rows).height(Fill)
        ]
        .into()
    }

    fn pad_row<'a>(&'a self, project: &'a Project, pad: &'a Pad) -> Element<'a> {
        let style = self.style;
        let is_own = self.window_of(What::Pad(pad.id)).is_some();
        let is_shown = project.pad_shown() == Some(pad.id);
        let name = if pad.name.trim().is_empty() {
            "Without a name"
        } else {
            &pad.name
        };
        let lines = two_lines(style, name, &first_words(pad), is_shown);
        let sign = match (is_own, pad.is_used) {
            (true, _) => "app-window",
            (false, true) => "check",
            _ => "",
        };
        let sign = container(symbol(sign, 16.0, style.muted)).center_x(18);
        let content = row![lines, sign, space().width(20)].align_y(Center);
        let open = Message::Do(Command::OpenPad(pad.id));
        let button = row_button(style, content, is_shown, open);
        with_menu(style, button, Target::Pad(pad.id), is_shown, 28.0)
    }
}
