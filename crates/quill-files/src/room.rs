use rustix::fs::statvfs;
use std::path::Path;

const SPARE: u64 = 2_000_000_000;
const GIGABYTE: f64 = 1e9;

pub fn free(folder: &Path) -> Option<u64> {
    let known = folder.ancestors().find(|folder| folder.exists())?;
    let room = statvfs(known).ok()?;
    Some(room.f_bavail * room.f_frsize)
}

pub fn too_little(missing: u64, free: u64) -> Option<String> {
    let needed = missing + SPARE;
    let words = |bytes: u64| format!("{:.1} GB", bytes as f64 / GIGABYTE);
    (free < needed).then(|| {
        let (needed, free) = (words(needed), words(free));
        format!("needs {needed} of free space, only {free} are there")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn free_space_is_asked_for_before_a_start() {
        let folder = tempfile::tempdir().unwrap();
        let here = free(folder.path()).unwrap();
        let below = free(&folder.path().join("a/b")).unwrap();
        assert!(here > 0 && here.abs_diff(below) < 1_000_000_000);
        assert_eq!(too_little(4_000_000_000, 6_000_000_000), None);
        let told = "needs 6.0 GB of free space, only 5.9 GB are there";
        let short = too_little(4_000_000_000, 5_900_000_000);
        assert_eq!(short.as_deref(), Some(told));
        assert_eq!(too_little(0, 2_000_000_000), None);
    }
}
