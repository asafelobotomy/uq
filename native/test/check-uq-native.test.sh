#!/usr/bin/env bash
# Tests for native/check-uq-native.sh: a clean repo passes, an edited or mis-pinned file fails,
# --sync brings a repo up to the kits' current versions, and the uq-diag code check works.
set -u
uq=$(cd "$(dirname "$0")/../.." && pwd)
tmp=$(mktemp -d); trap 'rm -r "$tmp"' EXIT
fails=0
ok() { if "$@" >/dev/null 2>&1; then echo "ok: $*"; else echo "FAIL: $*"; fails=$((fails + 1)); fi; }
no() { if "$@" >/dev/null 2>&1; then echo "FAIL (passed): $*"; fails=$((fails + 1)); else echo "ok (fails): $*"; fi; }

repo=$tmp/app; mkdir -p "$repo/src" "$repo/uq/diag" "$repo/scripts"
cp "$uq/native/check-uq-native.sh" "$repo/scripts/"
cp "$uq/native/uq-theme/uq_theme.rs" "$uq/native/uq-consts/UqThemeBase.qml" "$repo/src/"
v_theme=$(head -1 "$uq/native/uq-theme/uq_theme.rs" | grep -oE '[0-9.]+$')
v_consts=$(head -1 "$uq/native/uq-consts/uq_consts.rs" | grep -oE '[0-9.]+$')
cat > "$repo/uq/native.toml" <<TOML
# kits
[uq-theme]
version = "$v_theme"
files = ["src/uq_theme.rs"]

[uq-consts]
version = "$v_consts"   # the QML base
files = ["src/UqThemeBase.qml"]
TOML
cd "$repo" || exit 1
ok scripts/check-uq-native.sh

echo "// local edit" >> src/uq_theme.rs
no scripts/check-uq-native.sh
cp "$uq/native/uq-theme/uq_theme.rs" src/

sed -i "0,/^version = \"$v_theme\"/s//version = \"0.0.1\"/" uq/native.toml
no scripts/check-uq-native.sh
ok scripts/check-uq-native.sh --sync "$uq"
ok grep -q "version = \"$v_theme\"" uq/native.toml
ok grep -q "version = \"$v_consts\"   # the QML base" uq/native.toml

printf '[uq-thing]\nversion = "1.0.0"\nfiles = ["x"]\n' > "$tmp/bad.toml"
no scripts/check-uq-native.sh "$tmp/bad.toml"
printf '[uq-theme]\nversion = "1.0.0"\nfiles = ["src/uq_theme.rs"]\nwhat = "x"\n' > "$tmp/bad2.toml"
no scripts/check-uq-native.sh "$tmp/bad2.toml"

# uq-diag's code check
cp "$uq/native/uq-diag/uq_diag.rs" src/
cat > uq/diag/app.toml <<'TOML'
[[code]]
id = "APP-001"
severity = "warning"
title = "t"
means = "m"
fix = "f"
TOML
echo 'log("[APP-001] x");' > src/main.rs
printf '\n[uq-diag]\nversion = "%s"\nfiles = ["src/uq_diag.rs"]\ncodes = "uq/diag/app.toml"\nsources = ["src"]\n' \
    "$(head -1 "$uq/native/uq-diag/uq_diag.rs" | grep -oE '[0-9.]+$')" >> uq/native.toml
ok scripts/check-uq-native.sh
echo 'log("[APP-002] y");' >> src/main.rs
no scripts/check-uq-native.sh
sed -i '$d' src/main.rs
# Every warning needs a code, whatever the language: on its line, or on the next few of a call.
printf 'fn a() {\n    tracing::warn!(\n        "[APP-001] {}", 1\n    );\n    // warn!("a comment")\n}\n' >> src/main.rs
printf '#[cfg(test)]\nmod tests { fn t() { tracing::warn!("x"); } }\n' >> src/main.rs
printf '// uq-diag: passed on\nfunction say(m) { console.warn(m) }\n' > src/pass.js
ok scripts/check-uq-native.sh
uncoded() { printf '%s\n' "$2" > "src/$1"; no scripts/check-uq-native.sh; rm "src/$1"; }
uncoded a.rs 'fn a() { tracing::warn!("no code"); }'
uncoded b.cpp 'void b() { qWarning() << "no code"; }'
uncoded c.qml 'Item { Component.onCompleted: console.warn("no code") }'
uncoded d.tsx 'console.error("no code", e);'
uncoded e.py '_logger.warning("no code: %s", exc)'
uncoded f.rs "$(printf 'fn a() {\n    error!("no code");\n    log("[APP-001] the next line");\n}')"
ok scripts/check-uq-native.sh

# A kit placed as a folder (uq-pagetest): --sync copies every file to its place under `dir`,
# an edited or missing file fails, and a skipped one may be the repo's own.
v_page=$(head -1 "$uq/templates/settings-page-tests/FakeContext.qml" | grep -oE '[0-9.]+$')
printf '\n[uq-pagetest]\nversion = "0.0.1"\ndir = "tests/uq"\n' >> uq/native.toml
no scripts/check-uq-native.sh
ok scripts/check-uq-native.sh --sync "$uq"
ok grep -q "version = \"$v_page\"" uq/native.toml
ok test -f tests/uq/stub/org/uq/settings/qmldir
ok test -f tests/uq/load-logic.mjs
ok scripts/check-uq-native.sh
echo "// local edit" >> tests/uq/FakeContext.qml
no scripts/check-uq-native.sh
echo 'skip = ["FakeContext.qml"]' >> uq/native.toml
ok scripts/check-uq-native.sh
rm tests/uq/toml-lite.mjs
no scripts/check-uq-native.sh
ok scripts/check-uq-native.sh --sync "$uq"
ok grep -q "local edit" tests/uq/FakeContext.qml
printf '[uq-pagetest]\nversion = "%s"\ndir = "tests/uq"\nfiles = ["tests/uq/FakeContext.qml"]\n' "$v_page" > "$tmp/bad3.toml"
no scripts/check-uq-native.sh "$tmp/bad3.toml"

[ $fails = 0 ] && echo "check-uq-native: all tests passed"
exit $fails
