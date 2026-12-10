#!/bin/sh
# uq-aur's tests: which repo and folder aur-files.sh picks (no network). sh native/uq-aur/test/aur-files.test.sh
set -eu
kit=$(cd "$(dirname "$0")/.." && pwd)/aur-files.sh
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
fail() { echo "FAIL: $*" >&2; exit 1; }
pick() { (cd "$work/$1" && shift && AUR_FILES_DRY=1 sh "$kit" v1.0.0 "$@"); }

mkdir -p "$work/a/packaging/aur/av-morning-star" && touch "$work/a/packaging/aur/av-morning-star/PKGBUILD"
[ "$(GITHUB_REPOSITORY=me/AV-Morning-Star pick a)" = "me/AV-Morning-Star packaging/aur/av-morning-star av-morning-star" ] || fail "lower-case folder"
mkdir -p "$work/b/dist/aur/hauler" && touch "$work/b/dist/aur/hauler/PKGBUILD"
[ "$(GITHUB_REPOSITORY=me/hauler pick b)" = "me/hauler dist/aur/hauler hauler" ] || fail "dist/aur"
mkdir -p "$work/c/packaging/aur" && touch "$work/c/packaging/aur/PKGBUILD"
[ "$(GITHUB_REPOSITORY=me/scale_tail pick c)" = "me/scale_tail packaging/aur aur" ] || fail "packaging/aur itself"
mkdir -p "$work/d/packaging/aur/x-bin" && touch "$work/d/packaging/aur/x-bin/PKGBUILD"
[ "$(GITHUB_REPOSITORY=me/x pick d packaging/aur/x-bin)" = "me/x packaging/aur/x-bin x-bin" ] || fail "DIR given"
mkdir -p "$work/e" && git -C "$work/e" init -q && git -C "$work/e" remote add origin git@github.com:me/Thing.git
mkdir -p "$work/e/packaging/aur/thing" && touch "$work/e/packaging/aur/thing/PKGBUILD"
[ "$(unset GITHUB_REPOSITORY; pick e)" = "me/Thing packaging/aur/thing thing" ] || fail "origin remote"
mkdir -p "$work/f"
(unset GITHUB_REPOSITORY; GITHUB_REPOSITORY=me/none pick f) 2>/dev/null && fail "no PKGBUILD must fail"
echo "aur-files: all checks passed"
