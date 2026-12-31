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
            background: color!(0x0012_1216),
            sidebar: color!(0x0018_181d),
            surface: color!(0x001e_1e26),
            raised: color!(0x0028_2832),
            text: color!(0x00e4_e4e8),
            muted: color!(0x009a_9aac),
            accent: color!(0x006a_a4f5),
            accent_text: color!(0x000c_1526),
            selection: color!(0x002c_4266),
            selection_text: color!(0x00e4_e4e8),
            hover: color!(0x0024_242d),
            border: color!(0x0030_303b),
            success: color!(0x008c_cf6e),
            warning: color!(0x00f0_c45f),
            danger: color!(0x00f0_5f6a),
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
            background: color!(0x00f4_f4f8),
            sidebar: color!(0x00ec_ecf2),
            surface: color!(0x00ff_ffff),
            raised: color!(0x00ff_ffff),
            text: color!(0x001c_1c22),
            muted: color!(0x0063_6372),
            accent: color!(0x002f_6fd0),
            accent_text: color!(0x00ff_ffff),
            selection: color!(0x00cf_e0fb),
            selection_text: color!(0x0010_233f),
            hover: color!(0x00e2_e2eb),
            border: color!(0x00d8_d8e2),
            success: color!(0x002f_8a3c),
            warning: color!(0x009a_6700),
            danger: color!(0x00c4_313d),
            shadow: Color::from_rgba8(20, 20, 40, 0.18),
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
            select: fade(self.accent, 0.32),
            hit: fade(self.warning, 0.22),
            found: fade(self.warning, 0.5),
            caret: self.text,
        }
    }
}
