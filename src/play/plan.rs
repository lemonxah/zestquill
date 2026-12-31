use super::Message;
use crate::app::{self, App};
use crate::kit::{Element, Named, choice, input, muted, named};
use iced::Center;
use iced::widget::{Id, container, row};
use quill_book::pace::ON_PAGE;
use quill_book::{Book, Pace, Plan};

const DIGITS: usize = 4;
const WIDE: f32 = 58.0;
pub const PACES: &str = "Fast: every answer moves the story on. Slow and Very slow: more \
                         description, small steps, no jumps in time, nothing is solved in \
                         passing. By length: up to 120 pages fast, up to 380 medium, up to 1200 \
                         slow, above that very slow, counted over all volumes. The AI is also \
                         told how far the book has come. A slow pace needs long answers.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Pages,
    Volume,
    Volumes,
}

impl Part {
    fn read(self, plan: Plan) -> u16 {
        match self {
            Self::Pages => plan.pages,
            Self::Volume => plan.volume.into(),
            Self::Volumes => plan.volumes.into(),
        }
    }

    pub fn write(self, plan: &mut Plan, text: &str) {
        let digits = text.chars().filter(char::is_ascii_digit).take(DIGITS);
        let number: u16 = digits.collect::<String>().parse().unwrap_or(0);
        let small = u8::try_from(number).unwrap_or(u8::MAX).min(99);
        match self {
            Self::Pages => plan.pages = number.min(5000),
            Self::Volume => plan.volume = small,
            Self::Volumes => plan.volumes = small,
        }
    }
}

fn by_length(book: &Book) -> String {
    let known = book.way.plan.pace();
    match known {
        Some(pace) => format!("By length ({})", pace.name().to_lowercase()),
        None => "By length".into(),
    }
}

pub fn page_now(book: Option<&Book>) -> String {
    let page = book.map_or(1, Book::page_now);
    format!("The book is on page {page} now, with {ON_PAGE} words on a page.")
}

impl App {
    pub(crate) fn pace_choice<'a>(&self, book: &Book) -> Element<'a> {
        let mut all: Vec<Named<Option<Pace>>> = vec![named(None, by_length(book))];
        all.extend(Pace::ALL.map(|pace| named(Some(pace), pace.name())));
        let now = book.way.pace.or_else(|| {
            let is_open = book.way.plan.pace().is_some() || book.pace() == Pace::Medium;
            (!is_open).then(|| book.pace())
        });
        let now = all.iter().find(|own| own.0 == now).cloned();
        choice(self.style, all, now, |own: Named<Option<Pace>>| {
            app::Message::Play(Message::Pace(own.0))
        })
    }

    pub(super) fn pace_row<'a>(&self, book: Option<&Book>) -> Element<'a> {
        let content = book.map(|book| self.pace_choice(book));
        let wide = self.style.size * 14.0;
        container(content).width(wide).into()
    }

    pub(super) fn plan_row<'a>(&self, book: Option<&Book>) -> Element<'a> {
        let style = self.style;
        let plan = book.map(|book| book.way.plan).unwrap_or_default();
        let wide = WIDE * (style.size / 14.0);
        let field = |part: Part, hint: &'static str| {
            let known = part.read(plan);
            let known = if known == 0 {
                String::new()
            } else {
                known.to_string()
            };
            let id = Id::from(format!("plan {part:?}"));
            input(style, id, hint, &known, move |text| {
                app::Message::Play(Message::Plan(part, text))
            })
            .width(wide)
        };
        row![
            field(Part::Pages, "\u{2026}"),
            muted(style, "pages, volume"),
            field(Part::Volume, "1"),
            muted(style, "of"),
            field(Part::Volumes, "1"),
        ]
        .spacing(6)
        .align_y(Center)
        .into()
    }
}
