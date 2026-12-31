use super::list::number;
use crate::app::command::Command;
use crate::app::finding::{Finding, Hits};
use crate::app::project::Project;
use crate::app::{App, Line, Message};
use crate::kit::{
    Element, Look, SMALL, check, check_if, clipped, fade, input, line, muted, raised, row_button,
    scroll, small, symbol_button, text_button,
};
use crate::pads::Paper;
use crate::page::Page;
use iced::padding::right;
use iced::widget::text::{Span, Wrapping};
use iced::widget::{column, container, opaque, rich_text, row, space};
use iced::{Center, Fill, never};
use quill_book::find::Hit;

const FIELD: f32 = 210.0;
const BUTTONS: f32 = 17.0;

impl App {
    pub(crate) fn find_bar<'a>(
        &'a self,
        project: &'a Project,
        finding: &'a Finding,
        page: &'a Page,
        paper: Paper,
    ) -> Element<'a> {
        let style = self.style;
        let lines = column![
            self.find_line(finding, page, paper),
            self.replace_line(finding, page, paper),
            finding
                .is_listed
                .then(|| self.hit_list(project, finding, page, paper)),
        ];
        let wide = FIELD + style.size * BUTTONS;
        let bar = container(lines.spacing(6).width(wide))
            .padding(8)
            .style(move |_| raised(style));
        container(opaque(bar))
            .align_right(Fill)
            .padding([10, 22])
            .into()
    }

    fn find_line<'a>(&'a self, finding: &'a Finding, page: &'a Page, paper: Paper) -> Element<'a> {
        let style = self.style;
        let many = page.hits.len();
        let count = match (finding.words.is_empty(), many) {
            (true, _) => String::new(),
            (false, 0) => "none".into(),
            (false, many) => format!("{} of {}", page.hit + 1, number(many)),
        };
        let id = paper.line(Line::Find);
        let words = input(style, id, "Find", &finding.words, |text| {
            Message::Type(Line::Find, text)
        })
        .on_submit(Message::Do(Command::NextHit(false)));
        let step = |name: &str, hint: &'a str, is_back: bool| {
            self.tool(name, hint, false, Command::NextHit(is_back), many > 0)
        };
        let list = Some(Message::Hits(Hits::List));
        let line = row![
            words.width(FIELD),
            container(small(style, count)).center_x(style.size * 6.0),
            step("chevron-up", "The one before (Shift+F3)", true),
            step("chevron-down", "The next one (F3)", false),
            symbol_button(
                style,
                "list-checks",
                "List all of them",
                finding.is_listed,
                list
            ),
            symbol_button(style, "x", "Close (Escape)", false, Some(Message::Escape)),
        ];
        line.spacing(4).align_y(Center).into()
    }

    fn replace_line<'a>(
        &'a self,
        finding: &'a Finding,
        page: &'a Page,
        paper: Paper,
    ) -> Element<'a> {
        let style = self.style;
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
        let has_hits = !page.hits.is_empty();
        let has_chosen = has_hits && (!finding.is_listed || finding.chosen() > 0);
        let line = row![
            new.width(FIELD),
            button("Replace", Look::Outlined, Command::Replace(false), has_hits),
            button("All", Look::Outlined, Command::Replace(true), has_chosen),
            button("Aa", on(finding.how.is_exact), Command::Exact, true),
            button("Word", on(finding.how.is_whole), Command::Whole, true),
        ];
        line.spacing(4).align_y(Center).into()
    }

    fn hit_list<'a>(
        &'a self,
        project: &'a Project,
        finding: &'a Finding,
        page: &'a Page,
        paper: Paper,
    ) -> Element<'a> {
        let style = self.style;
        let (many, chosen) = (finding.rows.len(), finding.chosen());
        let does = if finding.new.is_empty() {
            "removes"
        } else {
            "replaces"
        };
        let (count, of) = (number(chosen), number(many));
        let title = format!("\u{201c}All\u{201d} {does} {count} of {of}");
        let change = |is_on: bool| Message::Hits(Hits::All(is_on));
        let head = check_if(
            style,
            title,
            many > 0 && chosen == many,
            (many > 0).then_some(change),
        );
        let head = container(head)
            .center_y(finding.head_height())
            .padding([0, 6]);
        let shown = finding.rows_shown(page);
        let high = finding.row_height();
        let above = shown.start as f32 * high;
        let below = (many - shown.end) as f32 * high;
        let rows = shown.map(|place| {
            let row = &finding.rows[place];
            let heading = (paper == Paper::Page).then(|| project.book.heading(row.sheet));
            self.hit_row(finding, row, place, heading, place == page.hit)
        });
        let rows = column![space().height(above)]
            .extend(rows)
            .push(space().height(below))
            .padding(right(10));
        let rows = scroll(style, rows)
            .id(paper.hits())
            .on_scroll(|seen| Message::Hits(Hits::Top(seen.absolute_offset().y)))
            .height(finding.list_height(page));
        column![line(style), head, rows].into()
    }

    fn hit_row<'a>(
        &'a self,
        finding: &'a Finding,
        hit: &'a Hit,
        place: usize,
        heading: Option<String>,
        is_here: bool,
    ) -> Element<'a> {
        let style = self.style;
        let colour = if is_here {
            style.selection_text
        } else {
            style.text
        };
        let is_swapped = !hit.is_off && !finding.new.is_empty();
        let new = if is_swapped { finding.new.as_str() } else { "" };
        let word = if is_swapped {
            Span::new(hit.word.as_str())
                .color(fade(colour, 0.6))
                .strikethrough(true)
        } else {
            Span::new(hit.word.as_str()).color(style.accent)
        };
        let plain = |text: &'a str| Span::new(text).color(fade(colour, 0.8));
        let spans = vec![
            plain(&hit.before),
            word,
            Span::new(if is_swapped { " " } else { "" }),
            Span::new(new).color(style.accent),
            plain(&hit.after),
        ];
        let text = rich_text(spans)
            .on_link_click(never)
            .size(style.size * SMALL)
            .font(style.font)
            .wrapping(Wrapping::None);
        let heading = heading.map(|own| muted(style, own).size(style.size * 0.8));
        let content = clipped(column![heading, text].spacing(1));
        let high = finding.row_height();
        let content = container(content).center_y(Fill);
        let go = Message::Hits(Hits::Go(place));
        let button = row_button(style, content, is_here, go)
            .padding([0, 8])
            .height(high);
        let tick = check(style, "", !hit.is_off, move |is_on| {
            Message::Hits(Hits::Tick(place, is_on))
        });
        row![container(tick).padding([0, 6]), button]
            .align_y(Center)
            .height(high)
            .into()
    }
}
