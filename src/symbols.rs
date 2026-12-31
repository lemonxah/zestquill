use iced::widget::svg::Handle;
use std::collections::HashMap;
use std::sync::LazyLock;

macro_rules! symbols {
    ($($name:literal),* $(,)?) => {
        &[$(($name, include_bytes!(concat!("../assets/symbols/", $name, ".svg")))),*]
    };
}

const SYMBOLS: &[(&str, &[u8])] = symbols![
    "arrow-down",
    "arrow-left",
    "arrow-right",
    "arrow-up",
    "asterisk",
    "bold",
    "book-open",
    "calendar",
    "check",
    "chevron-down",
    "chevron-left",
    "chevron-right",
    "chevron-up",
    "circle",
    "circle-alert",
    "circle-check",
    "circle-half",
    "copy",
    "ellipsis",
    "file-archive",
    "file-plus",
    "file-text",
    "flag",
    "folder",
    "folder-open",
    "git-branch",
    "globe",
    "history",
    "indent",
    "info",
    "italic",
    "join",
    "library",
    "lightbulb",
    "link",
    "maximize",
    "minus",
    "notebook",
    "outdent",
    "panel-left",
    "panel-right",
    "pencil",
    "plus",
    "redo-2",
    "search",
    "settings",
    "split",
    "trash-2",
    "triangle-alert",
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

pub fn find(name: &str) -> Option<Handle> {
    HANDLES.get(name).cloned()
}
