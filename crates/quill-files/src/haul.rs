use super::{Broken, Fetch, Model, Store, percent};
use std::sync::Arc;

pub type Ring = Arc<dyn Fn() + Send + Sync>;

pub struct Haul {
    store: Store,
    ring: Ring,
    broken: Broken,
    whole: u64,
    done: u64,
    size: u64,
    left: Vec<&'static Model>,
    begun: u64,
    fetch: Fetch,
}

fn begin(file: &'static Model, store: &Store, broken: Broken, ring: &Ring) -> Fetch {
    let ring = ring.clone();
    Fetch::start(file, store.clone(), broken, move || ring())
}

fn begun(files: &[&Model], store: &Store) -> u64 {
    files.iter().map(|file| store.kept(file)).sum()
}

impl Haul {
    pub fn start(
        files: impl IntoIterator<Item = &'static Model>,
        store: Store,
        broken: Broken,
        ring: Ring,
    ) -> Option<Self> {
        let files: Vec<_> = files.into_iter().collect();
        let size = |files: &[&Model]| files.iter().map(|file| file.size).sum();
        let whole = size(&files);
        let (done, mut left): (Vec<_>, Vec<_>) =
            files.into_iter().partition(|file| store.has(file));
        left.reverse();
        let first = left.pop()?;
        Some(Self {
            fetch: begin(first, &store, broken, &ring),
            whole,
            done: size(&done),
            size: first.size,
            begun: begun(&left, &store),
            left,
            store,
            ring,
            broken,
        })
    }

    pub fn percent(&self) -> u8 {
        percent(self.done + self.fetch.got() + self.begun, self.whole)
    }

    pub fn follow(&mut self) -> Option<Result<(), String>> {
        if let Err(problem) = self.fetch.ended()? {
            return Some(Err(problem));
        }
        self.done += self.size;
        let Some(next) = self.left.pop() else {
            return Some(Ok(()));
        };
        self.size = next.size;
        self.begun = begun(&self.left, &self.store);
        self.fetch = begin(next, &self.store, self.broken, &self.ring);
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::Duration;

    static FILES: [Model; 3] = [
        Model {
            address: "https://127.0.0.1:1/a",
            file: "a",
            size: 200,
            sum: "",
        },
        Model {
            address: "https://127.0.0.1:1/b",
            file: "b",
            size: 300,
            sum: "",
        },
        Model {
            address: "https://127.0.0.1:1/c",
            file: "c",
            size: 500,
            sum: "",
        },
    ];

    #[test]
    fn what_is_there_already_counts_from_the_start() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::new(folder.path().to_owned());
        fs::write(store.path(&FILES[1]), [0; 300]).unwrap();
        fs::write(store.part(&FILES[2]), [0; 250]).unwrap();
        let start = || Haul::start(&FILES, store.clone(), Broken::Kept, Arc::new(|| ()));
        let mut haul = start().unwrap();
        assert_eq!(haul.percent(), 55);
        let ended = loop {
            if let Some(ended) = haul.follow() {
                break ended;
            }
            std::thread::sleep(Duration::from_millis(5));
        };
        assert!(ended.is_err() && haul.percent() == 55);
        fs::write(store.path(&FILES[0]), [0; 200]).unwrap();
        fs::write(store.path(&FILES[2]), [0; 500]).unwrap();
        assert!(start().is_none());
    }
}
