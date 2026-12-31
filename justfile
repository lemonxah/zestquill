version := `grep '^version' Cargo.toml | head -1 | sed 's/.*"\(.*\)"/\1/'`

[doc("List the recipes")]
default:
    @just --list

[doc("Show the current version")]
current:
    @echo "{{version}}"

[doc("Build and run: just run [BOOK.quill]")]
run *args:
    cargo run --release --locked -- {{args}}

[doc("Build the release program")]
build:
    cargo build --release --locked

[doc("Check the format and the lints")]
check:
    cargo fmt --all --check
    cargo clippy --workspace --all-targets --locked -- -D warnings

[doc("Run all tests")]
test:
    cargo test --workspace --locked

[doc("Build the Arch package from the files in this folder into target/package")]
package:
    packaging/package.sh

[doc("Build the Arch package and install it with pacman")]
install:
    packaging/package.sh --install

[doc("Remove the installed Arch package, books and settings are kept")]
uninstall:
    sudo pacman -R zestquill

[doc("Test, tag and publish a version on GitHub and in the AUR: just release [VERSION] [--dry-run]")]
release *args:
    @packaging/release.sh {{args}}

[doc("Push the released version to the AUR, which just release already does: just aur [--build] [--no-push]")]
aur *args:
    @packaging/aur.sh {{args}}
