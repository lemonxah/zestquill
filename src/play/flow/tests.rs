use super::*;
use crate::play::turn::prose;
use iced_test::Simulator;
use iced_test::selector;
use std::time::Instant;

const TEXT: &str = "The knife goes *through* the bread as if there were nobody at the door, and \
**then** it stops. \u{201c}The soup is hot,\u{201d} she says.\n\n***\n\nLater, when the soup was \
gone, she tried to remember who had spoken first.\n\nIt mattered.";
const SIZE: Size = Size::new(300.0, 420.0);

fn own_style() -> Style {
    Style::new(true, 16.0)
}

fn simulated(content: Element<'_>) -> Simulator<'_, Message> {
    let settings = iced::Settings {
        fonts: crate::fonts(),
        ..iced::Settings::default()
    };
    let content = iced::widget::container(content).id("text");
    Simulator::with_size(settings, SIZE, iced::widget::column![content])
}

fn redraw(now: Instant) -> Event {
    Event::Window(window::Event::RedrawRequested(now))
}

fn is_same(whole: &mut Simulator<'_, Message>, other: &mut Simulator<'_, Message>) -> bool {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("text");
    let theme = own_style().theme();
    let hash = |own: &mut Simulator<'_, Message>| {
        own.snapshot(&theme).unwrap().matches_hash(&path).unwrap()
    };
    hash(whole);
    hash(other)
}

fn height(shown: &mut Simulator<'_, Message>) -> f32 {
    shown.find(selector::id("text")).unwrap().bounds().height
}

fn ended(now: Instant) -> Pace {
    let mut pace = Pace::default();
    pace.end(now);
    pace
}

fn seen(text: &str, kind: Kind, whole: Element<'_>) {
    let start = Instant::now();
    let pace = Cell::new(ended(start));
    let mut whole = simulated(whole);
    let mut shown = simulated(flow(own_style(), text, kind, &pace));
    let end = height(&mut whole);
    let (mut now, mut last, mut before) = (start, 0.0, height(&mut shown));
    assert!(before < end / 3.0);
    for _ in 0..90 {
        now += Duration::from_millis(16);
        shown.simulate([redraw(now)]);
        let (at, high) = (pace.get().at(), height(&mut shown));
        assert!(at >= last && at - last < 14.0, "{last} to {at}");
        assert!(
            high >= before - 0.01 && high - before < 30.0,
            "{before} to {high}"
        );
        (last, before) = (at, high);
    }
    assert!(!pace.get().is_running());
    assert_eq!(before, end);
    assert!(is_same(&mut whole, &mut shown));
    let arrived = |message: Message| matches!(message, Message::Play(Own::Arrived));
    assert_eq!(shown.into_messages().any(arrived), kind == Kind::Plain);
}

#[test]
fn a_turn_runs_in_and_looks_the_same_at_the_end() {
    let style = own_style();
    seen(TEXT, Kind::Prose, prose(style, TEXT, style.text));
}

#[test]
fn an_answer_runs_in_and_looks_the_same_at_the_end() {
    let style = own_style();
    let whole = crate::kit::wrapped(style, TEXT)
        .size(size(style))
        .line_height(LEADING)
        .font(font(Marks::default()))
        .color(style.text)
        .width(Fill);
    seen(TEXT, Kind::Plain, whole.into());
}

#[test]
fn a_word_waits_until_it_is_whole() {
    let mut state = State::default();
    state.lay(own_style(), "She looks at the do", Kind::Prose, 600.0);
    assert_eq!((state.letters(), state.word()), (19, 2));
    state.lay(own_style(), "She looks at the door. ", Kind::Prose, 600.0);
    assert_eq!(state.word(), 0);
}

#[test]
fn only_the_last_paragraph_is_laid_out_again() {
    let mut state = State::default();
    state.lay(own_style(), TEXT, Kind::Prose, 300.0);
    assert_eq!(state.parts.len(), 4);
    state.parts.iter_mut().for_each(|part| part.left = 7.0);
    let more = format!("{TEXT} It would matter more before the week was over.");
    state.lay(own_style(), &more, Kind::Prose, 300.0);
    let kept = state.parts.iter().map(|part| part.left == 7.0);
    assert_eq!(kept.collect::<Vec<_>>(), [true, true, true, false]);
}

#[test]
fn a_part_of_the_text_is_a_part_of_the_picture() {
    let style = own_style();
    let pace = Cell::new(ended(Instant::now() + Duration::from_mins(1)));
    let mut whole = simulated(prose(style, TEXT, style.text));
    let mut shown = simulated(flow(style, TEXT, Kind::Prose, &pace));
    shown.simulate([redraw(Instant::now())]);
    assert!(!is_same(&mut whole, &mut shown));
    let long_ago = Instant::now().checked_sub(Duration::from_secs(2));
    let pace = Cell::new(ended(long_ago.unwrap()));
    let mut shown = simulated(flow(style, TEXT, Kind::Prose, &pace));
    assert!(is_same(&mut whole, &mut shown));
}
