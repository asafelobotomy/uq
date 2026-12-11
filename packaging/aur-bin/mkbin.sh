#!/usr/bin/env bash
# Writes the PKGBUILD of a prebuilt "-bin" AUR package from packages makepkg built from the
# source PKGBUILD, so installing it needs no compiler: same files, same dependencies, same
# uq-compat conflicts (all read from each package's .PKGINFO), plus provides/conflicts on the
# source package; only the licence folder is renamed to the -bin package's name. Several packages (a split PKGBUILD) give one split -bin PKGBUILD.
#
#   mkbin.sh OUT_DIR RELEASE_URL PACKAGE.pkg.tar.zst...
#
# RELEASE_URL is where the packages are downloadable under their own file names (the GitHub
# release's download URL). Run `makepkg --printsrcinfo > .SRCINFO` in OUT_DIR afterwards.
# Used by .github/workflows/aur-bin.yml; docs/aur-bin.md explains the whole flow.
set -euo pipefail

[ $# -ge 3 ] || { echo "usage: $0 OUT_DIR RELEASE_URL PACKAGE..." >&2; exit 2; }
out=$1 url=$2
shift 2
mkdir -p "$out"

# Single-quoted for bash: ' becomes '\''.
q() { printf "'%s'" "${1//\'/\'\\\'\'}"; }

# Values of one .PKGINFO key, one per line.
field() { sed -n "s/^$2 = //p" <<<"$1"; }

# key=('a' 'b'), or nothing when there are no values.
array() {
    local name=$1 items=() line
    while IFS= read -r line; do [ -n "$line" ] && items+=("$(q "$line")"); done <<<"$2"
    [ ${#items[@]} -gt 0 ] && printf '%s%s=(%s)\n' "$3" "$name" "${items[*]}"
    return 0
}

names=() files=() sums=() bodies=()
base="" desc="" lic="" ver="" rel="" arch="" home=""
for pkg in "$@"; do
    info=$(bsdtar -xOf "$pkg" .PKGINFO)
    name=$(field "$info" pkgname)
    full=$(field "$info" pkgver) # [epoch:]ver-rel
    [ -z "$base" ] && { base=$(field "$info" pkgbase); desc=$(field "$info" pkgdesc); lic=$(field "$info" license); }
    [ -z "$ver" ] && { ver=${full%-*}; rel=${full##*-}; }
    pv='$pkgver'
    [ "$ver" = "${ver#*:}" ] || pv='$epoch:$pkgver'
    [ "${full%-*}" = "$ver" ] || { echo "$pkg: version $full, expected $ver" >&2; exit 1; }
    arch=$(field "$info" arch)
    [ "$arch" != any ] || { echo "$pkg is arch=any: nothing to prebuild" >&2; exit 1; }
    home=$(field "$info" url)
    file=$(basename "$pkg")
    names+=("$name-bin") files+=("$file") sums+=("$(sha256sum "$pkg" | cut -d' ' -f1)")
    indent=""
    [ $# -gt 1 ] && indent="    "
    body=$(
        printf '%spkgdesc=%s\n' "$indent" "$(q "$(field "$info" pkgdesc) (prebuilt)")"
        array license "$(field "$info" license)" "$indent"
        # A split package's pin on its sibling ("xzram=0.7.13-1") follows $pkgver too.
        deps=""
        while IFS= read -r line; do
            case $line in
            "") ;;
            *"=$full" | *"=$ver") deps+=" \"${line%%=*}=$pv\"" ;;
            *) deps+=" $(q "$line")" ;;
            esac
        done <<<"$(field "$info" depend)"
        [ -z "$deps" ] || printf '%sdepends=(%s)\n' "$indent" "${deps# }"
        array optdepends "$(field "$info" optdepend)" "$indent"
        # The source package's version and the file to unpack are written as $pkgver and
        # ${source[N]%%::*}, so a PKGBUILD bumped by hand (pkgver, source and sha256sums only)
        # still provides the new version and unpacks the file it downloaded.
        prov="\"$name=$pv\""
        while IFS= read -r line; do [ -n "$line" ] && prov+=" $(q "$line")"; done <<<"$(field "$info" provides)"
        printf '%sprovides=(%s)\n' "$indent" "$prov"
        array conflicts "$(printf '%s\n' "$name"; field "$info" conflict)" "$indent"
        array replaces "$(field "$info" replaces)" "$indent"
        array backup "$(field "$info" backup)" "$indent"
        if bsdtar -tf "$pkg" .INSTALL >/dev/null 2>&1; then
            bsdtar -xOf "$pkg" .INSTALL >"$out/$name-bin.install"
            printf '%sinstall=%s\n' "$indent" "$(q "$name-bin.install")"
        fi
        printf '%sbsdtar -xpf "$srcdir/${source[%d]%%%%::*}" -C "$pkgdir" --exclude .PKGINFO --exclude .BUILDINFO \\\n' \
            "$indent" "$((${#files[@]} - 1))"
        printf '%s    --exclude .MTREE --exclude .INSTALL --exclude .CHANGELOG\n' "$indent"
        # The licence belongs under this package's own name (namcap: license-file-missing).
        printf '%s[ ! -d "$pkgdir/usr/share/licenses/%s" ] || mv "$pkgdir/usr/share/licenses/%s" "$pkgdir/usr/share/licenses/%s-bin"\n' \
            "$indent" "$name" "$name" "$name"
    )
    bodies+=("$body")
done

{
    printf '# Maintainer: asafelobotomy <213836723+asafelobotomy@users.noreply.github.com>\n'
    printf '# Written by uQ'\''s packaging/aur-bin/mkbin.sh from the release'\''s own build of %s:\n' "$base"
    printf '# the same files and dependencies, without compiling anything.\n\n'
    if [ $# -gt 1 ]; then
        printf 'pkgbase=%s\n' "$base-bin"
        printf 'pkgname=(%s)\n' "${names[*]}"
    else
        printf 'pkgname=%s\n' "${names[0]}"
    fi
    printf 'pkgver=%s\npkgrel=%s\n' "${ver#*:}" "$rel"
    [ "$ver" != "${ver#*:}" ] && printf 'epoch=%s\n' "${ver%%:*}"
    printf 'arch=(%s)\n' "$(q "$arch")"
    printf 'url=%s\n' "$(q "$home")"
    if [ $# -eq 1 ]; then
        # Single package: pkgdesc/license/... at the top, bsdtar in package().
        sed '/^bsdtar\|^    --exclude\|^\[ ! -d/d' <<<"${bodies[0]}"
    else
        printf 'pkgdesc=%s\n' "$(q "$desc (prebuilt)")"
        array license "$lic" ""
    fi
    printf "options=('!strip' '!debug')\n"
    printf 'source=('
    for f in "${files[@]}"; do printf '%s ' "$(q "$f::$url/$f")"; done | sed 's/ $//'
    printf ')\nnoextract=("${source[@]%%%%::*}")\nsha256sums=('
    for s in "${sums[@]}"; do printf '%s ' "$(q "$s")"; done | sed 's/ $//'
    printf ')\n'
    for i in "${!names[@]}"; do
        printf '\n'
        if [ $# -eq 1 ]; then
            printf 'package() {\n'
            grep -E '^bsdtar|^    --exclude|^\[ ! -d' <<<"${bodies[0]}" | sed 's/^/    /'
        else
            printf 'package_%s() {\n' "${names[$i]}"
            printf '%s\n' "${bodies[$i]}"
        fi
        printf '}\n'
    done
} >"$out/PKGBUILD"
echo "wrote $out/PKGBUILD for ${names[*]} $ver-$rel"
