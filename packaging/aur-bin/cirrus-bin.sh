#!/bin/bash
# The -bin package of a release, for a CirrusUX build (the same work as
# .github/workflows/aur-bin.yml). Run as root in an Arch step of a release pipeline, after the
# step that wrote the AUR files:
#
#   bash deps/uq/packaging/aur-bin/cirrus-bin.sh PACKAGE TAG [extra pacman packages...]
#
# It builds PACKAGE from aur/PACKAGE/PKGBUILD (or, if that isn't there, from the AUR's own),
# puts the built package in dist/ and its checksum in dist/SHA256SUMS, so the release offers
# it, and writes PACKAGE-bin's PKGBUILD and .SRCINFO to aur-bin/. The -bin is built once from
# the same file the release will offer and its contents compared with the package's.
# A pre-release tag (v1.2.3-rc.1) builds nothing.
set -euo pipefail

package=${1:?usage: cirrus-bin.sh PACKAGE TAG [packages...]} tag=${2:?no tag}
shift 2
repo=${GITHUB_REPOSITORY:?set GITHUB_REPOSITORY to owner/name, where the release is}
here=$(cd "$(dirname "$0")" && pwd)
work=$PWD

case $tag in *-*) echo "$tag is a pre-release: no -bin package"; exit 0 ;; esac
[[ "$package" =~ ^[a-z0-9][a-z0-9@._+-]*$ ]] || { echo "bad package '$package'" >&2; exit 1; }
[[ "$tag" =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "tag must be a stable vX.Y.Z (got '$tag')" >&2; exit 1; }

pacman -Syu --noconfirm --needed base-devel git "$@"
id -u builder >/dev/null 2>&1 || useradd -m builder
sed -i -E 's/^(OPTIONS=\(.*[ (])debug\b/\1!debug/' /etc/makepkg.conf
grep -q '^MAKEFLAGS=' /etc/makepkg.conf || echo "MAKEFLAGS=-j$(nproc)" >>/etc/makepkg.conf

src=/home/builder/src
rm -rf "$src" /home/builder/bin
mkdir -p "$src"
if [ -f "aur/$package/PKGBUILD" ]; then
    cp -r "aur/$package/." "$src/"
elif [ -f aur/PKGBUILD ]; then
    cp -r aur/. "$src/"
else
    git clone --depth 1 "https://aur.archlinux.org/$package.git" "$src"
fi
rm -rf "$src/.git"
rm -f "$src"/*.pkg.tar.*
chown -R builder:builder /home/builder
ver=$(sed -n 's/^pkgver=//p' "$src/PKGBUILD")
[ "v$ver" = "$tag" ] || { echo "the PKGBUILD is $package $ver, not $tag" >&2; exit 1; }

# The package's dependencies from Arch's repositories; AUR-only ones (uq itself) aren't needed to build.
deps=$(su builder -c "cd '$src' && makepkg --printsrcinfo" | sed -n 's/^\t\(depends\|makedepends\) = //p' | sort -u)
found=()
for d in $deps; do
    if p=$(pacman -Sddp --print-format %n -- "$d" 2>/dev/null); then found+=("$p"); else echo "not in Arch's repositories, left out: $d"; fi
done
[ ${#found[@]} -eq 0 ] || pacman -S --needed --noconfirm --asdeps "${found[@]}"
su builder -c "cd '$src' && makepkg --nodeps --noconfirm --nocheck"

mkdir -p "$work/dist"
cp "$src"/*.pkg.tar.zst "$work/dist/"
(
    cd "$work/dist"
    touch SHA256SUMS
    for f in *.pkg.tar.zst; do
        grep -v "  $f\$" SHA256SUMS >SHA256SUMS.new || true
        sha256sum "$f" >>SHA256SUMS.new
        mv SHA256SUMS.new SHA256SUMS
    done
)

out="/home/builder/bin/$package-bin"
built=("$src"/*.pkg.tar.zst)
su builder -c "bash '$here/mkbin.sh' '$out' 'https://github.com/$repo/releases/download/$tag' ${built[*]@Q}"
su builder -c "cd '$out' && makepkg --printsrcinfo >.SRCINFO"
cat "$out/PKGBUILD"

# The release isn't published until this build passes, so makepkg is handed the files it
# would download: it still checks them against the checksums in the -bin PKGBUILD.
cp "${built[@]}" "$out/"
chown -R builder:builder "$out"
su builder -c "cd '$out' && makepkg --nodeps --noconfirm"
list() { bsdtar -tvf "$1" | awk '$NF !~ /^\.[A-Z]/ {print $1, $3, $4, $5, $NF}' | sort; }
for f in "${built[@]}"; do
    name=$(bsdtar -xOf "$f" .PKGINFO | sed -n 's/^pkgname = //p')
    bin=$(ls "$out/$name-bin-"*.pkg.tar.zst)
    diff <(list "$f") <(list "$bin" | sed "s@usr/share/licenses/$name-bin@usr/share/licenses/$name@" | sort) ||
        { echo "$name-bin's files differ from $name's" >&2; exit 1; }
    echo "$name-bin: same files as $name"
done

rm -rf "$work/aur-bin"
mkdir -p "$work/aur-bin"
cp -r "$out" "$work/aur-bin/"
rm -f "$work"/aur-bin/*/*.pkg.tar.zst
rm -rf "$work"/aur-bin/*/src "$work"/aur-bin/*/pkg
echo "aur-bin/$package-bin is ready to push to the AUR"
