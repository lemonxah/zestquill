mod fetch;
mod haul;
mod room;
mod wiki;

pub use fetch::{Broken, Fetch};
pub use haul::{Haul, Ring};
pub use room::{free, too_little};
pub use wiki::{Article, Wiki, language};

use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

const PART: &str = ".part";

#[derive(Debug, PartialEq, Eq)]
pub struct Model {
    pub address: &'static str,
    pub file: &'static str,
    pub size: u64,
    pub sum: &'static str,
}

#[derive(Clone, Debug)]
pub struct Store {
    folder: PathBuf,
    lender: Option<PathBuf>,
}

impl Model {
    pub fn megabytes(&self) -> u64 {
        self.size.div_ceil(1_000_000)
    }
}

pub fn percent(got: u64, whole: u64) -> u8 {
    let percent = (got * 100).checked_div(whole).unwrap_or(100);
    u8::try_from(percent).unwrap_or(100).min(100)
}

pub fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let words = |error: std::io::Error| format!("{}: {error}", path.display());
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(words)?;
    }
    let unfinished = path.with_extension("new");
    fs::write(&unfinished, bytes).map_err(words)?;
    fs::rename(&unfinished, path).map_err(words)
}

fn is_old_part_of(name: &str, model: &Model) -> bool {
    let Some(name) = name.strip_suffix(PART) else {
        return false;
    };
    let stem = model.file.rsplit_once('.').map(|(stem, _)| stem);
    let number = name.strip_prefix(model.file);
    let number = number.and_then(|rest| rest.strip_prefix('.'));
    stem == Some(name) || number.is_some_and(|number| number.parse::<u32>().is_ok())
}

fn has_size(known: std::io::Result<fs::Metadata>, model: &Model) -> bool {
    known.is_ok_and(|known| known.is_file() && known.len() == model.size)
}

impl Store {
    pub fn new(folder: PathBuf) -> Self {
        Self {
            folder,
            lender: None,
        }
    }

    pub fn lent_by(self, folder: PathBuf) -> Self {
        Self {
            lender: Some(folder),
            ..self
        }
    }

    pub fn path(&self, model: &Model) -> PathBuf {
        self.folder.join(model.file)
    }

    pub fn is_own(&self, model: &Model) -> bool {
        has_size(fs::symlink_metadata(self.path(model)), model)
    }

    fn lent(&self, model: &Model) -> Option<PathBuf> {
        let path = self.lender.as_ref()?.join(model.file);
        has_size(fs::metadata(&path), model).then_some(path)
    }

    pub fn find(&self, model: &Model) -> Option<PathBuf> {
        if self.is_own(model) {
            Some(self.path(model))
        } else {
            self.lent(model)
        }
    }

    pub fn has(&self, model: &Model) -> bool {
        self.find(model).is_some()
    }

    pub fn link(&self, model: &Model) -> Result<(), String> {
        if self.is_own(model) {
            return Ok(());
        }
        let missing = || format!("{} is not here", model.file);
        let lent = self.lent(model).ok_or_else(missing)?;
        let path = self.path(model);
        if fs::read_link(&path).is_ok_and(|known| known == lent) {
            return Ok(());
        }
        let words = |error: std::io::Error| format!("{}: {error}", model.file);
        fs::create_dir_all(&self.folder).map_err(words)?;
        let unfinished = self.folder.join(format!("{}.link", model.file));
        let _ = fs::remove_file(&unfinished);
        symlink(&lent, &unfinished).map_err(words)?;
        fs::rename(&unfinished, path).map_err(words)
    }

    fn part(&self, model: &Model) -> PathBuf {
        self.folder.join(format!("{}{PART}", model.file))
    }

    pub fn kept(&self, model: &Model) -> u64 {
        if self.has(model) {
            return model.size;
        }
        let part = fs::metadata(self.part(model));
        part.map_or(0, |part| part.len().min(model.size))
    }

    fn remove_old_parts(&self, model: &Model) {
        for file in fs::read_dir(&self.folder).into_iter().flatten().flatten() {
            if is_old_part_of(&file.file_name().to_string_lossy(), model) {
                let _ = fs::remove_file(file.path());
            }
        }
    }

    pub fn remove(&self, model: &Model) -> Result<(), String> {
        for file in [self.part(model), self.path(model)] {
            match fs::remove_file(file) {
                Err(error) if error.kind() != ErrorKind::NotFound => {
                    return Err(format!("{}: {error}", model.file));
                }
                _ => {}
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;

    static MODEL: Model = Model {
        address: "https://example.net/voice.bin",
        file: "voice.bin",
        size: 2_000_001,
        sum: "",
    };

    #[test]
    fn a_file_counts_only_with_its_whole_size() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::new(folder.path().join("new"));
        assert!(!store.has(&MODEL));
        store.remove(&MODEL).unwrap();
        fs::create_dir(folder.path().join("new")).unwrap();
        let file = File::create(store.path(&MODEL)).unwrap();
        file.set_len(MODEL.size - 1).unwrap();
        assert!(!store.has(&MODEL));
        file.set_len(MODEL.size).unwrap();
        assert!(store.has(&MODEL));
        assert_eq!(store.kept(&MODEL), MODEL.size);
        store.remove(&MODEL).unwrap();
        assert!(!store.has(&MODEL));
        assert_eq!(store.kept(&MODEL), 0);
        fs::write(store.part(&MODEL), "begun").unwrap();
        assert_eq!((store.has(&MODEL), store.kept(&MODEL)), (false, 5));
        store.remove(&MODEL).unwrap();
        assert_eq!(store.kept(&MODEL), 0);
        assert_eq!(MODEL.megabytes(), 3);
    }

    #[test]
    fn only_the_old_unfinished_files_of_one_model_are_removed() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::new(folder.path().to_owned());
        let own = ["voice.part", "voice.bin.7.part"];
        let others = [
            "voice.bin",
            "voice.bin.part",
            "voice.bin.part.bin",
            "voice.bin.x.part",
            "voice2.bin.7.part",
            "voice2.part",
        ];
        for name in own.iter().chain(&others) {
            File::create(folder.path().join(name)).unwrap();
        }
        store.remove_old_parts(&MODEL);
        assert!(own.iter().all(|name| !folder.path().join(name).exists()));
        assert!(others.iter().all(|name| folder.path().join(name).exists()));
    }

    #[test]
    fn a_file_of_the_other_folder_is_used_and_never_changed() {
        let folder = tempfile::tempdir().unwrap();
        let [own, other] = ["own", "other"].map(|name| folder.path().join(name));
        fs::create_dir(&other).unwrap();
        let lent = other.join(MODEL.file);
        let make = |path: &Path| File::create(path).unwrap().set_len(MODEL.size).unwrap();
        let store = Store::new(own.clone()).lent_by(other.clone());
        assert!(!store.has(&MODEL) && store.link(&MODEL).is_err() && !own.exists());
        make(&lent);
        assert!(store.has(&MODEL) && !store.is_own(&MODEL) && !own.exists());
        assert_eq!(store.find(&MODEL), Some(lent.clone()));
        assert_eq!(store.kept(&MODEL), MODEL.size);
        for _ in 0..2 {
            store.link(&MODEL).unwrap();
            assert_eq!(fs::read_link(store.path(&MODEL)).unwrap(), lent);
            assert!(!store.is_own(&MODEL));
        }
        store.remove(&MODEL).unwrap();
        assert!(lent.is_file() && fs::read_link(store.path(&MODEL)).is_err());
        store.link(&MODEL).unwrap();
        fs::remove_file(&lent).unwrap();
        assert!(!store.has(&MODEL) && store.link(&MODEL).is_err());
        make(&own.join("voice"));
        fs::rename(own.join("voice"), store.path(&MODEL)).unwrap();
        assert!(store.is_own(&MODEL) && !lent.exists());
        assert_eq!(store.find(&MODEL), Some(store.path(&MODEL)));
    }
}
