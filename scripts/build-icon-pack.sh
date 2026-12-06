#!/usr/bin/env bash
# Builds uQ's own icon packs (art/) into OUT_DIR/uq-icons-VERSION.tar: the uQ-Ring, uQ-Island
# and uQ-Line icon themes, each in every uQ theme's colours, for /usr/share/icons.
#
#   scripts/build-icon-pack.sh VERSION [OUT_DIR]
#
# Needs python3 only.
set -euo pipefail

version=${1:?usage: build-icon-pack.sh VERSION [OUT_DIR]}
out=${2:-dist}
here=$(cd "$(dirname "$0")/.." && pwd)
name=uq-icons-$version
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
mkdir -p "$stage/$name" "$out"

(cd "$here/art" && python3 -m uq_art.build_icons "$stage/$name") >/dev/null
cat >"$stage/$name/COPYING" <<'TXT'
uQ's icon packs (uQ-Ring, uQ-Island, uQ-Line) are dedicated to the public domain under CC0 1.0
(https://creativecommons.org/publicdomain/zero/1.0/). They are drawn in code by art/ in
https://github.com/asafelobotomy/uq.
TXT
tar --sort=name --owner=0 --group=0 --numeric-owner --mtime=@0 -C "$stage" -cf "$out/$name.tar" "$name"
sha256sum "$out/$name.tar" | tee "$out/$name.tar.sha256"
