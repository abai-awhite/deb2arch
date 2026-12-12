#!/usr/bin/env bash
set -euo pipefail

BIN=${1:?usage: deb-package.sh <binary> <version> <deb-arch> [outdir]}
VERSION=${2:?version}
DEB_ARCH=${3:?deb arch}
OUT=${4:-dist}
mkdir -p "$OUT"
OUT=$(cd "$OUT" && pwd)

ROOT=$(mktemp -d)
trap 'rm -rf "$ROOT"' EXIT

install -Dm755 "$BIN" "$ROOT/usr/bin/deb2arch"
install -Dm644 LICENSE "$ROOT/usr/share/doc/deb2arch/copyright"
install -Dm644 README.md "$ROOT/usr/share/doc/deb2arch/README.md"

INSTALLED_SIZE=$(du -sk "$ROOT/usr" | cut -f1)
mkdir -p "$ROOT/DEBIAN"

cat > "$ROOT/DEBIAN/control" <<EOF
Package: deb2arch
Version: $VERSION
Section: utils
Priority: optional
Architecture: $DEB_ARCH
Maintainer: abai-awhite <abai-awhite@users.noreply.github.com>
Installed-Size: $INSTALLED_SIZE
Depends: libc6 (>= 2.35), liblzma5, libbz2-1.0, libgcc-s1
Homepage: https://github.com/abai-awhite/deb2arch
Description: Convert Debian .deb packages to Arch Linux pacman packages
 deb2arch converts Debian .deb packages into Arch Linux pacman packages.
 .
 It parses Debian control metadata, maps common dependency names, and builds
 a package with makepkg.
EOF

(
  cd "$ROOT"
  find usr -type f -print0 | sort -z | xargs -0 md5sum > DEBIAN/md5sums
)

printf '2.0\n' > "$ROOT/debian-binary"
(
  cd "$ROOT/DEBIAN"
  tar -czf "$ROOT/control.tar.gz" --owner=0 --group=0 --numeric-owner .
)
(
  cd "$ROOT"
  tar -cJf "$ROOT/data.tar.xz" --owner=0 --group=0 --numeric-owner usr
)

mkdir -p "$OUT"
(
  cd "$ROOT"
  ar rcs "$OUT/deb2arch_${VERSION}_${DEB_ARCH}.deb" \
    debian-binary control.tar.gz data.tar.xz
)

echo "$OUT/deb2arch_${VERSION}_${DEB_ARCH}.deb"
