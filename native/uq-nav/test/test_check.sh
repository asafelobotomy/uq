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
[ $fail -eq 0 ] && echo "check-uq-nav tests: ok"
exit $fail
