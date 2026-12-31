use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

#[derive(Debug)]
pub enum Fault {
    Stopped,
    File(PathBuf, std::io::Error),
    Cover(PathBuf),
    Layout(String),
}

#[derive(Clone, Debug, Default)]
pub struct Work(Arc<State>);

#[derive(Debug, Default)]
struct State {
    is_stopped: AtomicBool,
    part: AtomicU32,
}

impl std::fmt::Display for Fault {
    fn fmt(&self, form: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Stopped => form.write_str("The export was stopped."),
            Self::File(path, fault) => write!(form, "{}: {fault}", path.display()),
            Self::Cover(path) => write!(
                form,
                "{} is not a JPEG or PNG picture of at most 10000 x 10000 pixels and 50 MB.",
                path.display()
            ),
            Self::Layout(text) => write!(form, "The pages could not be made: {text}"),
        }
    }
}

impl std::error::Error for Fault {}

impl Fault {
    pub(crate) fn file(path: &Path) -> impl FnOnce(std::io::Error) -> Self {
        move |fault| Self::File(path.to_owned(), fault)
    }
}

impl Work {
    pub fn stop(&self) {
        self.0.is_stopped.store(true, Ordering::Relaxed);
    }

    pub fn is_stopped(&self) -> bool {
        self.0.is_stopped.load(Ordering::Relaxed)
    }

    pub fn part(&self) -> f32 {
        f32::from_bits(self.0.part.load(Ordering::Relaxed))
    }

    pub(crate) fn reach(&self, part: f32) -> Result<(), Fault> {
        let part = part.clamp(0.0, 1.0);
        self.0.part.fetch_max(part.to_bits(), Ordering::Relaxed);
        if self.is_stopped() {
            Err(Fault::Stopped)
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_part_only_grows_and_a_stop_is_told_at_the_next_step() {
        let work = Work::default();
        assert_eq!(work.part(), 0.0);
        assert!(work.reach(0.5).is_ok());
        assert!(work.reach(0.25).is_ok());
        assert_eq!(work.part(), 0.5);
        work.clone().stop();
        assert!(matches!(work.reach(9.0), Err(Fault::Stopped)));
        assert_eq!(work.part(), 1.0);
    }
}
