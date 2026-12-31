use super::Trouble;
use super::disk::{make_folder, trouble, write_whole};
use super::form::slug;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

const LARGEST: u64 = 50_000_000;
const FOLDER: &str = "pictures";

pub fn picture(folder: &Path, name: &str) -> Option<PathBuf> {
    let is_plain = !name.is_empty() && !name.starts_with('.') && !name.contains(['/', '\\', '\0']);
    is_plain.then(|| folder.join(FOLDER).join(name))
}

pub fn keep_picture(folder: &Path, from: &Path) -> Result<String, Trouble> {
    let is_file = std::fs::metadata(from).map_err(trouble(from))?.is_file();
    if !is_file {
        let error = std::io::Error::other("not a file");
        return Err(Trouble::Disk(from.to_owned(), error));
    }
    let mut bytes = Vec::new();
    let file = File::open(from).map_err(trouble(from))?;
    file.take(LARGEST + 1)
        .read_to_end(&mut bytes)
        .map_err(trouble(from))?;
    if bytes.len() as u64 > LARGEST {
        return Err(Trouble::TooLarge(from.to_owned()));
    }
    let own = folder.join(FOLDER);
    make_folder(&own)?;
    let part = |part: Option<&std::ffi::OsStr>| slug(&part.unwrap_or_default().to_string_lossy());
    let (stem, ending) = (part(from.file_stem()), part(from.extension()));
    let stem = if stem.is_empty() {
        "picture".into()
    } else {
        stem
    };
    let mut name = format!("{stem}.{ending}");
    let mut count = 2;
    while let Ok(known) = std::fs::read(own.join(&name)) {
        if known == bytes {
            return Ok(name);
        }
        name = format!("{stem}-{count}.{ending}");
        count += 1;
    }
    write_whole(&own.join(&name), &bytes)?;
    Ok(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_is_copied_once_and_never_over_another_one() {
        let home = tempfile::tempdir().unwrap();
        let (project, other) = (home.path().join("Book"), home.path().join("My Face.PNG"));
        std::fs::write(&other, "one").unwrap();
        let first = keep_picture(&project, &other).unwrap();
        assert_eq!(first, "my-face.png");
        assert_eq!(keep_picture(&project, &other).unwrap(), first);
        std::fs::write(&other, "two").unwrap();
        assert_eq!(keep_picture(&project, &other).unwrap(), "my-face-2.png");
        let kept = std::fs::read(picture(&project, &first).unwrap()).unwrap();
        assert_eq!(kept, b"one");
        assert!(keep_picture(&project, home.path()).is_err());
        assert!(keep_picture(&project, Path::new("/nowhere.png")).is_err());
    }

    #[test]
    fn a_name_never_leads_out_of_the_folder() {
        let project = Path::new("/book");
        for name in ["../a.png", "/etc/passwd", "..", "", ".hidden", "a\\b"] {
            assert!(picture(project, name).is_none(), "{name}");
        }
        assert!(picture(project, "a.png").is_some());
    }
}
