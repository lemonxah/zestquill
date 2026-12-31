use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;

const HELP: &str = "Book editor

Usage: zestquill [BOOK.quill]

Without a book the list of books comes.

  -h, --help     Show this text
  -V, --version  Show the version
";

enum Wish {
    Open(Option<PathBuf>),
    Print(String),
    Fail(String),
}

fn wish(arguments: impl Iterator<Item = OsString>) -> Wish {
    let mut path = None;
    let mut has_options = true;
    for argument in arguments {
        let text = argument.to_string_lossy();
        match &*text {
            "--help" | "-h" if has_options => return Wish::Print(HELP.into()),
            "--version" | "-V" if has_options => {
                return Wish::Print(format!("zestquill {}\n", zestquill::VERSION));
            }
            "--" if has_options => has_options = false,
            option if has_options && option.starts_with('-') => {
                return Wish::Fail(format!("There is no option {option}."));
            }
            _ if path.is_some() => return Wish::Fail("Only one book can be opened.".into()),
            _ => path = Some(PathBuf::from(argument)),
        }
    }
    Wish::Open(path)
}

fn has_desktop() -> bool {
    ["WAYLAND_DISPLAY", "WAYLAND_SOCKET", "DISPLAY"]
        .iter()
        .any(|name| std::env::var_os(name).is_some_and(|value| !value.is_empty()))
}

fn main() -> ExitCode {
    match wish(std::env::args_os().skip(1)) {
        Wish::Print(text) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Wish::Fail(text) => {
            eprintln!("zestquill: {text}\nRun zestquill --help for the options.");
            ExitCode::from(2)
        }
        Wish::Open(_) if !has_desktop() => {
            eprintln!("zestquill: There is no desktop session to open a window in.");
            ExitCode::FAILURE
        }
        Wish::Open(path) => match zestquill::run(path) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("zestquill: {error}");
                ExitCode::FAILURE
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(words: &[&str]) -> Wish {
        wish(words.iter().map(OsString::from))
    }

    #[test]
    fn a_book_and_the_options_are_understood() {
        assert!(matches!(of(&[]), Wish::Open(None)));
        assert!(matches!(of(&["a b.quill"]), Wish::Open(Some(path)) if path == *"a b.quill"));
        assert!(matches!(of(&["--", "-a.quill"]), Wish::Open(Some(path)) if path == *"-a.quill"));
        assert!(matches!(of(&["--version"]), Wish::Print(text) if text.starts_with("zestquill ")));
        assert!(matches!(of(&["--wrong"]), Wish::Fail(_)));
        assert!(matches!(of(&["a", "b"]), Wish::Fail(_)));
    }
}
