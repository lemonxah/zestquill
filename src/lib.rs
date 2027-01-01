pub mod app;
mod export;
mod keeper;
pub mod kit;
mod lanes;
pub mod look;
mod lore;
mod pads;
pub mod page;
mod play;
mod proof;
mod run;
pub mod settings;
pub mod shelf;
mod spelling;
mod symbols;
pub mod view;

pub use run::run;

use std::borrow::Cow;

pub const NAME: &str = "zestquill";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn fonts() -> Vec<Cow<'static, [u8]>> {
    let fonts: [&'static [u8]; 8] = [
        include_bytes!("../assets/fonts/LibertinusSerif-Regular.otf"),
        include_bytes!("../assets/fonts/LibertinusSerif-Italic.otf"),
        include_bytes!("../assets/fonts/LibertinusSerif-Bold.otf"),
        include_bytes!("../assets/fonts/LibertinusSerif-BoldItalic.otf"),
        include_bytes!("../assets/fonts/CourierPrime-Regular.ttf"),
        include_bytes!("../assets/fonts/CourierPrime-Italic.ttf"),
        include_bytes!("../assets/fonts/CourierPrime-Bold.ttf"),
        include_bytes!("../assets/fonts/CourierPrime-BoldItalic.ttf"),
    ];
    fonts.into_iter().map(Cow::Borrowed).collect()
}
