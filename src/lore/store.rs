use quill_book::files::write_whole;
use quill_mate::lore::Lore;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

const FOLDER: &str = "import";
const FILE: &str = "lore.json";
const ASIDE: &str = "lore-unreadable.json";
const PAUSE: Duration = Duration::from_secs(4);
const LARGEST: u64 = 256 * 1024 * 1024;

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    is_taken: bool,
    lore: Lore,
}

#[derive(Default)]
pub struct Store {
    path: Option<PathBuf>,
    is_due: bool,
    written: Option<Instant>,
    work: Option<JoinHandle<()>>,
}

fn write(path: &Path, kept: &Kept) {
    if let Ok(bytes) = serde_json::to_vec(kept) {
        let _ = write_whole(path, &bytes);
    }
}

impl Store {
    pub fn at(folder: &Path) -> Self {
        Self {
            path: Some(folder.join(FOLDER).join(FILE)),
            ..Self::default()
        }
    }

    pub fn read(&self) -> Option<(Lore, bool)> {
        let path = self.path.as_ref()?;
        let size = std::fs::metadata(path).ok()?.len();
        let bytes = std::fs::read(path).ok().filter(|_| size <= LARGEST)?;
        match serde_json::from_slice::<Kept>(&bytes) {
            Ok(kept) => Some((kept.lore.checked(), kept.is_taken)),
            Err(_) => {
                let _ = std::fs::rename(path, path.with_file_name(ASIDE));
                None
            }
        }
    }

    pub fn touch(&mut self) {
        self.is_due = true;
    }

    pub fn is_due(&self) -> bool {
        self.is_due
    }

    pub fn tick(&mut self, now: Instant, lore: Option<&Lore>, is_taken: bool) {
        let since = |own: Instant| now.saturating_duration_since(own) >= PAUSE;
        let is_free = self.work.as_ref().is_none_or(JoinHandle::is_finished);
        if !self.is_due || !is_free || !self.written.is_none_or(since) {
            return;
        }
        let (Some(path), Some(lore)) = (self.path.clone(), lore) else {
            self.is_due = false;
            return;
        };
        let kept = Kept {
            is_taken,
            lore: lore.clone(),
        };
        (self.is_due, self.written) = (false, Some(now));
        self.work = Some(std::thread::spawn(move || write(&path, &kept)));
    }

    fn wait(&mut self) {
        if let Some(work) = self.work.take() {
            let _ = work.join();
        }
    }

    pub fn close(&mut self, lore: Option<&Lore>, is_taken: bool) {
        self.wait();
        if let (true, Some(path), Some(lore)) = (self.is_due, &self.path, lore) {
            let lore = lore.clone();
            write(path, &Kept { is_taken, lore });
        }
        self.is_due = false;
    }

    pub fn remove(&mut self) {
        self.wait();
        self.is_due = false;
        if let Some(path) = &self.path {
            let _ = std::fs::remove_file(path);
            let _ = path.parent().map(std::fs::remove_dir);
        }
    }
}
