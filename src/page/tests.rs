use super::*;
use iced::widget::Id;
use iced::{Color, Element, Event, Font, Settings, Size, keyboard, mouse};
use iced_test::Simulator;
use quill_book::pages::Change;
use quill_book::steps::Steps;
use std::time::Instant;

const SIZE: Size = Size::new(900.0, 700.0);

const FIRST: &str = "The rain had not stopped for three days, and by the time Jem reached the \
inn her boots were full of it. She stood under the eaves and counted the coins in her palm. \
Four. Enough for soup, not enough for a room.\n\n\"You are letting the *cold* in,\" said a \
voice.\n\nShe looked up. The door was open a hand's width, and behind it stood a woman with a \
lamp, and behind the woman there was a long room full of people who had all stopped talking.\n\n\
***\n\nLater, when the soup was gone, she tried to remember **who** had spoken first. It \
mattered. It would matter a good deal more before the week was over.";

const SECOND: &str = "Morning came grey and quiet.\n\n*Who are you, then?* asked the note on \
the table, in small careful letters. Jem turned it over. The other side was empty.";

fn paint() -> Paint {
    let grey = |light: f32| Color::from_rgb(light, light, light);
    Paint {
        desk: grey(0.07),
        paper: grey(0.12),
        edge: grey(0.2),
        text: grey(0.9),
        faint: grey(0.5),
        tint: Color::from_rgb(0.6, 0.75, 1.0),
        fresh: Color::from_rgba(0.4, 0.6, 1.0, 0.15),
        select: Color::from_rgba(0.4, 0.6, 1.0, 0.35),
        hit: Color::from_rgba(0.9, 0.8, 0.2, 0.25),
        found: Color::from_rgba(0.9, 0.8, 0.2, 0.55),
        wrong: Color::from_rgb(0.9, 0.3, 0.3),
        caret: grey(1.0),
        flag: grey(0.2),
        flag_on: grey(0.3),
        size: 12.0,
    }
}

fn settings() -> Settings {
    Settings {
        fonts: crate::fonts(),
        default_font: Font::with_name(BOOK_FONT),
        ..Settings::default()
    }
}

struct Rig {
    book: Book,
    page: Page,
    steps: Steps,
}

impl Rig {
    fn new(chapters: &[(&str, &str)]) -> Self {
        let mut book = Book::new("a");
        for (title, text) in chapters {
            let id = book.new_chapter(title);
            book.rewrite(id, text);
        }
        let mut rig = Self {
            page: Page::new(&book),
            book,
            steps: Steps::default(),
        };
        rig.show(None);
        rig
    }

    fn two() -> Self {
        Self::new(&[("The Inn at the Ford", FIRST), ("", SECOND)])
    }

    fn view(&self) -> Element<'_, Act> {
        page(&self.page, Id::new("page"), paint(), |act| act).into()
    }

    fn show(&mut self, name: Option<&str>) {
        let mut shown = Simulator::with_size(settings(), SIZE, self.view());
        let picture = shown.snapshot(&iced::Theme::Dark).unwrap();
        if let (Some(name), Ok(folder)) = (name, std::env::var("QUILL_PICTURES")) {
            let path = std::path::Path::new(&folder).join(format!("{name}.png"));
            let _ = std::fs::remove_file(path.with_file_name(format!("{name}-tiny-skia.png")));
            picture.matches_image(path).unwrap();
        }
    }

    fn act(&mut self, act: Act) {
        match act {
            Act::Undo => {
                self.steps.back(&mut self.book);
                self.page.sync(&self.book);
            }
            act => {
                if let Some(wish) = self.page.act(act) {
                    self.steps.note(&self.book);
                    self.book.apply(&wish.edit.changes);
                    self.page.take(&self.book, &wish);
                }
            }
        }
    }

    fn drive(&mut self, events: Vec<Event>, point: Point) {
        let mut shown = Simulator::with_size(settings(), SIZE, self.view());
        shown.point_at(point);
        shown.simulate(events);
        let acts: Vec<Act> = shown.into_messages().collect();
        acts.into_iter().for_each(|act| self.act(act));
    }

    fn go(&mut self, motion: Motion) {
        self.act(Act::Go(motion, false));
    }

    fn spot(&self) -> (usize, usize, usize) {
        let spot = self.page.pages.spot(self.page.at);
        (spot.sheet, spot.para, spot.shown)
    }

    fn put_at(&mut self, sheet: usize, para: usize, shown: usize) {
        let place = self.page.pages.place(Spot { sheet, para, shown });
        self.page.select(place, place);
    }

    fn text(&self, chapter: usize) -> String {
        self.book.text(self.book.chapters[chapter].id)
    }
}

fn press(button: mouse::Button) -> Event {
    Event::Mouse(mouse::Event::ButtonPressed(button))
}

fn release(button: mouse::Button) -> Event {
    Event::Mouse(mouse::Event::ButtonReleased(button))
}

#[test]
fn a_click_puts_the_caret_and_typed_text_goes_there() {
    let mut rig = Rig::two();
    let click = vec![press(mouse::Button::Left), release(mouse::Button::Left)];
    rig.drive(click, Point::new(400.0, 214.0));
    let (sheet, para, shown) = rig.spot();
    assert_eq!((sheet, para), (0, 1));
    assert!(shown > 10, "{shown}");
    rig.put_at(0, 1, 0);
    rig.act(Act::Put("Now t".into()));
    rig.act(Act::Erase(Step::Right));
    assert!(rig.text(0).starts_with("Now the rain had not"));
    rig.act(Act::Undo);
    rig.act(Act::Undo);
    assert_eq!(rig.text(0), FIRST);
}

#[test]
fn keys_become_acts_only_with_the_focus() {
    let rig = Rig::two();
    let mut shown = Simulator::with_size(settings(), SIZE, rig.view());
    shown.typewrite("no");
    shown.point_at(Point::new(400.0, 214.0));
    shown.simulate([press(mouse::Button::Left), release(mouse::Button::Left)]);
    shown.typewrite("\u{e4}b");
    shown.tap_key(keyboard::key::Named::Enter);
    shown.tap_key(keyboard::key::Named::PageDown);
    let acts: Vec<Act> = shown.into_messages().skip(1).collect();
    let wanted = [
        Act::Put("\u{e4}".into()),
        Act::Put("b".into()),
        Act::Enter,
        Act::Go(Motion::PageDown, false),
    ];
    assert_eq!(acts, wanted);
}

#[test]
fn the_caret_goes_up_and_down_over_chapters_and_comes_back() {
    let mut rig = Rig::two();
    let mut seen = Vec::new();
    rig.put_at(0, 1, 5);
    let mut before = rig.page.at;
    loop {
        seen.push(rig.spot());
        rig.go(Motion::Down);
        if rig.page.at == before {
            break;
        }
        assert!(rig.page.at > before, "{:?}", rig.spot());
        before = rig.page.at;
        assert!(seen.len() < 60);
    }
    assert!(
        seen.iter()
            .any(|(sheet, para, _)| (*sheet, *para) == (1, 0))
    );
    assert_eq!(rig.spot().0, 1);
    for _ in 0..seen.len() + 2 {
        rig.go(Motion::Up);
    }
    assert_eq!(rig.spot(), (0, 0, 0));
}

#[test]
fn line_ends_and_pages_are_reached() {
    let mut rig = Rig::two();
    rig.put_at(0, 1, 100);
    rig.go(Motion::Home);
    let (_, _, start) = rig.spot();
    rig.go(Motion::End);
    let (_, _, end) = rig.spot();
    assert!(
        start < 100 && end >= 100 && end - start > 40,
        "{start} {end}"
    );
    rig.go(Motion::PageDown);
    assert!(rig.spot() > (0, 2, 0));
    for _ in 0..4 {
        rig.go(Motion::PageDown);
    }
    assert_eq!(rig.page.at, rig.page.pages.walk(rig.page.at, Step::End));
    for _ in 0..6 {
        rig.go(Motion::PageUp);
    }
    assert_eq!(rig.spot(), (0, 0, 0));
}

#[test]
fn a_double_click_takes_the_word_and_a_drag_goes_on_in_words() {
    let mut rig = Rig::two();
    rig.act(Act::Press(Point::new(400.0, 214.0), 2, false));
    let word = rig.page.selected();
    assert!(!word.is_empty() && !word.contains(' '), "{word}");
    rig.act(Act::Drag(Point::new(420.0, 420.0)));
    let long = rig.page.selected();
    assert!(long.starts_with(&word) && long.contains("\n\n"), "{long}");
    rig.act(Act::Press(Point::new(400.0, 214.0), 3, false));
    assert!(FIRST.starts_with(&rig.page.selected()) && rig.page.selected().len() > 100);
    rig.act(Act::All);
    assert!(rig.page.selected().starts_with("The rain"));
    assert!(!rig.page.selected().contains("Morning"));
    rig.act(Act::All);
    let whole = rig.page.selected();
    assert!(whole.starts_with("The Inn at the Ford\n\nThe rain") && whole.contains("Morning"));
    rig.page.go(quill_book::pages::Place::default());
    rig.act(Act::All);
    assert_eq!(rig.page.selected(), "The Inn at the Ford");
}

#[test]
fn what_was_copied_here_keeps_its_looks_when_pasted() {
    let mut rig = Rig::two();
    rig.put_at(0, 2, 0);
    rig.act(Act::Go(Motion::By(Step::ParaDown), true));
    let text = rig.page.selected();
    assert!(text.contains("the cold in"));
    rig.act(Act::Copied);
    rig.put_at(1, 1, 0);
    rig.act(Act::Paste(text));
    assert!(
        rig.text(1)
            .starts_with("\"You are letting the *cold* in,\" said a voice.\n\n")
    );
    rig.act(Act::Paste("One.\nTwo.".into()));
    assert!(rig.text(1).contains("One.\n\nTwo.Morning"));
}

#[test]
fn a_look_without_a_selection_holds_for_what_is_typed_next() {
    let mut rig = Rig::two();
    rig.put_at(1, 1, 28);
    rig.act(Act::Look(Pick::Italic));
    assert!(rig.page.is_picked(Pick::Italic));
    for letter in [" ", "O", "h"] {
        rig.act(Act::Put(letter.into()));
    }
    assert!(
        rig.text(1).starts_with("Morning came grey and quiet. *Oh*"),
        "{}",
        rig.text(1)
    );
    rig.act(Act::Look(Pick::Italic));
    rig.act(Act::Put("!".into()));
    assert!(rig.text(1).contains("quiet. *Oh*!"), "{}", rig.text(1));
}

#[test]
fn scrolling_never_jumps_and_ends_at_both_ends() {
    let long = [FIRST; 6].join("\n\n");
    let mut rig = Rig::new(&[("One", &long), ("Two", &long), ("Three", &long)]);
    let place = |rig: &Rig| {
        let mut flow = rig.page.flow.borrow_mut();
        let seen = flow.seen(&rig.page.pages, &rig.page.tints);
        seen.into_iter()
            .map(|own| ((own.sheet, own.para), own.top))
            .collect::<Vec<_>>()
    };
    let mut steps = 0;
    let mut before = place(&rig);
    loop {
        let anchor = rig.page.flow.borrow().anchor;
        rig.act(Act::Wheel(90.0));
        if rig.page.flow.borrow().anchor == anchor {
            break;
        }
        let now = place(&rig);
        for (at, top) in &now {
            if let Some((_, old)) = before.iter().find(|(own, _)| own == at) {
                let moved = old - top;
                assert!((0.0..=91.5).contains(&moved), "{moved}");
            }
        }
        (before, steps) = (now, steps + 1);
        assert!(steps < 400);
    }
    assert!(before.iter().any(|((sheet, _), _)| *sheet == 2));
    rig.act(Act::Bar(0.0));
    let anchor = rig.page.flow.borrow().anchor;
    assert_eq!((anchor.sheet, anchor.para, anchor.off), (0, 0, 0.0));
    rig.act(Act::Bar(0.5));
    assert_eq!(rig.page.sheet_in_sight(), 1);
}

#[test]
fn a_book_of_a_hundred_thousand_words_is_quick() {
    let chapter = vec![FIRST; 28].join("\n\n");
    let chapters: Vec<(String, &str)> = (0..36)
        .map(|count| (format!("Part {count}"), chapter.as_str()))
        .collect();
    let chapters: Vec<(&str, &str)> = chapters
        .iter()
        .map(|(title, text)| (title.as_str(), *text))
        .collect();
    let start = Instant::now();
    let mut rig = Rig::new(&chapters);
    let made = start.elapsed();
    assert!(rig.book.words() > 100_000);
    rig.put_at(20, 5, 3);
    let mut most = 0;
    let start = Instant::now();
    for _ in 0..50 {
        let begin = Instant::now();
        rig.act(Act::Put("a".into()));
        drop(rig.view());
        rig.page
            .flow
            .borrow_mut()
            .seen(&rig.page.pages, &rig.page.tints);
        rig.page.flow.borrow().extent(&rig.page.pages);
        most = most.max(begin.elapsed().as_micros());
    }
    let typed = start.elapsed() / 50;
    let start = Instant::now();
    rig.act(Act::Bar(0.9));
    let jumped = start.elapsed();
    let start = Instant::now();
    for _ in 0..100 {
        rig.act(Act::Wheel(120.0));
    }
    let scrolled = start.elapsed() / 100;
    println!(
        "{} words: opened {made:?}, letter {typed:?} (most {most} us), jump {jumped:?}, \
         wheel {scrolled:?}",
        rig.book.words()
    );
    assert!(typed.as_millis() < 60, "{typed:?}");
}

#[test]
fn a_row_of_random_acts_keeps_page_and_book_together() {
    let mut chance = quill_book::chance::Chance::from(9);
    let mut rig = Rig::two();
    for _ in 0..600 {
        let mut pick = |most: usize| chance.number() as usize % most;
        let point = Point::new(pick(900) as f32, pick(700) as f32);
        let act = match pick(18) {
            0 => Act::Press(point, 1, false),
            1 => Act::Press(point, 2, false),
            2 => Act::Drag(point),
            3 => Act::Wheel(pick(400) as f32 - 200.0),
            4 => Act::Enter,
            5 => Act::Erase(Step::Left),
            6 => Act::Erase(Step::WordRight),
            7 => Act::Look(Pick::Italic),
            8 => Act::Look(Pick::Bold),
            9 => Act::Go(Motion::Up, pick(2) == 0),
            10 => Act::Go(Motion::Down, pick(2) == 0),
            11 => Act::Go(Motion::PageDown, false),
            12 => Act::Go(Motion::End, false),
            13 => Act::Scene,
            14 => Act::Paste("One *two*.\n\nThree".into()),
            15 => Act::Undo,
            _ => Act::Put(["a", " ", "\u{fc}", "*", "word"][pick(5)].into()),
        };
        rig.act(act);
        for (sheet, chapter) in rig.page.pages.sheets.iter().zip(&rig.book.chapters) {
            let text = rig.book.text(chapter.id);
            assert_eq!(sheet.text(), format!("{}{GAP}{text}", chapter.title));
        }
    }
}

#[test]
fn pictures_of_both_looks() {
    let mut rig = Rig::two();
    let id = rig.book.now;
    rig.book.go_to(rig.book.chapters[0].id);
    rig.book.add(
        By::Mate,
        "Mara put the lamp down between them. Its light went a little \
        way up the wall and then gave up.",
        Vec::new(),
    );
    rig.book.go_to(id);
    rig.page.sync(&rig.book);
    let from = rig.page.pages.place(Spot {
        sheet: 0,
        para: 3,
        shown: 40,
    });
    let until = rig.page.pages.place(Spot {
        sheet: 0,
        para: 5,
        shown: 30,
    });
    rig.page.select(from, until);
    rig.show(Some("page-book"));
    rig.act(Act::Wheel(420.0));
    rig.show(Some("page-book-lower"));
    rig.page.dress(Dress::Manuscript, 1.0);
    rig.page.go(Place::default());
    rig.show(Some("page-manuscript"));
    let changes = [Change::Title(rig.book.chapters[0].id, "Ford".into())];
    assert!(rig.book.apply(&changes));
}
