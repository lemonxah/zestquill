use crate::look::Shade;
use iced::Size;
use quill_book::files::write_whole;
use quill_book::{Degree, Quotes};
use quill_local::{Mind, Partner};
use quill_mate::{Lengths, Stale, first_phrases};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use toml::{Table, Value};

pub const LEAST_WIDTH: f32 = 900.0;
pub const LEAST_HEIGHT: f32 = 600.0;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Dirs {
    pub settings: PathBuf,
    pub data: PathBuf,
    pub documents: PathBuf,
}

pub fn short_path(path: &Path) -> String {
    let home = std::env::home_dir().filter(|home| home.components().count() > 1);
    let inside = home.and_then(|home| path.strip_prefix(home).ok().map(Path::to_owned));
    match inside {
        Some(inside) => Path::new("~").join(inside).display().to_string(),
        None => path.display().to_string(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Panel {
    pub width: f32,
    pub is_open: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Beside {
    pub is_own: bool,
    pub width: f32,
    pub height: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Split {
    #[default]
    Whole,
    Below,
    Beside,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Pads {
    pub split: Split,
    pub below: f32,
    pub beside: f32,
    pub is_own: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Slip {
    pub id: u32,
    pub is_open: bool,
    pub place: Beside,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Desk {
    pub is_play_left: bool,
    pub pad: u32,
    pub has_pad: bool,
    pub talk_pad: Option<u32>,
    pub play: Beside,
    pub slips: Vec<Slip>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub shade: Shade,
    pub text_size: f32,
    pub page_size: f32,
    pub is_manuscript: bool,
    pub author: String,
    pub books: PathBuf,
    pub last: PathBuf,
    pub exports: PathBuf,
    pub width: f32,
    pub height: f32,
    pub is_large: bool,
    pub is_play: bool,
    pub play_width: f32,
    pub is_talk: bool,
    pub is_leading: bool,
    pub has_spelling: bool,
    pub quotes: Quotes,
    pub pads: Pads,
    pub checks: f32,
    pub is_looking_up: bool,
    pub mind: Option<Mind>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub program: Option<Partner>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub agreed: Vec<Partner>,
    pub answers: [usize; 3],
    pub is_scene_kept: bool,
    pub openness: Degree,
    pub is_noting: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avoided: Option<String>,
    pub list: Panel,
    pub side: Panel,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub models: BTreeMap<Partner, String>,
    pub desks: BTreeMap<String, Desk>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            shade: Shade::Desktop,
            text_size: 14.0,
            page_size: 1.0,
            is_manuscript: false,
            author: String::new(),
            books: PathBuf::new(),
            last: PathBuf::new(),
            exports: PathBuf::new(),
            width: 1280.0,
            height: 800.0,
            is_large: false,
            is_play: true,
            play_width: 360.0,
            is_talk: false,
            is_leading: true,
            has_spelling: true,
            quotes: Quotes::default(),
            pads: Pads::default(),
            checks: 250.0,
            is_looking_up: false,
            mind: None,
            program: None,
            agreed: Vec::new(),
            answers: Lengths::default().words(),
            is_scene_kept: true,
            openness: Degree::High,
            is_noting: true,
            avoided: None,
            list: Panel {
                width: 250.0,
                is_open: true,
            },
            side: Panel {
                width: 330.0,
                is_open: false,
            },
            models: BTreeMap::new(),
            desks: BTreeMap::new(),
        }
    }
}

impl Settings {
    pub fn lengths(&self) -> Lengths {
        Lengths::new(self.answers)
    }

    pub fn avoided(&self) -> String {
        self.avoided.clone().unwrap_or_else(first_phrases)
    }

    pub fn stale(&self) -> Stale {
        match &self.avoided {
            Some(own) => Stale::of(own),
            None => Stale::default(),
        }
    }
}

impl Default for Pads {
    fn default() -> Self {
        Self {
            split: Split::Whole,
            below: 0.6,
            beside: 0.5,
            is_own: false,
        }
    }
}

impl Beside {
    pub fn size(&self, first: Size, least: Size) -> Size {
        let own = |value: f32, first: f32, least: f32| {
            if value.is_finite() && value > 0.0 {
                value.clamp(least, 8000.0)
            } else {
                first
            }
        };
        Size::new(
            own(self.width, first.width, least.width),
            own(self.height, first.height, least.height),
        )
    }

    pub fn set_size(&mut self, size: Size) {
        (self.width, self.height) = (size.width, size.height);
    }
}

fn own_documents(config: &Path, home: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(config.join("user-dirs.dirs")).ok()?;
    let mut lines = text.lines().map(str::trim);
    let line = lines.find_map(|line| line.strip_prefix("XDG_DOCUMENTS_DIR="))?;
    let path = line.trim_matches('"');
    match path.strip_prefix("$HOME/") {
        Some(own) => Some(home.join(own)),
        None => Some(PathBuf::from(path)).filter(|path| path.is_absolute()),
    }
}

impl Dirs {
    pub fn system() -> Self {
        let folder = |name: &str| {
            let path = std::env::var_os(name).map(PathBuf::from);
            path.filter(|path| path.is_absolute())
        };
        let home = folder("HOME").unwrap_or_else(|| "/".into());
        let config = folder("XDG_CONFIG_HOME").unwrap_or_else(|| home.join(".config"));
        let data = folder("XDG_DATA_HOME").unwrap_or_else(|| home.join(".local/share"));
        Self {
            settings: config.join(crate::NAME).join("settings.toml"),
            data: data.join(crate::NAME),
            documents: own_documents(&config, &home).unwrap_or_else(|| home.join("Documents")),
        }
    }

    pub fn inside(folder: &Path) -> Self {
        Self {
            settings: folder.join("settings.toml"),
            data: folder.join("data"),
            documents: folder.join("Documents"),
        }
    }
}

fn merged(own: Table, mut known: Table, mut now: Table) -> Table {
    for (key, own) in own {
        let all = match (own, known.remove(&key), now.remove(&key)) {
            (own, Some(known), now) if own == known => now,
            (Value::Table(own), Some(Value::Table(known)), Some(Value::Table(now))) => {
                Some(Value::Table(merged(own, known, now)))
            }
            (own, ..) => Some(own),
        };
        now.extend(all.map(|all| (key, all)));
    }
    for (key, _) in known {
        now.remove(&key);
    }
    now
}

impl Settings {
    pub fn read(dirs: &Dirs) -> Self {
        let text = std::fs::read_to_string(&dirs.settings).unwrap_or_default();
        let settings: Self = toml::from_str(&text).unwrap_or_default();
        settings.checked()
    }

    pub fn checked(mut self) -> Self {
        let within = |value: f32, least: f32, most: f32, first: f32| {
            if value.is_finite() {
                value.clamp(least, most)
            } else {
                first
            }
        };
        self.text_size = within(self.text_size, 11.0, 24.0, 14.0);
        self.page_size = within(self.page_size, 0.6, 3.0, 1.0);
        self.width = within(self.width, LEAST_WIDTH, 8000.0, 1280.0);
        self.height = within(self.height, LEAST_HEIGHT, 6000.0, 800.0);
        self.list.width = within(self.list.width, 200.0, 460.0, 250.0);
        self.side.width = within(self.side.width, 260.0, 620.0, 330.0);
        self.pads.below = within(self.pads.below, 0.2, 0.85, 0.6);
        self.pads.beside = within(self.pads.beside, 0.2, 0.85, 0.5);
        self.play_width = within(self.play_width, 300.0, 760.0, 360.0);
        self
    }

    pub fn write(&self, dirs: &Dirs, known: &Self) -> Result<(), String> {
        let table = |own: &Self| Table::try_from(own).map_err(|error| error.to_string());
        let own = table(self)?;
        let now = std::fs::read_to_string(&dirs.settings).ok();
        let now = now.and_then(|text| text.parse::<Table>().ok());
        let all = match now {
            Some(now) => merged(own, table(known)?, now),
            None => own,
        };
        let text = toml::to_string(&all).map_err(|error| error.to_string())?;
        write_whole(&dirs.settings, text.as_bytes()).map_err(|error| error.to_string())
    }

    pub fn home(&self, dirs: &Dirs) -> PathBuf {
        if self.books.as_os_str().is_empty() {
            dirs.documents.join(crate::NAME)
        } else {
            self.books.clone()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_come_back_and_broken_ones_do_no_harm() {
        let home = tempfile::tempdir().unwrap();
        let dirs = Dirs::inside(home.path());
        assert_eq!(Settings::read(&dirs), Settings::default());
        let mut settings = Settings {
            shade: Shade::Light,
            author: "A \"writer\"".into(),
            last: "/tmp/a".into(),
            program: Some(Partner::Gemini),
            agreed: vec![Partner::Gemini, Partner::Claude],
            models: [(Partner::Gemini, "helium-low".to_owned())].into(),
            ..Settings::default()
        };
        settings.list.width = 300.0;
        let desk = settings.desks.entry("a.book-1".into()).or_default();
        desk.play.is_own = true;
        desk.play.set_size(Size::new(500.0, 900.0));
        (desk.pad, desk.has_pad, desk.talk_pad) = (12, true, Some(14));
        desk.slips = vec![Slip {
            id: 14,
            is_open: true,
            place: desk.play,
        }];
        settings.pads.split = Split::Beside;
        settings.write(&dirs, &Settings::default()).unwrap();
        assert_eq!(Settings::read(&dirs), settings);
        std::fs::write(&dirs.settings, "width = nan\ntext_size = 900.0").unwrap();
        let read = Settings::read(&dirs);
        assert_eq!((read.width, read.text_size), (1280.0, 24.0));
        std::fs::write(&dirs.settings, "width = [").unwrap();
        assert_eq!(Settings::read(&dirs), Settings::default());
    }

    #[test]
    fn two_windows_keep_what_each_of_them_changed() {
        let home = tempfile::tempdir().unwrap();
        let dirs = Dirs::inside(home.path());
        let first = Settings {
            avoided: Some("one\ntwo".into()),
            ..Settings::default()
        };
        first.write(&dirs, &Settings::default()).unwrap();
        let (mut one, mut two) = (Settings::read(&dirs), Settings::read(&dirs));
        one.avoided = Some("one\ntwo\nthree".into());
        one.desks.entry("a".into()).or_default().pad = 3;
        one.write(&dirs, &first).unwrap();
        two.list.width = 300.0;
        two.author = "Somebody".into();
        two.desks.entry("b".into()).or_default().pad = 4;
        two.write(&dirs, &first).unwrap();
        let all = Settings::read(&dirs);
        assert_eq!((&all.avoided, &all.author), (&one.avoided, &two.author));
        assert_eq!((all.list, all.side), (two.list, one.side));
        assert_eq!((all.desks["a"].pad, all.desks["b"].pad), (3, 4));
        let known = one.clone();
        one.avoided = None;
        one.write(&dirs, &known).unwrap();
        let all = Settings::read(&dirs);
        assert_eq!((all.avoided, all.author), (None, two.author));
    }

    #[test]
    fn a_window_beside_the_book_gets_a_size_that_can_be_used() {
        let (first, least) = (Size::new(520.0, 760.0), Size::new(380.0, 460.0));
        let mut own = Beside::default();
        assert_eq!(own.size(first, least), first);
        own.set_size(Size::new(100.0, f32::NAN));
        assert_eq!(own.size(first, least), Size::new(380.0, 760.0));
        own.set_size(Size::new(700.0, 1300.0));
        assert_eq!(own.size(first, least), Size::new(700.0, 1300.0));
    }

    #[test]
    fn books_go_into_the_documents_until_a_folder_is_chosen() {
        let dirs = Dirs::inside(Path::new("/x"));
        let mut settings = Settings::default();
        assert_eq!(settings.home(&dirs), Path::new("/x/Documents/zestquill"));
        settings.books = "/books".into();
        assert_eq!(settings.home(&dirs), Path::new("/books"));
    }
}
