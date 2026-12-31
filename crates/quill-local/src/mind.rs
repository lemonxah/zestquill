mod card;
mod table;

pub use card::card;
pub use table::{Entry, Mind, Task};
#[cfg(test)]
pub use tests::pretend;

use crate::desk::Places;
use quill_files::{Broken, Haul, Model, Ring, Store, free, percent, too_little, write};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

const BLOBS: &str = "models/blobs";
const MANIFESTS: &str = "models/manifests/registry.ollama.ai/library";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum State {
    #[default]
    Missing,
    Begun(u8),
    Coming(u8),
    Lent,
    Here,
}

pub type States = [State; Mind::ALL.len()];

#[derive(Clone, Debug)]
pub struct Folders {
    pub own: PathBuf,
    lender: Option<PathBuf>,
}

pub struct Shelf {
    folders: Folders,
    ring: Ring,
    coming: Option<(Mind, Haul)>,
}

impl State {
    pub fn is_ready(self) -> bool {
        matches!(self, Self::Here | Self::Lent)
    }
}

impl Folders {
    pub fn new(data: &Path, lender: Option<&Path>) -> Self {
        let folder = |data: &Path| data.join("mind");
        Self {
            own: folder(data),
            lender: lender.map(folder),
        }
    }

    fn store(&self) -> Store {
        let store = Store::new(self.own.join(BLOBS));
        match &self.lender {
            Some(lender) => store.lent_by(lender.join(BLOBS)),
            None => store,
        }
    }

    fn is_listed(&self, mind: Mind) -> bool {
        mind.place(&self.own).is_file()
    }

    pub fn state(&self, mind: Mind) -> State {
        let store = self.store();
        let is_lent = || {
            let lender = self.lender.as_ref();
            lender.is_some_and(|lender| mind.place(lender).is_file())
        };
        if !mind.files().all(|file| store.has(file)) {
            State::Missing
        } else if self.is_listed(mind) && mind.files().all(|file| store.is_own(file)) {
            State::Here
        } else if self.is_listed(mind) || is_lent() {
            State::Lent
        } else {
            State::Missing
        }
    }

    pub fn prepare(&self, mind: Mind) -> Result<(), String> {
        if !self.state(mind).is_ready() {
            return Err(format!("{} is not here", mind.entry().name));
        }
        let store = self.store();
        mind.files().try_for_each(|file| store.link(file))?;
        if self.is_listed(mind) {
            return Ok(());
        }
        self.list(mind)
    }

    fn list(&self, mind: Mind) -> Result<(), String> {
        write(&mind.place(&self.own), mind.manifest().as_bytes())
    }

    fn is_empty(&self) -> bool {
        let files = fs::read_dir(self.own.join(BLOBS));
        files.is_ok_and(|mut files| files.next().is_none())
    }
}

impl Mind {
    fn manifest(self) -> String {
        let part = |kind: &str, model: &Model| {
            serde_json::json!({
                "mediaType": kind,
                "digest": format!("sha256:{}", model.sum),
                "size": model.size,
            })
        };
        let entry = self.entry();
        let layers = entry.layers.iter().map(|(kind, model)| {
            let kind = format!("application/vnd.ollama.image.{kind}");
            part(&kind, model)
        });
        serde_json::json!({
            "schemaVersion": 2,
            "mediaType": "application/vnd.docker.distribution.manifest.v2+json",
            "config": part("application/vnd.docker.container.image.v1+json", entry.config),
            "layers": layers.collect::<Vec<_>>(),
            "runner": "llamacpp",
            "format": "gguf",
        })
        .to_string()
    }

    fn place(self, folder: &Path) -> PathBuf {
        let own = self.entry().key.replace(':', "/");
        folder.join(MANIFESTS).join(own)
    }

    pub fn size(self) -> u64 {
        self.files().map(|file| file.size).sum()
    }

    fn files_without(self, others: impl Fn(Self) -> bool) -> Vec<&'static Model> {
        let is_other = |other: &Self| *other != self && others(*other);
        let others = Self::ALL.into_iter().filter(is_other);
        let others: Vec<_> = others.flat_map(Self::files).collect();
        self.files().filter(|file| !others.contains(file)).collect()
    }
}

impl Shelf {
    pub fn new(places: &Places, ring: Ring) -> Self {
        Self {
            folders: places.minds(),
            ring,
            coming: None,
        }
    }

    pub fn is_busy(&self) -> bool {
        self.coming.is_some()
    }

    pub fn states(&self) -> States {
        Mind::ALL.map(|mind| self.state(mind))
    }

    fn state(&self, mind: Mind) -> State {
        let coming = self.coming.as_ref();
        if let Some((_, haul)) = coming.filter(|(wanted, _)| *wanted == mind) {
            return State::Coming(haul.percent());
        }
        let known = self.folders.state(mind);
        if known.is_ready() {
            return known;
        }
        let store = self.folders.store();
        let kept = |files: &[&Model]| files.iter().map(|file| store.kept(file)).sum();
        match kept(&mind.files_without(|_| true)) {
            0 => State::Missing,
            _ => State::Begun(percent(
                kept(&mind.files().collect::<Vec<_>>()),
                mind.size(),
            )),
        }
    }

    pub fn missing(&self, mind: Mind) -> u64 {
        let store = self.folders.store();
        mind.files().map(|file| file.size - store.kept(file)).sum()
    }

    pub fn get(&mut self, mind: Mind) -> Result<(), String> {
        if self.is_busy() {
            return Ok(());
        }
        let store = self.folders.store();
        let (missing, free) = (self.missing(mind), free(&self.folders.own));
        if let Some(problem) = free.and_then(|free| too_little(missing, free)) {
            return Err(format!("{} {problem}", mind.entry().name));
        }
        let haul = Haul::start(mind.files(), store, Broken::Kept, self.ring.clone());
        self.coming = haul.map(|haul| (mind, haul));
        if self.is_busy() {
            return Ok(());
        }
        self.folders.list(mind)
    }

    pub fn stop(&mut self) {
        self.coming = None;
    }

    pub fn remove(&mut self, mind: Mind) -> Result<(), String> {
        self.coming.take_if(|(wanted, _)| *wanted == mind);
        let (folder, store) = (&self.folders.own, self.folders.store());
        let words = |path: &Path, error: std::io::Error| match error.kind() {
            ErrorKind::NotFound => Ok(()),
            _ => Err(format!("{}: {error}", path.display())),
        };
        let place = mind.place(folder);
        fs::remove_file(&place).or_else(|error| words(&place, error))?;
        for file in mind.files_without(|other| self.folders.is_listed(other)) {
            store.remove(file)?;
        }
        if !self.folders.is_empty() {
            return Ok(());
        }
        fs::remove_dir_all(folder).or_else(|error| words(folder, error))
    }

    pub fn follow(&mut self) -> Result<(), String> {
        let Some((mind, haul)) = &mut self.coming else {
            return Ok(());
        };
        let mind = *mind;
        let Some(ended) = haul.follow() else {
            return Ok(());
        };
        self.coming = None;
        let ended = ended.and_then(|()| self.folders.list(mind));
        ended.map_err(|problem| format!("{}: {problem}", mind.entry().name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::sync::Arc;

    fn store(folder: &Path) -> Store {
        Store::new(folder.join(BLOBS))
    }

    fn folder(data: &Path) -> PathBuf {
        data.join("mind")
    }

    pub fn pretend(folder: &Path, mind: Mind) {
        let store = store(folder);
        fs::create_dir_all(folder.join(BLOBS)).unwrap();
        for file in mind.files() {
            let made = File::create(store.path(file)).unwrap();
            made.set_len(file.size).unwrap();
        }
        write(&mind.place(folder), mind.manifest().as_bytes()).unwrap();
    }

    fn begin(folder: &Path, file: &Model, size: u64) {
        fs::create_dir_all(folder.join(BLOBS)).unwrap();
        let part = File::create(folder.join(BLOBS).join(format!("{}.part", file.file)));
        part.unwrap().set_len(size).unwrap();
    }

    fn shelf(data: &Path) -> Shelf {
        Shelf::new(&Places::inside(data), Arc::new(|| ()))
    }

    fn largest(mind: Mind) -> &'static Model {
        mind.files().max_by_key(|file| file.size).unwrap()
    }

    #[test]
    fn a_model_is_here_only_with_all_its_files() {
        let data = tempfile::tempdir().unwrap();
        let folder = folder(data.path());
        let mut shelf = shelf(data.path());
        assert_eq!(shelf.states(), States::default());
        shelf.remove(Mind::Bolt).unwrap();
        pretend(&folder, Mind::Bolt);
        assert_eq!(shelf.states()[0], State::Here);
        store(&folder).remove(Mind::Bolt.entry().config).unwrap();
        assert_eq!(shelf.states()[0], State::Begun(99));
        shelf.remove(Mind::Bolt).unwrap();
        assert!(!folder.exists());
    }

    #[test]
    fn deleting_a_model_leaves_the_others_alone() {
        let data = tempfile::tempdir().unwrap();
        let folder = folder(data.path());
        let mut shelf = shelf(data.path());
        for mind in Mind::ALL {
            pretend(&folder, mind);
        }
        assert_eq!(shelf.states(), [State::Here; Mind::ALL.len()]);
        for (count, mind) in Mind::ALL.into_iter().enumerate() {
            shelf.remove(mind).unwrap();
            let states = shelf.states();
            let (gone, left) = states.split_at(count + 1);
            assert!(gone.iter().all(|state| *state == State::Missing));
            assert!(left.iter().all(|state| *state == State::Here));
        }
        assert!(!folder.exists());
    }

    #[test]
    fn what_is_left_of_a_stopped_download_is_told_and_deleted() {
        let data = tempfile::tempdir().unwrap();
        let folder = folder(data.path());
        let mut shelf = shelf(data.path());
        let half = Mind::Gemma12b.size() / 2;
        begin(&folder, largest(Mind::Gemma12b), half);
        let [bolt, small, big, ..] = shelf.states();
        assert!(matches!(big, State::Begun(49..=50)), "{big:?}");
        assert_eq!([bolt, small], [State::Missing; 2]);
        pretend(&folder, Mind::GemmaE4b);
        shelf.remove(Mind::GemmaE4b).unwrap();
        assert_eq!(shelf.states()[2], big);
        shelf.remove(Mind::Gemma12b).unwrap();
        assert!(!folder.exists());
    }

    #[test]
    fn files_that_are_all_here_need_no_download() {
        let data = tempfile::tempdir().unwrap();
        let folder = folder(data.path());
        let mut shelf = shelf(data.path());
        pretend(&folder, Mind::Nemo);
        fs::remove_file(Mind::Nemo.place(&folder)).unwrap();
        assert_eq!(shelf.states()[Mind::Nemo as usize], State::Begun(100));
        shelf.get(Mind::Nemo).unwrap();
        assert!(!shelf.is_busy());
        assert_eq!(shelf.states()[Mind::Nemo as usize], State::Here);
    }

    #[test]
    fn a_manifest_names_every_file() {
        for mind in Mind::ALL {
            let manifest: serde_json::Value = serde_json::from_str(&mind.manifest()).unwrap();
            let layers = manifest["layers"].as_array().unwrap();
            let parts: Vec<_> = std::iter::once(&manifest["config"]).chain(layers).collect();
            assert_eq!(parts.len(), mind.files().count());
            for (part, file) in parts.into_iter().zip(mind.files()) {
                assert_eq!(part["digest"], format!("sha256:{}", file.sum));
                assert_eq!(part["size"], file.size);
            }
        }
        let place = Mind::Bolt.place(Path::new("/mind"));
        assert!(place.ends_with("registry.ollama.ai/library/nemotron-3.5-bolt/e2b"));
    }

    #[test]
    fn a_model_of_zestmate_is_used_from_there_and_stays_as_it_is() {
        let data = tempfile::tempdir().unwrap();
        let [own, other] = ["zestquill", "zestmate"].map(|name| data.path().join(name));
        let places = Places {
            data: own.clone(),
            lender: Some(other.clone()),
            programs: Vec::new(),
        };
        let mut shelf = Shelf::new(&places, Arc::new(|| ()));
        let state = |shelf: &Shelf| shelf.states()[Mind::Nemo as usize];
        assert_eq!(state(&shelf), State::Missing);
        assert_eq!(shelf.missing(Mind::Nemo), Mind::Nemo.size());
        pretend(&folder(&other), Mind::Nemo);
        assert_eq!((state(&shelf), shelf.missing(Mind::Nemo)), (State::Lent, 0));
        assert_eq!(shelf.states()[Mind::Rocinante as usize], State::Missing);
        assert!(shelf.missing(Mind::Rocinante) < Mind::Rocinante.size());
        assert!(!own.exists());
        let before = seen(&other);
        shelf.folders.prepare(Mind::Nemo).unwrap();
        shelf.folders.prepare(Mind::Nemo).unwrap();
        assert_eq!(state(&shelf), State::Lent);
        for file in Mind::Nemo.files() {
            let link = fs::read_link(store(&folder(&own)).path(file)).unwrap();
            assert_eq!(link, store(&folder(&other)).path(file));
        }
        assert!(Mind::Nemo.place(&folder(&own)).is_file());
        shelf.remove(Mind::Nemo).unwrap();
        assert!(!folder(&own).exists());
        assert_eq!((state(&shelf), seen(&other)), (State::Lent, before));
        shelf.folders.prepare(Mind::Nemo).unwrap();
        fs::remove_dir_all(&other).unwrap();
        assert_eq!(state(&shelf), State::Missing);
        assert!(shelf.folders.prepare(Mind::Nemo).is_err());
    }

    fn seen(folder: &Path) -> Vec<(PathBuf, u64, std::time::SystemTime)> {
        let mut seen = Vec::new();
        let mut folders = vec![folder.to_owned()];
        while let Some(folder) = folders.pop() {
            for file in fs::read_dir(folder).unwrap().flatten() {
                let known = file.metadata().unwrap();
                if known.is_dir() {
                    folders.push(file.path());
                }
                seen.push((file.path(), known.len(), known.modified().unwrap()));
            }
        }
        seen.sort();
        seen
    }
}
