#!/usr/bin/env bash
# Tests for check-uq-nav.sh: it names click targets with no keyboard path, and only those.
set -u
here=$(cd "$(dirname "$0")" && pwd)
check="$here/../check-uq-nav.sh"
fail=0
out=$(bash "$check" "$here/check/Bad.qml" 2>&1); rc=$?
[ $rc -eq 1 ] || { echo "FAIL: Bad.qml should fail (rc $rc)"; fail=1; }
for l in 4 9 11; do
    echo "$out" | grep -q "Bad.qml:$l:" || { echo "FAIL: Bad.qml:$l not named"; echo "$out"; fail=1; }
done
[ "$(echo "$out" | grep -c 'no keyboard path$')" -eq 3 ] || { echo "FAIL: expected 3 findings"; echo "$out"; fail=1; }
out=$(bash "$check" "$here/check/Good.qml" 2>&1); rc=$?
[ $rc -eq 0 ] || { echo "FAIL: Good.qml should pass"; echo "$out"; fail=1; }
out=$(bash "$check" --count "$here/check" 2>&1); rc=$?
[ $rc -eq 0 ] && echo "$out" | grep -q ": 3 click" || { echo "FAIL: --count"; echo "$out"; fail=1; }
out=$(bash "$check" "$here/qml" 2>&1); rc=$?
[ $rc -eq 0 ] || { echo "FAIL: the kit's own files are skipped"; echo "$out"; fail=1; }
# A checkout owned by someone else (a CI container) is still read, and an empty one is not a pass.
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
git -C "$work" init -q
for c in "$check" "$here/../../uq-loc/check-loc.sh"; do
    (cd "$work" && bash "$c" >/dev/null 2>&1); rc=$?
    [ $rc -eq 2 ] || { echo "FAIL: ${c##*/} passed with no files (rc $rc)"; fail=1; }
done
cp "$here/check/Bad.qml" "$work/"
for i in $(seq 401); do echo "x$i"; done > "$work/long.js"
git -C "$work" add .
for c in "$check" "$here/../../uq-loc/check-loc.sh"; do
    (cd "$work" && GIT_TEST_ASSUME_DIFFERENT_OWNER=1 bash "$c" >/dev/null 2>&1); rc=$?
    [ $rc -eq 1 ] || { echo "FAIL: ${c##*/} read nothing in another user's checkout (rc $rc)"; fail=1; }
done
[ $fail -eq 0 ] && echo "check-uq-nav tests: ok"
exit $fail
