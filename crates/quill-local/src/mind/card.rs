use super::Mind;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const CARDS: &str = "/sys/class/drm";
const NVIDIA: &str = "0x10de";
const INTEL: &str = "0x8086";
const BUILT_IN: &str = "0000:00:02.0";
const DESKTOP: u32 = 1_000;

impl Mind {
    pub fn fits(self, card: u32) -> bool {
        self.entry().on_card + DESKTOP <= card
    }
}

fn read(device: &Path, name: &str) -> Option<String> {
    let text = fs::read_to_string(device.join(name)).ok()?;
    Some(text.trim().to_owned())
}

fn devices(cards: &Path) -> Vec<PathBuf> {
    let cards = fs::read_dir(cards).into_iter().flatten().flatten();
    let is_card = |name: &str| {
        let number = name.strip_prefix("card");
        number.is_some_and(|number| number.parse::<u32>().is_ok())
    };
    let cards = cards.filter(|card| is_card(&card.file_name().to_string_lossy()));
    let devices = cards.filter_map(|card| fs::canonicalize(card.path().join("device")).ok());
    let devices = devices.filter(|device| device.join("vendor").exists());
    devices.collect()
}

fn megabytes(device: &Path, nvidia: impl Fn() -> Option<u32>) -> Option<u32> {
    if let Some(bytes) = read(device, "mem_info_vram_total") {
        return u32::try_from(bytes.parse::<u64>().ok()? / 1_000_000).ok();
    }
    match read(device, "vendor")?.as_str() {
        NVIDIA => nvidia(),
        INTEL if device.ends_with(BUILT_IN) => Some(0),
        _ => None,
    }
}

fn largest(listed: &str) -> Option<u32> {
    let sizes = listed.lines().filter_map(|line| line.trim().parse().ok());
    let mebibytes: u64 = sizes.max()?;
    u32::try_from(mebibytes * 1_048_576 / 1_000_000).ok()
}

fn ask_nvidia() -> Option<u32> {
    let mut program = Command::new("nvidia-smi");
    program.args(["--query-gpu=memory.total", "--format=csv,noheader,nounits"]);
    program.stdin(Stdio::null()).stderr(Stdio::null());
    let told = program.output().ok().filter(|told| told.status.success())?;
    largest(&String::from_utf8_lossy(&told.stdout))
}

fn known(cards: &Path, nvidia: impl Fn() -> Option<u32>) -> Option<u32> {
    let devices = devices(cards);
    if devices.is_empty() {
        return Some(0);
    }
    let sizes = devices.iter().map(|device| megabytes(device, &nvidia));
    let sizes: Option<Vec<u32>> = sizes.collect();
    sizes?.into_iter().max()
}

pub fn card() -> Option<u32> {
    known(Path::new(CARDS), ask_nvidia)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    #[test]
    fn a_model_fits_beside_the_desktop() {
        assert!(Mind::Bolt.fits(4_000) && !Mind::Bolt.fits(2_500));
        assert!(Mind::ALL.into_iter().all(|mind| mind.fits(12_878)));
        assert!(!Mind::Gemma12b.fits(8_589) && Mind::GemmaE4b.fits(8_589));
        assert!(Mind::ALL.into_iter().all(|mind| !mind.fits(0)));
    }

    #[test]
    fn the_largest_card_counts() {
        let sizes = |cards: &[(&str, &[(&str, &str)])], nvidia| {
            let folder = tempfile::tempdir().unwrap();
            let drm = folder.path().join("drm");
            fs::create_dir(&drm).unwrap();
            fs::create_dir(drm.join("card0-DP-1")).unwrap();
            for (number, (bus, files)) in cards.iter().enumerate() {
                let device = folder.path().join(bus);
                fs::create_dir(&device).unwrap();
                for (name, words) in *files {
                    fs::write(device.join(name), format!("{words}\n")).unwrap();
                }
                let card = drm.join(format!("card{number}"));
                fs::create_dir(&card).unwrap();
                symlink(&device, card.join("device")).unwrap();
            }
            known(&drm, || nvidia)
        };
        let amd: [(&str, &str); 2] = [("vendor", "0x1002"), ("mem_info_vram_total", "17163091968")];
        let small = [("vendor", "0x1002"), ("mem_info_vram_total", "536870912")];
        let nvidia = [("vendor", NVIDIA)];
        let intel = [("vendor", INTEL)];
        assert_eq!(sizes(&[], None), Some(0));
        assert_eq!(sizes(&[(BUILT_IN, &intel)], None), Some(0));
        assert_eq!(sizes(&[("0000:03:00.0", &intel)], None), None);
        assert_eq!(sizes(&[("0000:03:00.0", &amd)], None), Some(17_163));
        let both: [(&str, &[(&str, &str)]); 2] = [("a", &small), ("b", &nvidia)];
        assert_eq!(sizes(&both, Some(12_878)), Some(12_878));
        let laptop: [(&str, &[(&str, &str)]); 2] = [(BUILT_IN, &intel), ("b", &nvidia)];
        assert_eq!(sizes(&laptop, None), None);
        assert_eq!(sizes(&[("a", &small), ("b", &intel)], None), None);
        assert_eq!(sizes(&[("a", &[]), ("b", &amd)], None), Some(17_163));
        assert_eq!(sizes(&laptop, Some(8_589)), Some(8_589));
        assert_eq!(largest("8192\n12282\n"), Some(12_878));
        assert_eq!(largest("[N/A]\n"), None);
    }
}
