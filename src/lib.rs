pub mod page;

use std::borrow::Cow;

pub const NAME: &str = "zestquill";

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
