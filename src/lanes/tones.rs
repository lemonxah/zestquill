use iced::{Color, color};

const DARK: [Color; 12] = [
    color!(0x004a_90f0),
    color!(0x00e8_762c),
    color!(0x0012_b39a),
    color!(0x00c0_8d0c),
    color!(0x00e8_5d98),
    color!(0x005f_ae1c),
    color!(0x009a_86f2),
    color!(0x00ec_6a6a),
    color!(0x0035_a5cc),
    color!(0x00c0_7c38),
    color!(0x00bf_74dd),
    color!(0x008f_9f2c),
];

const LIGHT: [Color; 12] = [
    color!(0x002f_72d6),
    color!(0x00d4_5c06),
    color!(0x000b_8f7a),
    color!(0x00a8_7b00),
    color!(0x00cf_4a88),
    color!(0x004a_8f10),
    color!(0x0076_57e0),
    color!(0x00d1_3f40),
    color!(0x001f_86ab),
    color!(0x00a8_621f),
    color!(0x00a0_4bc4),
    color!(0x006f_7f1c),
];

pub fn tone(place: usize, is_dark: bool) -> Color {
    let tones = if is_dark { &DARK } else { &LIGHT };
    tones[place % tones.len()]
}
