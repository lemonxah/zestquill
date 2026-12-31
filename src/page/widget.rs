use super::flags::Tab;
use super::flow::Seen;
use super::lay::Row;
use super::{Act, Motion, Page, Tone};
use iced::advanced::clipboard;
use iced::advanced::graphics::text::{Raw, Renderer as _};
use iced::advanced::input_method::{self, InputMethod};
use iced::advanced::mouse::{self, click};
use iced::advanced::text::{self, Renderer as _};
use iced::advanced::widget::{Operation, Tree, operation, tree};
use iced::advanced::{Clipboard, Layout, Renderer as _, Shell, Widget, layout, renderer};
use iced::keyboard::key::{Key, Named};
use iced::keyboard::{self, Modifiers};
use iced::time::{Duration, Instant};
use iced::widget::Id;
use iced::{
    Border, Color, Element, Event, Length, Pixels, Point, Rectangle, Size, alignment, window,
};
use quill_book::pages::{Pick, Step};
use std::sync::Arc;

const BLINK: Duration = Duration::from_millis(550);
const LINE: f32 = 58.0;
const BAR: f32 = 14.0;
const LEAST_THUMB: f32 = 36.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Paint {
    pub desk: Color,
    pub paper: Color,
    pub edge: Color,
    pub text: Color,
    pub faint: Color,
    pub tint: Color,
    pub fresh: Color,
    pub select: Color,
    pub hit: Color,
    pub found: Color,
    pub wrong: Color,
    pub caret: Color,
    pub flag: Color,
    pub flag_on: Color,
    pub size: f32,
}

pub struct View<'a, Message> {
    page: &'a Page,
    id: Id,
    paint: Paint,
    on_act: Box<dyn Fn(Act) -> Message + 'a>,
    on_menu: Option<Box<dyn Fn(Point) -> Message + 'a>>,
    on_flag: Option<Box<dyn Fn(u32) -> Message + 'a>>,
    is_quiet: bool,
}

#[derive(Default)]
struct State {
    focus: Option<Instant>,
    is_awake: bool,
    now: Option<Instant>,
    keys: Modifiers,
    click: Option<mouse::Click>,
    is_dragging: bool,
    is_on_bar: bool,
    preedit: Option<input_method::Preedit>,
}

pub fn page<'a, Message>(
    page: &'a Page,
    id: Id,
    paint: Paint,
    on_act: impl Fn(Act) -> Message + 'a,
) -> View<'a, Message> {
    View {
        page,
        id,
        paint,
        on_act: Box::new(on_act),
        on_menu: None,
        on_flag: None,
        is_quiet: false,
    }
}

impl<'a, Message> View<'a, Message> {
    pub fn on_menu(mut self, on_menu: impl Fn(Point) -> Message + 'a) -> Self {
        self.on_menu = Some(Box::new(on_menu));
        self
    }

    pub fn on_flag(mut self, on_flag: impl Fn(u32) -> Message + 'a) -> Self {
        self.on_flag = Some(Box::new(on_flag));
        self
    }

    pub fn quiet(mut self, is_quiet: bool) -> Self {
        self.is_quiet = is_quiet;
        self
    }
}

impl operation::Focusable for State {
    fn is_focused(&self) -> bool {
        self.focus.is_some()
    }

    fn focus(&mut self) {
        (self.focus, self.is_awake) = (Some(Instant::now()), true);
    }

    fn unfocus(&mut self) {
        self.focus = None;
    }
}

fn motion(key: Named, keys: Modifiers) -> Option<Motion> {
    let is_wide = keys.jump();
    Some(match key {
        Named::ArrowLeft if is_wide => Motion::By(Step::WordLeft),
        Named::ArrowRight if is_wide => Motion::By(Step::WordRight),
        Named::ArrowUp if is_wide => Motion::By(Step::ParaUp),
        Named::ArrowDown if is_wide => Motion::By(Step::ParaDown),
        Named::Home if is_wide => Motion::By(Step::Start),
        Named::End if is_wide => Motion::By(Step::End),
        Named::ArrowLeft => Motion::By(Step::Left),
        Named::ArrowRight => Motion::By(Step::Right),
        Named::ArrowUp => Motion::Up,
        Named::ArrowDown => Motion::Down,
        Named::Home => Motion::Home,
        Named::End => Motion::End,
        Named::PageUp => Motion::PageUp,
        Named::PageDown => Motion::PageDown,
        _ => return None,
    })
}

enum Order {
    Act(Act),
    Copy,
    Cut,
    Paste,
}

fn order(event: &keyboard::Event, has_selection: bool) -> Option<Order> {
    let keyboard::Event::KeyPressed {
        key,
        modified_key,
        physical_key,
        modifiers: keys,
        text,
        ..
    } = event
    else {
        return None;
    };
    let act = |act: Act| Some(Order::Act(act));
    if keys.command() && !keys.alt() {
        let known = match key.to_latin(*physical_key) {
            Some('c') => Some(Order::Copy),
            Some('x') => Some(Order::Cut),
            Some('v') => Some(Order::Paste),
            Some('a') => act(Act::All),
            Some('e') => act(Act::Look(Pick::Italic)),
            Some('i') if has_selection => act(Act::Look(Pick::Italic)),
            Some('b') => act(Act::Look(Pick::Bold)),
            Some('z') if keys.shift() => act(Act::Redo),
            Some('z') => act(Act::Undo),
            Some('y') => act(Act::Redo),
            _ => None,
        };
        if known.is_some() {
            return known;
        }
    }
    match modified_key.as_ref() {
        Key::Named(Named::Enter) if keys.command() => return act(Act::Scene),
        Key::Named(Named::Enter) if keys.shift() => return act(Act::Line),
        Key::Named(Named::Enter) => return act(Act::Enter),
        Key::Named(Named::Backspace) if keys.jump() => return act(Act::Erase(Step::WordLeft)),
        Key::Named(Named::Backspace) => return act(Act::Erase(Step::Left)),
        Key::Named(Named::Delete) if keys.jump() => return act(Act::Erase(Step::WordRight)),
        Key::Named(Named::Delete) => return act(Act::Erase(Step::Right)),
        Key::Named(Named::Tab | Named::Escape) => return None,
        _ => {}
    }
    if let Key::Named(named) = key.as_ref()
        && let Some(motion) = motion(named, *keys)
        && text
            .as_ref()
            .is_none_or(|text| text.chars().all(char::is_control))
    {
        return act(Act::Go(motion, keys.shift()));
    }
    if keys.command() && !keys.alt() || keys.logo() {
        return None;
    }
    let text: String = text.iter().flat_map(|text| text.chars()).collect();
    let text: String = text.chars().filter(|letter| !letter.is_control()).collect();
    if text.is_empty() {
        None
    } else {
        act(Act::Put(text))
    }
}

#[cfg(test)]
impl Page {
    pub fn flag_places(&self, bounds: Rectangle, size: f32) -> Vec<Rectangle> {
        let tabs = self.tabs(bounds, BAR, size).into_iter();
        tabs.map(|tab| tab.place).collect()
    }
}

pub(super) fn fill(renderer: &mut iced::Renderer, bounds: Rectangle, colour: Color, radius: f32) {
    let border = Border {
        radius: radius.into(),
        ..Border::default()
    };
    let quad = renderer::Quad {
        bounds,
        border,
        ..renderer::Quad::default()
    };
    renderer.fill_quad(quad, colour);
}

impl<Message> View<'_, Message> {
    fn thumb(&self, bounds: Rectangle) -> Option<Rectangle> {
        let flow = self.page.flow.borrow();
        let (at, most) = flow.extent(&self.page.pages);
        if most <= 1.0 {
            return None;
        }
        let whole = most + bounds.height;
        let height = (bounds.height * bounds.height / whole).max(LEAST_THUMB);
        let y = bounds.y + (bounds.height - height) * (at / most);
        Some(Rectangle {
            x: bounds.x + bounds.width - BAR,
            y,
            width: BAR,
            height,
        })
    }

    fn part(&self, bounds: Rectangle, y: f32) -> f32 {
        let height = self.thumb(bounds).map_or(LEAST_THUMB, |thumb| thumb.height);
        (y - bounds.y - height / 2.0) / (bounds.height - height).max(1.0)
    }

    fn caret(&self, bounds: Rectangle) -> Option<Rectangle> {
        let mut flow = self.page.flow.borrow_mut();
        let left = flow.frame.left;
        let spot = self.page.pages.spot(self.page.at);
        let seen = flow.seen(&self.page.pages, &self.page.tints);
        let own = seen
            .iter()
            .find(|seen| (seen.sheet, seen.para) == (spot.sheet, spot.para))?;
        let (x, row) = own.laid.caret(spot.shown);
        let inset = (row.height * 0.12).round();
        Some(Rectangle {
            x: (bounds.x + left + x).round(),
            y: bounds.y + own.top + row.top + inset,
            width: 1.5,
            height: row.height - inset * 2.0,
        })
    }

    fn papers(&self, renderer: &mut iced::Renderer, bounds: Rectangle, seen: &[Seen]) {
        let flow = self.page.flow.borrow();
        let room = flow.room;
        let mut place = 0;
        while let Some(first) = seen.get(place) {
            let own = seen[place..]
                .iter()
                .take_while(|seen| seen.sheet == first.sheet);
            let count = own.count();
            let last = &seen[place + count - 1];
            let paras = self.page.pages.sheets[first.sheet].paras.len();
            let top = if first.para == 0 {
                first.top - room.top - room.number
            } else {
                -20.0
            };
            let end = last.top + last.laid.height;
            let is_whole = last.para + 1 == paras;
            let bottom = if is_whole {
                let least = if self.page.is_tall {
                    bounds.height - room.gap
                } else {
                    0.0
                };
                (end + room.bottom).max(least)
            } else {
                bounds.height + 20.0
            };
            let quad = renderer::Quad {
                bounds: Rectangle {
                    x: bounds.x + flow.frame.left - flow.frame.side,
                    y: bounds.y + top,
                    width: flow.frame.paper,
                    height: bottom - top,
                },
                border: Border {
                    color: self.paint.edge,
                    width: 1.0,
                    radius: 3.0.into(),
                },
                ..renderer::Quad::default()
            };
            renderer.fill_quad(quad, self.paint.paper);
            place += count;
        }
    }

    fn ranges(&self) -> Vec<(super::Place, super::Place, Tone)> {
        let page = self.page;
        let fresh = page.fresh.iter();
        let fresh = fresh.map(|(from, until)| (*from, *until, Tone::Fresh));
        let hits = page.hits.iter().enumerate().map(|(place, (from, until))| {
            let tone = if place == page.hit {
                Tone::Found
            } else {
                Tone::Hit
            };
            (*from, *until, tone)
        });
        let mut ranges: Vec<_> = fresh.chain(hits).collect();
        if page.has_selection() {
            ranges.push((page.from.min(page.at), page.from.max(page.at), Tone::Select));
        }
        ranges
    }

    fn marks(&self, renderer: &mut iced::Renderer, bounds: Rectangle, seen: &[Seen]) {
        let left = self.page.flow.borrow().frame.left;
        let (Some(first), Some(last)) = (seen.first(), seen.last()) else {
            return;
        };
        let sight = (first.sheet, first.para)..=(last.sheet, last.para);
        for (from, until, tone) in self.ranges() {
            let (one, two) = (self.page.pages.spot(from), self.page.pages.spot(until));
            if (two.sheet, two.para) < *sight.start() || (one.sheet, one.para) > *sight.end() {
                continue;
            }
            let colour = match tone {
                Tone::Fresh => self.paint.fresh,
                Tone::Select => self.paint.select,
                Tone::Hit => self.paint.hit,
                Tone::Found => self.paint.found,
            };
            for own in seen {
                let at = (own.sheet, own.para);
                if at < (one.sheet, one.para) || at > (two.sheet, two.para) {
                    continue;
                }
                let length = self.page.pages.sheets[own.sheet].paras[own.para]
                    .shown
                    .text
                    .len();
                let start = if at == (one.sheet, one.para) {
                    one.shown
                } else {
                    0
                };
                let is_last = at == (two.sheet, two.para);
                let end = if is_last { two.shown } else { length };
                for (x, wide, row) in own.laid.boxes(start..end, !is_last) {
                    let Row { top, height, .. } = row;
                    let part = Rectangle {
                        x: bounds.x + left + x,
                        y: bounds.y + own.top + top,
                        width: wide,
                        height,
                    };
                    fill(renderer, part, colour, 2.0);
                }
            }
        }
    }

    fn tabs(&self, bounds: Rectangle) -> Vec<Tab> {
        self.page.tabs(bounds, BAR, self.paint.size)
    }

    fn tab_under(&self, bounds: Rectangle, cursor: mouse::Cursor) -> Option<u32> {
        let tabs = self.tabs(bounds);
        let tab = tabs.iter().find(|tab| cursor.is_over(tab.place));
        tab.filter(|_| self.on_flag.is_some()).map(|tab| tab.pad)
    }

    fn number(&self, renderer: &mut iced::Renderer, bounds: Rectangle, seen: &Seen) {
        let flow = self.page.flow.borrow();
        let size = flow.face.size * 0.86;
        let frame = flow.frame;
        let (family, height) = (flow.face.family, flow.room.number);
        let centre = Point::new(
            bounds.x + frame.left + frame.width / 2.0,
            bounds.y + seen.top - height,
        );
        let mut write = |content: String, size: f32, centre: Point| {
            let label = text::Text {
                content,
                bounds: Size::new(frame.width, height * 2.0),
                size: Pixels(size),
                line_height: text::LineHeight::default(),
                font: iced::Font::with_name(family),
                align_x: text::Alignment::Center,
                align_y: alignment::Vertical::Top,
                shaping: text::Shaping::Advanced,
                wrapping: text::Wrapping::None,
            };
            renderer.fill_text(label, centre, self.paint.faint, bounds);
        };
        if let Some(head) = self.page.heads.get(seen.sheet) {
            write(head.clone(), size, centre);
        }
        if self.page.pages.sheets[seen.sheet].title().is_empty() {
            let below = Point::new(centre.x, bounds.y + seen.top);
            write("Title".into(), flow.face.title, below);
        }
    }
}

impl<Message, Theme> Widget<Message, Theme, iced::Renderer> for View<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            is_awake: true,
            ..State::default()
        })
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let size = limits.max();
        let mut flow = self.page.flow.borrow_mut();
        if flow.frame.size != size {
            flow.resize(size);
        }
        flow.settle(&self.page.pages, &self.page.tints);
        layout::Node::new(size)
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<State>();
        let bounds = layout.bounds();
        let inside = |point: Point| Point::new(point.x - bounds.x, point.y - bounds.y);
        match event {
            Event::Window(window::Event::Unfocused) => state.is_awake = false,
            Event::Window(window::Event::Focused) => {
                state.is_awake = true;
                shell.request_redraw();
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                state.now = Some(*now);
                if self.page.is_asking
                    && let (Some(on_menu), Some(caret)) = (&self.on_menu, self.caret(bounds))
                {
                    let below = Point::new(caret.x, caret.y + caret.height);
                    shell.publish(on_menu(below));
                }
                if state.is_dragging && !state.is_on_bar {
                    let point = cursor
                        .land()
                        .position()
                        .filter(|point| point.y < bounds.y || point.y > bounds.y + bounds.height);
                    if let Some(point) = point {
                        shell.publish((self.on_act)(Act::Drag(inside(point))));
                        shell.request_redraw_at(*now + Duration::from_millis(30));
                    }
                }
                let Some(since) = state.focus.filter(|_| state.is_awake) else {
                    return;
                };
                let gone = now.saturating_duration_since(since).as_millis();
                let rest = BLINK.as_millis() - gone % BLINK.as_millis();
                shell.request_redraw_at(*now + Duration::from_millis(rest as u64));
                if let Some(caret) = self.caret(bounds) {
                    shell.request_input_method(&InputMethod::Enabled {
                        cursor: caret,
                        purpose: input_method::Purpose::Normal,
                        preedit: state.preedit.as_ref().map(input_method::Preedit::as_ref),
                    });
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(button)) => {
                let Some(point) = cursor.position_over(bounds) else {
                    if state.focus.take().is_some() {
                        shell.request_redraw();
                    }
                    return;
                };
                state.focus = Some(Instant::now());
                shell.capture_event();
                if point.x > bounds.x + bounds.width - BAR {
                    (state.is_on_bar, state.is_dragging) = (true, true);
                    shell.publish((self.on_act)(Act::Bar(self.part(bounds, point.y))));
                    return;
                }
                if let (mouse::Button::Left, Some(pad)) = (button, self.tab_under(bounds, cursor)) {
                    if let Some(on_flag) = &self.on_flag {
                        shell.publish(on_flag(pad));
                    }
                    return;
                }
                match button {
                    mouse::Button::Right => {
                        if let Some(on_menu) = &self.on_menu {
                            shell.publish((self.on_act)(Act::Aim(inside(point))));
                            shell.publish(on_menu(point));
                        }
                    }
                    mouse::Button::Left => {
                        let click = mouse::Click::new(point, mouse::Button::Left, state.click);
                        state.click = Some(click);
                        (state.is_dragging, state.is_on_bar) = (true, false);
                        let clicks = match click.kind() {
                            click::Kind::Single => 1,
                            click::Kind::Double => 2,
                            click::Kind::Triple => 3,
                        };
                        let act = Act::Press(inside(point), clicks, state.keys.shift());
                        shell.publish((self.on_act)(act));
                    }
                    mouse::Button::Middle => {
                        let text = clipboard.read(clipboard::Kind::Primary);
                        shell.publish((self.on_act)(Act::Press(inside(point), 1, false)));
                        if let Some(text) = text.filter(|text| !text.is_empty()) {
                            shell.publish((self.on_act)(Act::Paste(text)));
                        }
                    }
                    _ => {}
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                let was_dragging = std::mem::take(&mut state.is_dragging);
                if was_dragging && !state.is_on_bar && self.page.has_selection() {
                    clipboard.write(clipboard::Kind::Primary, self.page.selected());
                }
                state.is_on_bar = false;
            }
            Event::Mouse(mouse::Event::CursorMoved { position }) if state.is_dragging => {
                let act = if state.is_on_bar {
                    Act::Bar(self.part(bounds, position.y))
                } else {
                    Act::Drag(inside(*position))
                };
                shell.publish((self.on_act)(act));
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) if self.page.is_aiming => {
                shell.request_redraw();
            }
            Event::Mouse(mouse::Event::WheelScrolled { delta }) if cursor.is_over(bounds) => {
                let by = match delta {
                    mouse::ScrollDelta::Lines { y, .. } => -y * LINE,
                    mouse::ScrollDelta::Pixels { y, .. } => -y,
                };
                if !state.keys.command() {
                    shell.publish((self.on_act)(Act::Wheel(by)));
                    shell.capture_event();
                }
            }
            Event::Keyboard(keyboard::Event::ModifiersChanged(keys)) => state.keys = *keys,
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(Named::Tab),
                ..
            }) if state.focus.is_some() => shell.capture_event(),
            Event::Keyboard(event) if state.focus.is_some() && !self.is_quiet => {
                let Some(order) = order(event, self.page.has_selection()) else {
                    return;
                };
                state.focus = Some(Instant::now());
                shell.capture_event();
                let act = match order {
                    Order::Act(act) => act,
                    Order::Paste => {
                        let text = clipboard.read(clipboard::Kind::Standard);
                        let Some(text) = text.filter(|text| !text.is_empty()) else {
                            return;
                        };
                        Act::Paste(text)
                    }
                    Order::Copy | Order::Cut if !self.page.has_selection() => return,
                    Order::Copy => {
                        clipboard.write(clipboard::Kind::Standard, self.page.selected());
                        Act::Copied
                    }
                    Order::Cut => {
                        clipboard.write(clipboard::Kind::Standard, self.page.selected());
                        shell.publish((self.on_act)(Act::Copied));
                        Act::Erase(Step::Left)
                    }
                };
                shell.publish((self.on_act)(act));
            }
            Event::InputMethod(event) if state.focus.is_some() => {
                match event {
                    input_method::Event::Opened => {
                        state.preedit = Some(input_method::Preedit::new());
                    }
                    input_method::Event::Closed => state.preedit = None,
                    input_method::Event::Preedit(content, selection) => {
                        let size = self.page.flow.borrow().face.size;
                        state.preedit = Some(input_method::Preedit {
                            content: content.to_owned(),
                            selection: selection.clone(),
                            text_size: Some(Pixels(size)),
                        });
                    }
                    input_method::Event::Commit(text) => {
                        shell.publish((self.on_act)(Act::Put(text.clone())));
                    }
                }
                shell.capture_event();
                shell.request_redraw();
            }
            _ => {}
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let Some(clip) = bounds.intersection(viewport) else {
            return;
        };
        self.page.paint(self.paint.tint);
        let seen = {
            let mut flow = self.page.flow.borrow_mut();
            flow.seen(&self.page.pages, &self.page.tints)
        };
        let left = self.page.flow.borrow().frame.left;
        renderer.with_layer(clip, |renderer| {
            fill(renderer, bounds, self.paint.desk, 0.0);
            self.papers(renderer, bounds, &seen);
            self.marks(renderer, bounds, &seen);
            self.page.waves(renderer, bounds, &seen, self.paint.wrong);
            for own in &seen {
                if own.para == 0 {
                    self.number(renderer, bounds, own);
                }
                renderer.fill_raw(Raw {
                    buffer: Arc::downgrade(&own.laid.buffer),
                    position: Point::new(bounds.x + left, bounds.y + own.top),
                    color: self.paint.text,
                    clip_bounds: clip,
                });
            }
            for tab in self.tabs(bounds) {
                tab.draw(renderer, &self.paint);
            }
            let line = self.page.aim(bounds, cursor);
            if let Some(line) = line {
                fill(renderer, line, self.paint.caret, 1.0);
            }
            let state = tree.state.downcast_ref::<State>();
            let is_lit = state.focus.is_some_and(|since| {
                let now = state.now.unwrap_or(since);
                let gone = now.saturating_duration_since(since).as_millis();
                state.is_awake && (gone / BLINK.as_millis()).is_multiple_of(2)
            });
            if let Some(caret) = self.caret(bounds).filter(|_| is_lit) {
                fill(renderer, caret, self.paint.caret, 0.0);
            }
            if let Some(thumb) = self.thumb(bounds) {
                let is_over = state.is_on_bar || cursor.is_over(thumb);
                let slim = Rectangle {
                    x: thumb.x + 4.0,
                    width: 6.0,
                    ..thumb
                };
                let strength = if is_over { 0.55 } else { 0.25 };
                let colour = Color {
                    a: strength,
                    ..self.paint.text
                };
                fill(renderer, slim, colour, 3.0);
            }
        });
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let bounds = layout.bounds();
        match cursor.position_over(bounds) {
            Some(point) if point.x > bounds.x + bounds.width - BAR => mouse::Interaction::Idle,
            Some(_) if self.page.is_aiming => mouse::Interaction::Pointer,
            Some(_) if self.tab_under(bounds, cursor).is_some() => mouse::Interaction::Pointer,
            Some(_) => mouse::Interaction::Text,
            None => mouse::Interaction::default(),
        }
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let state = tree.state.downcast_mut::<State>();
        operation.focusable(Some(&self.id), layout.bounds(), state);
    }
}

impl<'a, Message: 'a, Theme: 'a> From<View<'a, Message>>
    for Element<'a, Message, Theme, iced::Renderer>
{
    fn from(view: View<'a, Message>) -> Self {
        Self::new(view)
    }
}
