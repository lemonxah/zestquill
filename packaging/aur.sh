#!/bin/bash
set -euo pipefail

AUR="${ZESTQUILL_AUR:-ssh://aur@aur.archlinux.org/zestquill.git}"
REPO="lemonxah/zestquill"

fail() {
    echo "$1" >&2
    exit 1
}

main() {
    local push=1 build='' arg version archive sum
    for arg in "$@"; do
        case "$arg" in
            --no-push) push='' ;;
            --build) build=1 ;;
            *) fail "usage: just aur [--build] [--no-push]" ;;
        esac
    done
    cd "$(dirname "$0")/.."
    version=$(grep '^version' Cargo.toml | head -1 | sed 's/.*"\(.*\)".*/\1/')
    gh release view "v$version" --repo "$REPO" >/dev/null 2>&1 || fail "v$version is not published on GitHub yet"
    WORK=$(mktemp -d)
    trap 'rm -rf "$WORK"' EXIT
    git clone --quiet "$AUR" "$WORK/aur" 2>/dev/null || fail "cannot read $AUR"
    cp packaging/PKGBUILD "$WORK/aur/PKGBUILD"
    archive="$WORK/aur/zestquill-$version.tar.gz"
    curl -fsSL --retry 5 -o "$archive" "https://github.com/$REPO/archive/refs/tags/v$version.tar.gz"
    sum=$(sha256sum "$archive" | cut -d' ' -f1)
    cd "$WORK/aur"
    sed -i "s/^sha256sums=.*/sha256sums=('$sum')/" PKGBUILD
    grep -qx "pkgver=$version" PKGBUILD || fail "the PKGBUILD is not at $version"
    makepkg --verifysource --nodeps
    [ -z "$build" ] || makepkg --force --noconfirm
    makepkg --printsrcinfo > .SRCINFO
    git add PKGBUILD .SRCINFO
    if git diff --cached --quiet; then
        echo "The AUR already has $version"
        exit 0
    fi
    git --no-pager diff --cached --stat
    if [ -z "$push" ]; then
        cat .SRCINFO
        echo "Nothing was pushed."
        exit 0
    fi
    git -c user.name=lemonxah -c user.email=lemonxah@users.noreply.github.com -c commit.gpgsign=false \
        commit --quiet --message "Update to $version"
    git push --quiet origin HEAD:master
    echo "The AUR now has $version: https://aur.archlinux.org/packages/zestquill"
}

main "$@"; exit
