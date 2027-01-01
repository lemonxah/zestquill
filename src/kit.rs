mod aim;
mod calm;
mod carry;
mod ended;
mod fit;
mod focus;
mod grip;
mod hint;
mod hush;
mod scatter;
mod spot;
pub mod wrap;

pub use aim::aimed;
pub use calm::calm;
pub use carry::{Room, Way, carry, grab, land};
pub use ended::{ended, ended_small, ended_strong};
pub use fit::fit;
pub use focus::focus;
pub use grip::{GRIP, Panel, grip};
pub use hush::hushed;
pub use scatter::scatter;
pub use spot::spot;

use crate::app::Message;
pub use crate::look::{SMALL, Style, fade, mix};
use crate::symbols;
use iced::border::{Border, Radius};
use iced::widget::text::Wrapping;
use iced::widget::{
    Button, Container, Id, Scrollable, Text, TextInput, button, checkbox, container, pick_list,
    row, rule, scrollable, slider, space, svg, text, text_input, tooltip,
};
use iced::{Alignment, Background, Color, Length, Shadow, Vector};

pub type Element<'a> = iced::Element<'a, Message>;

pub const GAP: f32 = 8.0;
pub const ROW: f32 = 32.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Flat,
    Selected,
    Outlined,
    Primary,
    Danger,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Named<T>(pub T, pub String);

impl<T> std::fmt::Display for Named<T> {
    fn fmt(&self, text: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        text.write_str(&self.1)
    }
}

pub fn named<T>(own: T, name: impl Into<String>) -> Named<T> {
    Named(own, name.into())
}

pub fn nothing<'a>() -> Element<'a> {
    space().into()
}

pub fn label<'a>(style: Style, content: impl text::IntoFragment<'a>) -> Text<'a> {
    text(content)
        .size(style.size)
        .font(style.font)
        .color(style.text)
        .wrapping(Wrapping::None)
}

pub fn wrapped<'a>(style: Style, content: impl text::IntoFragment<'a>) -> Text<'a> {
    label(style, content).wrapping(Wrapping::WordOrGlyph)
}

pub fn muted<'a>(style: Style, content: impl text::IntoFragment<'a>) -> Text<'a> {
    label(style, content).color(style.muted)
}

pub fn small<'a>(style: Style, content: impl text::IntoFragment<'a>) -> Text<'a> {
    muted(style, content).size(style.size * SMALL)
}

pub fn heading<'a>(style: Style, content: impl text::IntoFragment<'a>) -> Text<'a> {
    label(style, content)
        .size(style.size * 1.2)
        .font(style.strong)
}

pub fn symbol<'a>(name: &str, size: f32, colour: Color) -> Element<'a> {
    match symbols::find(name) {
        Some(handle) => svg(handle)
            .width(size)
            .height(size)
            .opacity(colour.a)
            .style(move |_, _| svg::Style {
                color: Some(colour),
            })
            .into(),
        None => space().width(size).height(size).into(),
    }
}

fn border(style: Style) -> Border {
    Border {
        color: style.border,
        width: 1.0,
        radius: Radius::from(style.radius),
    }
}

pub fn raised(style: Style) -> container::Style {
    container::Style {
        text_color: Some(style.text),
        background: Some(Background::Color(style.raised)),
        border: border(style),
        shadow: Shadow {
            color: style.shadow,
            offset: Vector::new(0.0, 6.0),
            blur_radius: 24.0,
        },
        snap: true,
    }
}

pub fn filled(colour: Color) -> container::Style {
    container::Style {
        background: Some(Background::Color(colour)),
        ..container::Style::default()
    }
}

pub fn button_style(style: Style, look: Look, status: button::Status) -> button::Style {
    let is_over = matches!(status, button::Status::Hovered | button::Status::Pressed);
    let (background, text, edge) = match look {
        Look::Flat if is_over => (style.hover, style.text, Color::TRANSPARENT),
        Look::Flat => (Color::TRANSPARENT, style.text, Color::TRANSPARENT),
        Look::Selected => (style.selection, style.selection_text, Color::TRANSPARENT),
        Look::Outlined if is_over => (
            mix(style.surface, style.text, 0.1),
            style.text,
            style.border,
        ),
        Look::Outlined => (style.surface, style.text, style.border),
        Look::Primary if is_over => (
            mix(style.accent, style.text, 0.15),
            style.accent_text,
            Color::TRANSPARENT,
        ),
        Look::Primary => (style.accent, style.accent_text, Color::TRANSPARENT),
        Look::Danger if is_over => (
            mix(style.danger, style.text, 0.15),
            style.background,
            Color::TRANSPARENT,
        ),
        Look::Danger => (style.danger, style.background, Color::TRANSPARENT),
    };
    let amount = if status == button::Status::Disabled {
        0.4
    } else {
        1.0
    };
    button::Style {
        background: Some(Background::Color(fade(background, amount))),
        text_color: fade(text, amount),
        border: Border {
            color: fade(edge, amount),
            width: if edge == Color::TRANSPARENT { 0.0 } else { 1.0 },
            radius: Radius::from(style.radius),
        },
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn text_button<'a>(
    style: Style,
    content: impl text::IntoFragment<'a>,
    look: Look,
    message: Option<Message>,
) -> Button<'a, Message> {
    let content = text(content)
        .size(style.size)
        .font(style.font)
        .wrapping(Wrapping::None);
    button(content)
        .padding([6, 12])
        .on_press_maybe(message)
        .style(move |_, status| button_style(style, look, status))
}

pub fn row_button<'a>(
    style: Style,
    content: impl Into<Element<'a>>,
    is_chosen: bool,
    message: Message,
) -> Button<'a, Message> {
    let look = if is_chosen {
        Look::Selected
    } else {
        Look::Flat
    };
    button(content)
        .padding([5, 8])
        .width(Length::Fill)
        .on_press(message)
        .style(move |_, status| button_style(style, look, status))
}

pub fn symbol_button<'a>(
    style: Style,
    name: &str,
    hint: &'a str,
    is_on: bool,
    message: Option<Message>,
) -> Element<'a> {
    sized_button(
        style,
        name,
        18.0,
        hint,
        is_on,
        message,
        tooltip::Position::Bottom,
    )
}

pub fn sized_button<'a>(
    style: Style,
    name: &str,
    size: f32,
    hint: &'a str,
    is_on: bool,
    message: Option<Message>,
    side: tooltip::Position,
) -> Element<'a> {
    let colour = match (message.is_some(), is_on) {
        (false, _) => fade(style.text, 0.35),
        (true, true) => style.accent,
        (true, false) => style.text,
    };
    let middle = container(symbol(name, size, colour))
        .center_x(size + 14.0)
        .center_y(size + 14.0);
    let button = button(middle)
        .padding(0)
        .on_press_maybe(message)
        .style(move |_, status| {
            let mut look = button_style(style, Look::Flat, status);
            if is_on {
                look.background = Some(Background::Color(fade(style.accent, 0.16)));
            }
            if status == button::Status::Disabled {
                look.background = None;
            }
            look
        });
    hinted(style, button, hint, side)
}

pub fn hinted<'a>(
    style: Style,
    content: impl Into<Element<'a>>,
    hint: impl text::IntoFragment<'a>,
    side: tooltip::Position,
) -> Element<'a> {
    let words = small(style, hint)
        .color(style.text)
        .wrapping(Wrapping::WordOrGlyph);
    let shown = container(words)
        .padding([4, 8])
        .max_width(360)
        .style(move |_| raised(style));
    hint::hint(content, shown, side)
}

pub fn input<'a>(
    style: Style,
    id: Id,
    placeholder: &str,
    value: &str,
    change: impl Fn(String) -> Message + 'a,
) -> TextInput<'a, Message> {
    text_input(placeholder, value)
        .id(id)
        .on_input(change)
        .size(style.size)
        .font(style.font)
        .padding([6, 10])
        .style(move |_, status| input_style(style, status))
}

pub fn input_style(style: Style, status: text_input::Status) -> text_input::Style {
    let has_focus = matches!(status, text_input::Status::Focused { .. });
    let amount = if status == text_input::Status::Disabled {
        0.4
    } else {
        1.0
    };
    text_input::Style {
        background: Background::Color(style.surface),
        border: Border {
            color: if has_focus {
                style.accent
            } else {
                style.border
            },
            ..border(style)
        },
        icon: style.muted,
        placeholder: fade(style.muted, 0.7),
        value: fade(style.text, amount),
        selection: fade(style.accent, 0.4),
    }
}

pub fn scroll<'a>(style: Style, content: impl Into<Element<'a>>) -> Scrollable<'a, Message> {
    let bar = scrollable::Scrollbar::new()
        .width(8)
        .scroller_width(6)
        .margin(2);
    scrollable(content)
        .direction(scrollable::Direction::Vertical(bar))
        .style(move |_, status| scroll_style(style, status))
}

fn scroll_style(style: Style, status: scrollable::Status) -> scrollable::Style {
    let strength = match status {
        scrollable::Status::Active { .. } => 0.2,
        scrollable::Status::Hovered {
            is_vertical_scrollbar_hovered: true,
            ..
        } => 0.6,
        scrollable::Status::Hovered { .. } => 0.35,
        scrollable::Status::Dragged { .. } => 0.75,
    };
    let rail = scrollable::Rail {
        background: None,
        border: Border::default(),
        scroller: scrollable::Scroller {
            background: Background::Color(fade(style.text, strength)),
            border: Border {
                radius: Radius::from(4.0),
                ..Border::default()
            },
        },
    };
    scrollable::Style {
        container: container::Style::default(),
        vertical_rail: rail,
        horizontal_rail: rail,
        gap: None,
        auto_scroll: scrollable::AutoScroll {
            background: Background::Color(style.raised),
            border: border(style),
            shadow: Shadow::default(),
            icon: style.text,
        },
    }
}

pub fn check<'a>(
    style: Style,
    title: impl text::IntoFragment<'a>,
    is_on: bool,
    change: impl Fn(bool) -> Message + 'a,
) -> Element<'a> {
    check_if(style, title, is_on, Some(change))
}

pub fn check_if<'a>(
    style: Style,
    title: impl text::IntoFragment<'a>,
    is_on: bool,
    change: Option<impl Fn(bool) -> Message + 'a>,
) -> Element<'a> {
    let amount = if change.is_some() { 1.0 } else { 0.4 };
    checkbox(is_on)
        .label(title)
        .on_toggle_maybe(change)
        .size(style.size * 1.2)
        .spacing(GAP)
        .text_size(style.size)
        .font(style.font)
        .style(move |_, status| {
            let (is_on, is_over) = match status {
                checkbox::Status::Active { is_checked }
                | checkbox::Status::Disabled { is_checked } => (is_checked, false),
                checkbox::Status::Hovered { is_checked } => (is_checked, true),
            };
            let edge = if is_on || is_over {
                style.accent
            } else {
                fade(style.text, 0.3)
            };
            let ground = if is_on { style.accent } else { style.surface };
            checkbox::Style {
                background: Background::Color(fade(ground, amount)),
                icon_color: style.accent_text,
                border: Border {
                    color: fade(edge, amount),
                    width: 1.0,
                    radius: Radius::from(5.0),
                },
                text_color: Some(fade(style.text, amount)),
            }
        })
        .into()
}

pub fn choice<'a, T>(
    style: Style,
    options: Vec<T>,
    chosen: Option<T>,
    change: impl Fn(T) -> Message + 'a,
) -> Element<'a>
where
    T: ToString + PartialEq + Clone + 'a,
{
    pick_list(options, chosen, change)
        .width(Length::Fill)
        .text_size(style.size)
        .font(style.font)
        .padding([6, 10])
        .style(move |_, status| pick_list::Style {
            text_color: style.text,
            placeholder_color: style.muted,
            handle_color: style.muted,
            background: Background::Color(style.surface),
            border: Border {
                color: if status == pick_list::Status::Active {
                    style.border
                } else {
                    style.accent
                },
                ..border(style)
            },
        })
        .menu_style(move |_| menu_style(style))
        .into()
}

pub fn choice_if<'a, T: Clone + PartialEq + 'a>(
    style: Style,
    options: Vec<Named<T>>,
    chosen: &T,
    is_possible: bool,
    change: impl Fn(T) -> Message + 'a,
) -> Element<'a> {
    let known = options.iter().find(|own| own.0 == *chosen).cloned();
    if is_possible {
        return choice(style, options, known, move |own| change(own.0));
    }
    let name = known.map(|own| own.1).unwrap_or_default();
    container(label(style, name).color(fade(style.text, 0.4)))
        .padding([6, 10])
        .width(Length::Fill)
        .clip(true)
        .style(move |_| container::Style {
            border: Border {
                color: fade(style.border, 0.6),
                ..border(style)
            },
            ..container::Style::default()
        })
        .into()
}

pub fn adder<'a, T: Clone + PartialEq + 'a>(
    style: Style,
    hint: &'a str,
    options: Vec<Named<T>>,
    to: impl Fn(T) -> Message + 'a,
) -> Element<'a> {
    let colour = if options.is_empty() {
        fade(style.muted, 0.5)
    } else {
        style.muted
    };
    pick_list(options, None::<Named<T>>, move |own| to(own.0))
        .placeholder(hint)
        .width(Length::Fill)
        .text_size(style.size)
        .font(style.font)
        .padding([6, 10])
        .style(move |_, _| pick_list::Style {
            text_color: style.text,
            placeholder_color: colour,
            handle_color: colour,
            background: Background::Color(Color::TRANSPARENT),
            border: border(style),
        })
        .menu_style(move |_| menu_style(style))
        .into()
}

pub fn tag<'a>(
    style: Style,
    sign: Element<'a>,
    name: String,
    go: Message,
    drop: Message,
) -> Element<'a> {
    let flat = move |_: &iced::Theme, status| button_style(style, Look::Flat, status);
    let name = row![sign, label(style, name)]
        .spacing(6)
        .align_y(Alignment::Center);
    let name = button(name).padding([3, 6]).on_press(go).style(flat);
    let cross = container(symbol("x", 12.0, style.muted))
        .center_x(20)
        .center_y(20);
    let cross = button(cross).padding(0).on_press(drop).style(flat);
    container(row![name, cross].align_y(Alignment::Center))
        .padding(2)
        .style(move |_| container::Style {
            background: Some(Background::Color(style.surface)),
            border: border(style),
            ..container::Style::default()
        })
        .into()
}

pub fn face_ring<'a>(style: Style, face: Element<'a>, is_chosen: bool) -> Element<'a> {
    let colour = if is_chosen {
        style.accent
    } else {
        style.background
    };
    container(face)
        .padding(3)
        .style(move |_| container::Style {
            background: Some(Background::Color(style.background)),
            border: Border {
                color: colour,
                width: 2.0,
                radius: Radius::from(100.0),
            },
            ..container::Style::default()
        })
        .into()
}

pub fn menu_style(style: Style) -> iced::overlay::menu::Style {
    iced::overlay::menu::Style {
        background: Background::Color(style.raised),
        border: border(style),
        text_color: style.text,
        selected_text_color: style.selection_text,
        selected_background: Background::Color(style.selection),
        shadow: Shadow::default(),
    }
}

pub fn range<'a>(
    style: Style,
    limits: std::ops::RangeInclusive<f32>,
    value: f32,
    step: f32,
    change: impl Fn(f32) -> Message + 'a,
) -> Element<'a> {
    slider(limits, value, change)
        .step(step)
        .style(move |_, status| slider::Style {
            rail: slider::Rail {
                backgrounds: (
                    Background::Color(style.accent),
                    Background::Color(fade(style.text, 0.18)),
                ),
                width: 4.0,
                border: Border {
                    radius: Radius::from(2.0),
                    ..Border::default()
                },
            },
            handle: slider::Handle {
                shape: slider::HandleShape::Circle {
                    radius: if status == slider::Status::Active {
                        7.0
                    } else {
                        8.0
                    },
                },
                background: Background::Color(style.accent),
                border_width: 0.0,
                border_color: Color::TRANSPARENT,
            },
        })
        .into()
}

pub fn line<'a>(style: Style) -> Element<'a> {
    rule::horizontal(1).style(move |_| rule_style(style)).into()
}

pub fn upright<'a>(style: Style) -> Element<'a> {
    rule::vertical(1).style(move |_| rule_style(style)).into()
}

fn rule_style(style: Style) -> rule::Style {
    rule::Style {
        color: style.border,
        radius: Radius::default(),
        fill_mode: rule::FillMode::Full,
        snap: true,
    }
}

pub fn clipped<'a>(content: impl Into<Element<'a>>) -> Container<'a, Message> {
    container(content)
        .clip(true)
        .width(Length::Fill)
        .align_y(Alignment::Center)
}
