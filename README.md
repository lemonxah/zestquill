<p align="center"><img src="images/zestquill-logo.svg" width="420" alt="ZestQuill"></p>

# zestquill

Book editor for Linux. All chapters of a book stand in one long page. Characters, the world and the storyline have pages beside it. A book is a folder with text files that other programs can read.

## Install

- `just install` builds a pacman package from this folder and installs it.
- `just uninstall` removes it. Books and settings are kept.
- `just build` only builds the program: `target/release/zestquill`.

## Start

- `zestquill` shows the list of books.
- `zestquill BOOK.quill` opens a book. A folder of a book works too.
- Every book has its own window. A book that is open cannot be opened a second time.

## The window

- The bar on the left has the sections: Chapters, Idea and storyline, Characters, World. Below are the search, the books and the settings.
- The list beside it shows the entries of the section. A right click or the button with three dots opens the menu of an entry.
- The page in the middle is the whole book. Clicking a chapter goes to it.
- The card of a character or of a page of the world opens on the right. "In the text" lists the chapters in which the name stands.
- The edges of the list and of the card can be dragged.

Chapters are renamed, moved, split, joined and deleted in the menu of the chapter, or in the text: the title above a chapter can be edited there. A chapter that is "Not part of the book" stays in the list and does not count.

The storyline is a tree of points. A point is open, planned or written, and can be linked with a chapter. Ideas are single lines that can later become a point, a character or a page of the world.

## Keys

| Key | |
| --- | --- |
| Enter | New paragraph |
| Shift+Enter | New line in the same paragraph |
| Ctrl+Enter | Scene break |
| Ctrl+E, Ctrl+B | Italics, bold |
| Ctrl+I | Italics if text is selected, otherwise keep an idea |
| Ctrl+Z, Ctrl+Y | Undo, redo |
| Ctrl+A | Select the chapter, a second time the whole book |
| Ctrl+K | Find chapters, text, characters, pages, points and ideas |
| Ctrl+F | Find and replace in the text |
| F3, Shift+F3 | Next hit, the one before |
| Ctrl+Shift+N | New chapter at the end |
| Ctrl+N, Ctrl+O | New book, list of books |
| Ctrl+S | Save now |
| Ctrl++, Ctrl+-, Ctrl+0 | Size of the page |
| F9, F10, F11 | List, card, only the page |
| Escape | Close what is open |
| Ctrl+W, Ctrl+Q | Close the window |

## Files

| Place | |
| --- | --- |
| `~/Documents/zestquill/TITLE/` | A book. The folder for new books can be changed in the settings. |
| `~/.config/zestquill/settings.toml` | Settings |
| `~/.local/share/zestquill/books.json` | Books in other folders |

Folder of a book:

| File | |
| --- | --- |
| `TITLE.quill` | Project file: title, author, genre, order of the chapters |
| `chapters/` | One Markdown file for each chapter |
| `characters/`, `world/` | One file for each character and each page |
| `events/`, `lines/`, `notes/`, `chats/` | Further pages and the history of the text |
| `versions/` | Earlier versions as zip files |
| `versions/aside/` | Files that were replaced after another program had changed them |
| `cache/` | Can be deleted while the book is closed |

In a chapter `*word*` is italics, `**word**` is bold and `***` on its own line is a scene break. An empty line starts a new paragraph.

## Saving

- A change is written about one second after it, when the window loses the focus, and when it is closed.
- A file is written under another name first and then put in the place of the old one. If several files change together, the whole state is written before them, and an interrupted save is finished when the book is opened again.
- One version of every day is kept, and one before larger deletions, before replacing everywhere and before joining chapters. "Earlier versions of this book" in the list of books brings one back.
- If another program has changed a file, zestquill asks which version is kept. The other one goes to `versions/aside/`.
- "Pack into one file" in the menu of a book writes a zip file with everything that belongs to it.

## Look of the page

"Book" shows the text as in a printed book. "Manuscript" shows it as publishers ask for it: Courier, 12 pt, double spaced, margins of one inch, `#` for a scene break. This follows the [manuscript format of William Shunn](https://www.shunn.net/format/classic/).

## Limits

- No spell check, no pictures in the text, no comments and no export yet.
- The page is not divided into sheets of paper.
- A chapter file can have up to 16 MB, a book up to 12 000 files.
- Linux with Wayland or X11.

## Release

`just release [VERSION]` runs the checks and tests, sets the version, tags it, and publishes it on GitHub and in the AUR. Without a version it takes the next free one. `just release --dry-run` only shows the version.

## Licence

MIT, see `LICENSE`. The licences of the fonts and symbols are in `licences`.
