use crate::work::Fault;
use std::fs::File;
use std::io::Read;
use std::path::Path;
use typst::foundations::Bytes;
use typst::visualize::{ExchangeFormat, RasterImage};

pub const MOST_BYTES: u64 = 50_000_000;
const MOST_SIDE: u32 = 10_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Jpeg,
    Png,
}

#[derive(Clone, Debug)]
pub struct Cover {
    pub data: Vec<u8>,
    pub kind: Kind,
    pub wide: u32,
    pub high: u32,
}

impl Kind {
    pub fn file(self) -> &'static str {
        match self {
            Self::Jpeg => "cover.jpg",
            Self::Png => "cover.png",
        }
    }

    pub fn mime(self) -> &'static str {
        match self {
            Self::Jpeg => "image/jpeg",
            Self::Png => "image/png",
        }
    }
}

fn two(data: &[u8], at: usize) -> Option<u32> {
    let part = data.get(at..at + 2)?;
    Some(u32::from(part[0]) << 8 | u32::from(part[1]))
}

fn png(data: &[u8]) -> Option<(u32, u32)> {
    if !data.starts_with(b"\x89PNG\r\n\x1a\n") || data.get(12..16)? != b"IHDR" {
        return None;
    }
    let side = |at| Some(two(data, at)? << 16 | two(data, at + 2)?);
    Some((side(16)?, side(20)?))
}

fn jpeg(data: &[u8]) -> Option<(u32, u32)> {
    if !data.starts_with(&[0xff, 0xd8]) {
        return None;
    }
    let mut at = 2;
    loop {
        if *data.get(at)? != 0xff {
            return None;
        }
        let kind = *data.get(at + 1)?;
        match kind {
            0xff => at += 1,
            0x01 | 0xd0..=0xd8 => at += 2,
            0xc0..=0xc3 | 0xc5..=0xc7 | 0xc9..=0xcb | 0xcd..=0xcf => {
                return Some((two(data, at + 7)?, two(data, at + 5)?));
            }
            0xd9 | 0xda => return None,
            _ => at += 2 + two(data, at + 2)?.max(2) as usize,
        }
    }
}

impl Cover {
    pub fn new(data: Vec<u8>) -> Option<Self> {
        let found = png(&data).map(|size| (Kind::Png, size));
        let (kind, (wide, high)) = found.or_else(|| Some((Kind::Jpeg, jpeg(&data)?)))?;
        let is_fitting = |side: u32| (1..=MOST_SIDE).contains(&side);
        if !is_fitting(wide) || !is_fitting(high) {
            return None;
        }
        let format = match kind {
            Kind::Jpeg => ExchangeFormat::Jpg,
            Kind::Png => ExchangeFormat::Png,
        };
        RasterImage::plain(Bytes::new(data.clone()), format).ok()?;
        Some(Self {
            data,
            kind,
            wide,
            high,
        })
    }

    pub fn read(path: &Path) -> Result<Self, Fault> {
        let is_file = std::fs::metadata(path)
            .map_err(Fault::file(path))?
            .is_file();
        if !is_file {
            return Err(Fault::Cover(path.to_owned()));
        }
        let file = File::open(path).map_err(Fault::file(path))?;
        let mut data = Vec::new();
        let mut file = file.take(MOST_BYTES + 1);
        file.read_to_end(&mut data).map_err(Fault::file(path))?;
        let found = if data.len() as u64 > MOST_BYTES {
            None
        } else {
            Self::new(data)
        };
        found.ok_or_else(|| Fault::Cover(path.to_owned()))
    }

    pub fn is_small(&self) -> bool {
        self.wide < 625 || self.high < 1000
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use proptest::prelude::*;

    pub const DOT: [u8; 69] = [
        137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 2,
        0, 0, 0, 144, 119, 83, 222, 0, 0, 0, 12, 73, 68, 65, 84, 120, 218, 99, 80, 112, 72, 0, 0,
        1, 68, 0, 193, 53, 112, 69, 238, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
    ];

    #[test]
    fn a_picture_is_known_by_its_first_bytes() {
        let cover = Cover::new(DOT.to_vec());
        assert!(cover.is_some_and(|cover| cover.kind == Kind::Png && cover.is_small()));
        assert!(Cover::new(Vec::new()).is_none());
        assert!(Cover::new(b"GIF89a".to_vec()).is_none());
        assert!(Cover::new(DOT[..40].to_vec()).is_none());
    }

    #[test]
    fn a_picture_with_huge_sides_is_refused_before_it_is_opened() {
        let mut data = DOT.to_vec();
        data[16..24].copy_from_slice(&[0x7f, 0xff, 0xff, 0xff, 0x7f, 0xff, 0xff, 0xff]);
        assert!(Cover::new(data).is_none());
    }

    #[test]
    fn a_folder_or_a_device_is_no_cover() {
        for path in ["/dev/zero", "/"] {
            let found = Cover::read(Path::new(path));
            assert!(matches!(found, Err(Fault::Cover(_))));
        }
        assert!(matches!(
            Cover::read(Path::new("/no/cover.png")),
            Err(Fault::File(..))
        ));
    }

    proptest! {
        #[test]
        fn broken_pictures_never_panic(tail in prop::collection::vec(any::<u8>(), 0..200), is_png: bool) {
            let mut data = if is_png { DOT[..16].to_vec() } else { vec![0xff, 0xd8, 0xff] };
            data.extend(tail);
            let _ = Cover::new(data);
        }
    }
}
