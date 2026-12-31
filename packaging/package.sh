#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
version=$(sed -n 's/^pkgver=//p' packaging/PKGBUILD)
build=$PWD/target/package
mkdir -p "$build"
install -m 644 packaging/PKGBUILD "$build"
git ls-files -z --cached --others --exclude-standard --deduplicate |
    while IFS= read -r -d '' file; do
        [ ! -e "$file" ] || printf '%s\0' "$file"
    done |
    tar --create --gzip --null --files-from=- --transform="s|^|zestquill-$version/|" --file="$build/zestquill-$version.tar.gz"
cd "$build"
BUILDDIR=$build SRCDEST=$build PKGDEST=$build makepkg --force --syncdeps "$@"
