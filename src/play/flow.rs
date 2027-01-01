use super::Message as Own;
use super::pace::Pace;
use super::turn::{GAP, LEADING, STARS, font, size};
use crate::app::Message;
use crate::kit::{Element, Style};
use iced::advanced::text::{Alignment, LineHeight, Paragraph as _, Renderer as _, Shaping, Text};
use iced::advanced::widget::{Tree, tree};
use iced::advanced::{
    Clipboard, Layout, Shell, Widget, graphics::text::Paragraph, layout, mouse, renderer,
};
use iced::alignment::Vertical;
use iced::widget::text::{Span, Wrapping};
use iced::{Color, Event, Fill, Length, Pixels, Point, Rectangle, Shrink, Size, window};
use quill_book::mark::{Look as Marks, Shown, is_break};
use std::borrow::Cow;
use std::cell::Cell;
use std::time::Duration;

#[cfg(test)]
mod tests;

const FRAME: Duration = Duration::from_millis(15);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Prose,
    Plain,
}

struct Flow<'a> {
    style: Style,
    text: Cow<'a, str>,
    kind: Kind,
    pace: &'a Cell<Pace>,
}

struct Line {
    from: usize,
    top: f32,
    bottom: f32,
    ends: Vec<f32>,
    word: usize,
}

struct Part {
    source: String,
    is_break: bool,
    paragraph: Paragraph,
    top: f32,
    left: f32,
    lines: Vec<Line>,
}

#[derive(Default)]
struct State {
    parts: Vec<Part>,
    look: Option<(Style, f32)>,
}

pub fn flow<'a>(
    style: Style,
    text: impl Into<Cow<'a, str>>,
    kind: Kind,
    pace: &'a Cell<Pace>,
) -> Element<'a> {
    let text = text.into();
    Element::new(Flow {
        style,
        text,
        kind,
        pace,
    })
}

fn plain(style: Style, source: &str, width: f32) -> Paragraph {
    Paragraph::with_text(Text {
        content: source,
        bounds: Size::new(width, f32::INFINITY),
        size: Pixels(size(style)),
        line_height: LineHeight::from(LEADING),
        font: font(Marks::default()),
        align_x: Alignment::Default,
        align_y: Vertical::Top,
        shaping: Shaping::default(),
        wrapping: Wrapping::WordOrGlyph,
    })
}

fn paragraph(style: Style, source: &str, width: f32) -> Paragraph {
    let is_break = is_break(source);
    let bounds = Size::new(width, f32::INFINITY);
    if is_break {
        return Paragraph::with_text(Text {
            content: STARS,
            bounds,
            size: Pixels(style.size),
            line_height: LineHeight::default(),
            font: style.font,
            align_x: Alignment::Default,
            align_y: Vertical::Top,
            shaping: Shaping::default(),
            wrapping: Wrapping::None,
        });
    }
    let runs = Shown::of(source).pieces().into_iter();
    let spans = runs.map(|run| Span::new(run.text).font(font(run.look)));
    let spans: Vec<Span<'_, ()>> = spans.collect();
    Paragraph::with_spans(Text {
        content: spans.as_slice(),
        bounds,
        size: Pixels(size(style)),
        line_height: LineHeight::from(LEADING),
        font: font(Marks::default()),
        align_x: Alignment::Default,
        align_y: Vertical::Top,
        shaping: Shaping::Advanced,
        wrapping: Wrapping::WordOrGlyph,
    })
}

fn lines(paragraph: &Paragraph) -> Vec<Line> {
    let runs = paragraph.buffer().layout_runs();
    let lines = runs.map(|run| {
        let is_word = |at: &std::ops::Range<usize>| !run.text[at.clone()].trim().is_empty();
        let words = run.glyphs.iter().rev().map(|glyph| glyph.start..glyph.end);
        let ends = run.glyphs.iter().map(|glyph| {
            if run.rtl {
                run.line_w
            } else {
                glyph.x + glyph.w
            }
        });
        Line {
            from: 0,
            top: run.line_top,
            bottom: run.line_top + run.line_height,
            ends: ends.collect(),
            word: words.take_while(is_word).count(),
        }
    });
    lines.collect()
}

impl State {
    fn lay(&mut self, style: Style, source: &str, kind: Kind, width: f32) -> bool {
        let is_new = self.look != Some((style, width));
        if is_new {
            self.parts.clear();
            self.look = Some((style, width));
        }
        let sources: Vec<&str> = match kind {
            Kind::Prose => source.split("\n\n").collect(),
            Kind::Plain => vec![source],
        };
        let sources = sources.into_iter().filter(|own| !own.trim().is_empty());
        let mut old = std::mem::take(&mut self.parts).into_iter();
        let (mut top, mut from) = (0.0, 0);
        for source in sources {
            let known = old.next().filter(|part| part.source == source);
            let mut part = known.unwrap_or_else(|| {
                let is_break = kind == Kind::Prose && is_break(source);
                let paragraph = match kind {
                    Kind::Prose => paragraph(style, source, width),
                    Kind::Plain => plain(style, source, width),
                };
                let free = width - paragraph.min_width();
                Part {
                    source: source.to_owned(),
                    is_break,
                    lines: lines(&paragraph),
                    paragraph,
                    top,
                    left: if is_break { free / 2.0 } else { 0.0 },
                }
            });
            part.top = top;
            for line in &mut part.lines {
                line.from = from;
                from += line.ends.len();
            }
            top += part.paragraph.min_height() + size(style) * GAP;
            self.parts.push(part);
        }
        is_new
    }

    fn letters(&self) -> usize {
        let last = self.parts.last().and_then(|part| part.lines.last());
        last.map_or(0, |line| line.from + line.ends.len())
    }

    fn word(&self) -> usize {
        let last = self.parts.last().and_then(|part| part.lines.last());
        last.map_or(0, |line| line.word)
    }

    fn height(&self, at: f32) -> f32 {
        let lines = self.parts.iter().flat_map(|part| {
            let own = part.lines.iter();
            own.map(|line| (part.top + line.bottom, line.from, line.ends.len()))
        });
        let mut lines = lines.peekable();
        while let Some((bottom, from, many)) = lines.next() {
            let Some((next, ..)) = lines.peek() else {
                return bottom;
            };
            let gone = at - from as f32;
            if gone < many as f32 {
                return bottom + (next - bottom) * (gone / many as f32).max(0.0);
            }
        }
        0.0
    }
}

fn edge(line: &Line, at: f32) -> f32 {
    let gone = (at - line.from as f32).max(0.0);
    let place = gone as usize;
    let before = place.checked_sub(1).and_then(|last| line.ends.get(last));
    let before = before.copied().unwrap_or(0.0);
    let after = line.ends.get(place).copied().unwrap_or(before);
    before + (after - before) * gone.fract()
}

impl Widget<Message, iced::Theme, iced::Renderer> for Flow<'_> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(Fill, Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        _renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let state = tree.state.downcast_mut::<State>();
        let width = limits.max().width;
        let was_empty = state.look.is_none();
        let is_new = state.lay(self.style, &self.text, self.kind, width);
        let mut pace = self.pace.get();
        let held = if pace.is_ended() { 0 } else { state.word() };
        pace.open(state.letters() - held);
        if pace.height() == 0.0 || is_new && !was_empty {
            pace.set_height(state.height(pace.at()));
        }
        self.pace.set(pace);
        let (height, whole) = (pace.height(), state.height(f32::INFINITY));
        let height = if height == whole {
            whole
        } else {
            height.round()
        };
        layout::Node::new(limits.resolve(Fill, Shrink, Size::new(width, height)))
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &iced::Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let Event::Window(window::Event::RedrawRequested(now)) = event else {
            return;
        };
        let state = tree.state.downcast_ref::<State>();
        let mut pace = self.pace.get();
        let before = pace.height();
        let passed = pace.step(*now);
        let goal = state.height(pace.at());
        pace.rise(goal, passed);
        if pace.height() != before {
            shell.invalidate_layout();
        }
        if pace.is_running() || pace.height() != goal {
            shell.request_redraw_at(*now + FRAME);
        } else {
            pace.rest();
            if self.kind == Kind::Plain && pace.is_over() {
                shell.publish(Message::Play(Own::Arrived));
            }
        }
        self.pace.set(pace);
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        _theme: &iced::Theme,
        _defaults: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let wide = Rectangle {
            x: viewport.x,
            width: viewport.width,
            ..bounds
        };
        let Some(seen) = wide.intersection(viewport) else {
            return;
        };
        let state = tree.state.downcast_ref::<State>();
        let pace = self.pace.get();
        let (at, is_whole) = (pace.at(), !pace.is_running() && pace.is_ended());
        for part in &state.parts {
            let place = Point::new(bounds.x + part.left, bounds.y + part.top);
            let colour: Color = if part.is_break {
                self.style.muted
            } else {
                self.style.text
            };
            let mut fill = |from: f32, until: f32, right: f32| {
                let own = Rectangle {
                    x: seen.x,
                    y: place.y + from,
                    width: right - seen.x,
                    height: until - from,
                };
                if let Some(clip) = own.intersection(&seen) {
                    renderer.fill_paragraph(&part.paragraph, place, colour, clip);
                }
            };
            let is_over = |line: &&Line| at >= (line.from + line.ends.len()) as f32;
            let over = part.lines.iter().take_while(is_over).count();
            let far = seen.x + seen.width;
            let Some(line) = part.lines.get(over).filter(|_| !is_whole) else {
                fill(0.0, part.paragraph.min_height(), far);
                continue;
            };
            if over > 0 {
                fill(0.0, line.top, far);
            }
            fill(line.top, line.bottom, place.x + edge(line, at));
            return;
        }
    }
}
