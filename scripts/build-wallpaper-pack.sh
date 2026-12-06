#!/usr/bin/env bash
# Builds uQ's wallpaper collection (the uq-wallpapers package's release asset) from
# packaging/uq-wallpapers/pictures.json: downloads each original, checks its checksum, sizes it
# for screens up to 4K, makes a preview, links it into its collections' folders, and writes
# collection.json (what Settings and uqctl read) and CREDITS.md.
#
#   scripts/build-wallpaper-pack.sh VERSION [OUT_DIR]
#
# uQ's own pictures (entries with "generate": a style of art/uq_art/wall_styles.py) are drawn,
# not downloaded: once per theme and variant under uq/<theme>-<variant>/, which the manifest
# names as uq/{theme}/ so they follow the theme.
#
# Needs curl, jq, ImageMagick 7 (`magick`) and python with numpy, pillow and cairosvg. Originals are kept in
# ${XDG_CACHE_HOME:-~/.cache}/uq-wallpapers, so a rebuild downloads only what changed. Every
# picture must be CC0: the manifest names its source page, which states the licence.
set -euo pipefail

version=${1:?usage: build-wallpaper-pack.sh VERSION [OUT_DIR]}
out=${2:-dist}
here=$(cd "$(dirname "$0")/.." && pwd)
manifest=$here/packaging/uq-wallpapers/pictures.json
cache=${XDG_CACHE_HOME:-$HOME/.cache}/uq-wallpapers
name=uq-wallpapers-$version
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
root=$stage/$name
mkdir -p "$cache" "$root/all" "$root/thumbs" "$out"

ua="uq-wallpapers-build/1.0 (https://github.com/asafelobotomy/uq)"
magick=$(command -v magick || true)
[ -n "$magick" ] || { echo "build-wallpaper-pack: needs ImageMagick 7 (magick)" >&2; exit 2; }

jq -e '.collections | length > 0' "$manifest" >/dev/null
bad=$(jq -r '.pictures[] | select(.license != "CC0 1.0") | .id' "$manifest")
[ -z "$bad" ] || { echo "build-wallpaper-pack: not CC0: $bad" >&2; exit 1; }

count=$(jq '.pictures | length' "$manifest")
for i in $(seq 0 $((count - 1))); do
    p=$(jq -c ".pictures[$i]" "$manifest")
    id=$(jq -r .id <<<"$p")
    if jq -e '.generate' <<<"$p" >/dev/null; then
        continue
    fi
    url=$(jq -r .url <<<"$p")
    orig=$cache/$id.orig
    if [ ! -s "$orig" ]; then
        for try in 1 2 3 4 5; do
            curl -fsSL -A "$ua" -o "$orig.part" "$url" && break
            sleep $((try * 20))
        done
        mv "$orig.part" "$orig"
    fi
    want=$(jq -r '.sha1 // empty' <<<"$p")
    if [ -n "$want" ] && [ "$(sha1sum "$orig" | cut -d' ' -f1)" != "$want" ]; then
        echo "build-wallpaper-pack: $id: checksum differs from the source's" >&2
        rm -f "$orig"
        exit 1
    fi
    want=$(jq -r '.sha256 // empty' <<<"$p")
    if [ -n "$want" ] && [ "$(sha256sum "$orig" | cut -d' ' -f1)" != "$want" ]; then
        echo "build-wallpaper-pack: $id: checksum differs from the manifest's" >&2
        rm -f "$orig"
        exit 1
    fi
    # An optional crop, as fractions of the picture: [left, top, right, bottom] to cut away.
    crop=()
    if jq -e '.trim' <<<"$p" >/dev/null; then
        read -r l t r b < <(jq -r '.trim | map(tostring) | join(" ")' <<<"$p")
        crop=(-gravity NorthWest -crop "$("$magick" identify -format "%[fx:round(w*(1-$l-$r))]x%[fx:round(h*(1-$t-$b))]+%[fx:round(w*$l)]+%[fx:round(h*$t)]" "$orig[0]")" +repage)
    fi
    "$magick" "$orig[0]" -auto-orient "${crop[@]}" -colorspace sRGB -resize '3840x2160^>' \
        -strip -interlace Plane -sampling-factor 4:2:0 -quality 86 "$root/all/$id.jpg"
    "$magick" "$root/all/$id.jpg" -resize '480x270^' -gravity center -extent 480x270 \
        -strip -quality 80 "$root/thumbs/$id.jpg"
    for c in $(jq -r '.collections[]' <<<"$p"); do
        jq -e --arg c "$c" '.collections | any(.id == $c)' "$manifest" >/dev/null \
            || { echo "build-wallpaper-pack: $id: unknown collection $c" >&2; exit 1; }
        mkdir -p "$root/$c"
        ln -sf "../all/$id.jpg" "$root/$c/$id.jpg"
    done
    echo "  $id"
done

echo "  uQ's own (every theme)"
(cd "$here/art" && python3 -m uq_art.wallpapers "$root")

jq --argjson v 1 '{version: $v,
    collections: [.collections[] | {id, name} + (if .folder then {folder} else {} end)],
    pictures: [.pictures[] | {id, title, author, source, license, collections} +
        (if .generate then {file: ("uq/{theme}/" + .generate + ".jpg"),
                            thumb: ("thumbs/uq/{theme}/" + .generate + ".jpg")}
         else {file: ("all/" + .id + ".jpg"), thumb: ("thumbs/" + .id + ".jpg")} end)]}' \
    "$manifest" >"$root/collection.json"

{
    echo "# uQ wallpapers $version"
    echo
    echo "Every picture here is dedicated to the public domain under CC0 1.0"
    echo "(https://creativecommons.org/publicdomain/zero/1.0/) by its author or the museum that holds"
    echo "it, as its source page says. Credit is not required; it is given here with thanks."
    echo
    jq -r '.pictures[] | "- **\(.title)**, \(.author). \(.source)"' "$manifest"
} >"$root/CREDITS.md"

tar --sort=name --owner=0 --group=0 --numeric-owner --mtime=@0 -C "$stage" -cf "$out/$name.tar" "$name"
sha256sum "$out/$name.tar" | tee "$out/$name.tar.sha256"
