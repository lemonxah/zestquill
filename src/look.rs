use crate::page::Paint;
use iced::font::Weight;
use iced::{Color, Font, Theme, color};
use serde::{Deserialize, Serialize};

pub const SMALL: f32 = 0.86;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Shade {
    #[default]
    Desktop,
    Dark,
    Light,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    pub is_dark: bool,
    pub background: Color,
    pub sidebar: Color,
    pub surface: Color,
    pub raised: Color,
    pub text: Color,
    pub muted: Color,
    pub accent: Color,
    pub accent_text: Color,
    pub selection: Color,
    pub selection_text: Color,
    pub hover: Color,
    pub border: Color,
    pub mark: Color,
    pub success: Color,
    pub warning: Color,
    pub danger: Color,
    pub shadow: Color,
    pub radius: f32,
    pub font: Font,
    pub strong: Font,
    pub size: f32,
}

impl Shade {
    pub const ALL: [Self; 3] = [Self::Desktop, Self::Dark, Self::Light];

    pub fn name(self) -> &'static str {
        match self {
            Self::Desktop => "Like the desktop",
            Self::Dark => "Dark",
            Self::Light => "Light",
        }
    }
}

pub fn fade(colour: Color, amount: f32) -> Color {
    Color {
        a: colour.a * amount,
        ..colour
    }
}

pub fn shade(place: u8, is_dark: bool) -> Color {
    let turn = f32::from(place % 12) / 12.0 * std::f32::consts::TAU;
    let part = |ahead: f32| 0.5 + 0.5 * (turn + ahead).cos();
    let own = Color::from_rgb(part(0.0), part(-2.1), part(2.1));
    let towards = if is_dark { 0.78 } else { 0.42 };
    mix(Color::from_rgb(towards, towards, towards), own, 0.38)
}

pub fn mix(first: Color, second: Color, amount: f32) -> Color {
    let blend = |first: f32, second: f32| first + (second - first) * amount;
    Color {
        r: blend(first.r, second.r),
        g: blend(first.g, second.g),
        b: blend(first.b, second.b),
        a: blend(first.a, second.a),
    }
}

impl Style {
    pub fn new(is_dark: bool, size: f32) -> Self {
        let style = if is_dark { Self::dark() } else { Self::light() };
        Self { size, ..style }
    }

    fn dark() -> Self {
        Self {
            is_dark: true,
            background: color!(0x0014_161b),
            sidebar: color!(0x001a_1d23),
            surface: color!(0x0020_242b),
            raised: color!(0x0029_2e37),
            text: color!(0x00e6_e6e3),
            muted: color!(0x009c_a0a8),
            accent: color!(0x0084_d613),
            accent_text: color!(0x001a_1d23),
            selection: color!(0x0033_4320),
            selection_text: color!(0x00f0_f2ea),
            hover: color!(0x0026_2a32),
            border: color!(0x0032_3740),
            mark: color!(0x00ff_8c14),
            success: color!(0x0084_d613),
            warning: color!(0x00ff_b04d),
            danger: color!(0x00f0_6a6a),
            shadow: Color::from_rgba8(0, 0, 0, 0.45),
            radius: 8.0,
            font: Font::DEFAULT,
            strong: Font {
                weight: Weight::Semibold,
                ..Font::DEFAULT
            },
            size: 14.0,
        }
    }

    fn light() -> Self {
        Self {
            is_dark: false,
            background: color!(0x00ef_eee9),
            sidebar: color!(0x00f6_f5f1),
            surface: color!(0x00ff_fefb),
            raised: color!(0x00ff_fefb),
            text: color!(0x001f_2126),
            muted: color!(0x0060_636b),
            accent: color!(0x0044_7a04),
            accent_text: color!(0x00ff_ffff),
            selection: color!(0x00de_eec4),
            selection_text: color!(0x001a_1d23),
            hover: color!(0x00e6_e4dc),
            border: color!(0x00d8_d6cd),
            mark: color!(0x00d9_6a00),
            success: color!(0x0044_7a04),
            warning: color!(0x009a_5b00),
            danger: color!(0x00b9_2c36),
            shadow: Color::from_rgba8(40, 36, 20, 0.18),
            ..Self::dark()
        }
    }

    pub fn theme(&self) -> Theme {
        Theme::custom(
            "zestquill",
            iced::theme::Palette {
                background: self.background,
                text: self.text,
                primary: self.accent,
                success: self.success,
                warning: self.warning,
                danger: self.danger,
            },
        )
    }

    pub fn paint(&self) -> Paint {
        Paint {
            desk: self.background,
            paper: if self.is_dark {
                self.sidebar
            } else {
                self.surface
            },
            edge: self.border,
            text: self.text,
            faint: self.muted,
            tint: mix(self.text, self.accent, 0.45),
            fresh: fade(self.accent, if self.is_dark { 0.14 } else { 0.12 }),
            select: fade(self.accent, 0.3),
            hit: fade(self.mark, 0.2),
            found: fade(self.mark, 0.45),
            wrong: self.danger,
            caret: self.mark,
            flag: mix(self.background, self.mark, 0.18),
            flag_on: mix(self.background, self.mark, 0.42),
            size: (self.size * SMALL).round(),
        }
    }
}
