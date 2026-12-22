#!/usr/bin/env bash
# The C++ compiler for cargo's build scripts in CI: g++ through ccache. Cargo gives a build script a
# new OUT_DIR for each kind of build (clippy, test, a single package) and each version, and that path
# is in every file it compiles, so ccache alone never matches. Here it is always the same link.
set -eu
[ -n "${OUT_DIR:-}" ] || exec ccache g++ "$@"
link=/tmp/cached-cxx/${CARGO_PKG_NAME:?}
mkdir -p "${link%/*}"
[ "$(readlink "$link" 2>/dev/null)" = "$OUT_DIR" ] || { ln -s "$OUT_DIR" "$link.$$"; mv -T "$link.$$" "$link"; }
exec ccache g++ "${@//"$OUT_DIR"/"$link"}"
