#!/usr/bin/env bash
set -euo pipefail

BIN=${1:?usage: arch-package.sh <binary> <version> <arch> [outdir]}
VERSION=${2:?version}
ARCH=${3:?arch}
OUT=${4:-dist}
mkdir -p "$OUT"
OUT=$(cd "$OUT" && pwd)

PKGNAME=deb2arch
PKGVER="${VERSION}-1"
ROOT=$(mktemp -d)
trap 'rm -rf "$ROOT"' EXIT

install -Dm755 "$BIN" "$ROOT/usr/bin/deb2arch"
install -Dm644 LICENSE "$ROOT/usr/share/licenses/deb2arch/LICENSE"
install -Dm644 README.md "$ROOT/usr/share/doc/deb2arch/README.md"

SIZE=$(du -sb "$ROOT/usr" | cut -f1)
BUILDDATE=${SOURCE_DATE_EPOCH:-$(date +%s)}

cat > "$ROOT/.PKGINFO" <<EOF
pkgname = $PKGNAME
pkgbase = $PKGNAME
xdata = pkgtype=pkg
pkgver = $PKGVER
pkgdesc = Convert Debian .deb packages to Arch Linux pacman packages
url = https://github.com/abai-awhite/deb2arch
builddate = $BUILDDATE
packager = abai-awhite <abai-awhite@users.noreply.github.com>
size = $SIZE
arch = $ARCH
license = MIT
depend = glibc
depend = bzip2
depend = xz
depend = gcc-libs
EOF

# Match makepkg's .MTREE generation.
(
  cd "$ROOT"
  find . -mindepth 1 ! -name .MTREE -print0 |
    LANG=C bsdtar -cnf - --format=mtree --no-recursion \
      --options='!all,use-set,type,uid,gid,mode,time,size,sha256,link' \
      --null --files-from - |
    sed -E 's/uid=[0-9]+/uid=0/g; s/gid=[0-9]+/gid=0/g' |
    gzip -c -f -n > .MTREE
)

(
  cd "$ROOT"
  find . -mindepth 1 -printf '%P\0' |
    sort -z |
    tar --no-recursion --null -T - --owner=0 --group=0 --numeric-owner -cf - |
    zstd -T0 -q -f -o "$OUT/$PKGNAME-$PKGVER-$ARCH.pkg.tar.zst"
)

echo "$OUT/$PKGNAME-$PKGVER-$ARCH.pkg.tar.zst"
