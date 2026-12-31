#!/bin/bash
set -euo pipefail

REPO="lemonxah/zestquill"
AUR="${ZESTQUILL_AUR:-ssh://aur@aur.archlinux.org/zestquill.git}"

usage() {
    echo "usage: just release [VERSION] [--dry-run]" >&2
    exit 1
}

fail() {
    echo "$1" >&2
    exit 1
}

tagged() {
    git rev-parse --quiet --verify "refs/tags/v$1" >/dev/null
}

main() {
    local version='' dry='' arg tag last notes
    for arg in "$@"; do
        case "$arg" in
            --dry-run) dry=1 ;;
            *) [[ "$arg" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ && -z "$version" ]] || usage; version="$arg" ;;
        esac
    done
    cd "$(dirname "$0")/.."
    git fetch --quiet --tags origin
    if [ -z "$version" ]; then
        version=$(grep '^version' Cargo.toml | head -1 | sed 's/.*"\(.*\)".*/\1/')
        while tagged "$version"; do
            version="${version%.*}.$((${version##*.} + 1))"
        done
    elif tagged "$version"; then
        fail "$version is already released"
    fi
    tag="v$version"
    echo "Next release: $tag"
    [ -z "$dry" ] || exit 0

    [ "$(git branch --show-current)" = main ] || fail "switch to main first"
    [ -z "$(git status --porcelain)" ] || fail "commit or stash your changes first"
    git merge-base --is-ancestor origin/main HEAD || fail "GitHub has newer commits, run git pull --rebase first"
    command -v makepkg >/dev/null || fail "makepkg is needed to update the AUR"
    gh auth status >/dev/null 2>&1 || fail "log in with gh auth login first"
    GIT_SSH_COMMAND="ssh -o BatchMode=yes" git ls-remote "$AUR" >/dev/null 2>&1 || fail "cannot log in to the AUR over SSH"

    cargo fmt --all --check
    cargo clippy --workspace --all-targets --locked --quiet -- -D warnings
    cargo test --workspace --locked --quiet

    last=$(git describe --tags --abbrev=0 2>/dev/null || true)
    if [ -n "$last" ]; then
        notes=$(git log --no-merges --reverse --format='- %s' "$last..HEAD")
    else
        notes="First release"
    fi
    packaging/set-version.sh "$version"
    git diff --quiet || git commit --quiet --all --message "Release $version"
    git tag --annotate "$tag" --message "zestquill $version"
    if ! git push --quiet --atomic origin main "refs/tags/$tag"; then
        git tag --delete "$tag" >/dev/null
        fail "$tag is not pushed and nothing is released"
    fi
    gh release create "$tag" --repo "$REPO" --verify-tag --title "zestquill $version" --notes "$notes" \
        || fail "$tag is pushed, but there is no release on GitHub. Run: gh release create $tag, then just aur"
    packaging/aur.sh || fail "$tag is released on GitHub, but not in the AUR. Run just aur"
}

main "$@"; exit
