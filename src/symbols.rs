use iced::widget::svg::Handle;
use std::collections::HashMap;
use std::sync::LazyLock;

macro_rules! symbols {
    ($($name:literal),* $(,)?) => {
        &[$(($name, include_bytes!(concat!("../assets/symbols/", $name, ".svg")))),*]
    };
}

const SYMBOLS: &[(&str, &[u8])] = symbols![
    "app-window",
    "arrow-down",
    "arrow-left-right",
    "arrow-up",
    "asterisk",
    "bold",
    "book-down",
    "book-open",
    "book-up",
    "check",
    "chevron-down",
    "chevron-left",
    "chevron-right",
    "chevron-up",
    "circle",
    "circle-check",
    "circle-half",
    "columns-2",
    "copy",
    "corner-down-right",
    "download",
    "ellipsis",
    "eraser",
    "file-archive",
    "file-plus",
    "file-text",
    "flag",
    "folder",
    "folder-open",
    "git-branch",
    "globe",
    "grip-vertical",
    "indent",
    "info",
    "italic",
    "join",
    "library",
    "lightbulb",
    "link",
    "list-checks",
    "lock",
    "maximize",
    "message",
    "message-circle-question-mark",
    "minus",
    "notebook",
    "notebook-pen",
    "outdent",
    "panel-left",
    "panel-right",
    "pencil",
    "pin",
    "plus",
    "redo-2",
    "rotate-cw",
    "rows-2",
    "search",
    "settings",
    "spell-check",
    "split",
    "square",
    "square-pen",
    "trash-2",
    "type",
    "undo-2",
    "user",
    "users",
    "x",
];

static HANDLES: LazyLock<HashMap<&str, Handle>> = LazyLock::new(|| {
    let symbols = SYMBOLS.iter();
    symbols
        .map(|(name, bytes)| (*name, Handle::from_memory(*bytes)))
        .collect()
});

static MARK: LazyLock<Handle> =
    LazyLock::new(|| Handle::from_memory(include_bytes!("../images/zestquill-mark.svg")));
static LOGO: LazyLock<Handle> =
    LazyLock::new(|| Handle::from_memory(include_bytes!("../images/zestquill-logo.svg")));

pub fn mark() -> Handle {
    MARK.clone()
}

pub fn logo() -> Handle {
    LOGO.clone()
}

pub fn find(name: &str) -> Option<Handle> {
    let found = HANDLES.get(name).cloned();
    let is_known = name.is_empty() || found.is_some();
    debug_assert!(is_known, "there is no symbol {name}");
    found
}
