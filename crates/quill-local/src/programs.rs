use std::path::PathBuf;

const FOLDERS: [&str; 2] = [".local/bin", ".grok/bin"];

pub fn folders() -> Vec<PathBuf> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let own = home
        .into_iter()
        .flat_map(|home| FOLDERS.map(|folder| home.join(folder)));
    let folders = std::env::split_paths(&path).chain(own);
    folders.filter(|folder| folder.is_absolute()).collect()
}

pub fn found(program: &str, folders: &[PathBuf]) -> Option<PathBuf> {
    let mut files = folders.iter().map(|folder| folder.join(program));
    files.find(|file| file.is_file())
}
