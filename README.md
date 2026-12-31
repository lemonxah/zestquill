<p align="center"><img src="images/zestquill-logo.svg" width="420" alt="ZestQuill"></p>

# zestquill

Book editor for Linux. A book is a folder with a project file (`TITLE.quill`), one file per chapter, and files for characters, places and notes.

The program is in development. There is no release yet.

## Install

- `just install` builds a pacman package from this folder and installs it.
- `just uninstall` removes it. Books and settings are kept.
- `just build` only builds the program: `target/release/zestquill`.

## Release

`just release [VERSION]` runs the checks and tests, sets the version, tags it, and publishes it on GitHub and in the AUR. Without a version it takes the next free one. `just release --dry-run` only shows the version.

## Licence

MIT, see `LICENSE`. The licences of the fonts and symbols are in `licences`.
