#!/usr/bin/env bash
# check-uq-speed.py against small windows that behave and misbehave. Needs qml (qt6-declarative),
# Xvfb and Python.
set -u
cd "$(dirname "$0")" || exit 1
qml=/usr/lib/qt6/bin/qml
failed=0
# want EXIT TEXT options... FILE
want() {
    local exit=$1 text=$2 out got; shift 2
    out=$(python3 ../check-uq-speed.py --runs 1 --settle 1 --idle 3 "${@:1:$#-1}" -- "$qml" "${!#}" 2>&1)
    got=$?
    if [ "$got" = "$exit" ] && grep -qE "$text" <<<"$out"; then echo "ok   ${*}"
    else echo "FAIL ${*}: exit $got, wanted $exit and '$text'"; echo "$out"; failed=1; fi
}
want 0 'ok +quit: gone' quiet.qml
want 1 'FAIL open: window up after' --open 1 quiet.qml
want 1 'FAIL idle: [0-9]+ wake-ups' busy.qml
want 1 'FAIL quit: still running' --quit 1000 stays.qml
want 0 'ok +quit: window gone' --hides stays.qml
want 1 'FAIL open: the app left' missing.qml

# Whatever an app leaves behind goes, and doesn't change how the check ends.
TMPDIR=$(mktemp -d); export TMPDIR
cleans() {
    local exit=$1 got left; shift
    python3 ../check-uq-speed.py --runs 1 --settle 1 --idle 3 "$@" -- ./leaves.sh "$qml" quiet.qml >"$TMPDIR.out" 2>&1
    got=$?
    left="$(ls -A "$TMPDIR")$(grep -F " $TMPDIR/" /proc/mounts)$(grep -lzF "UQ_SPEED_HOME=$TMPDIR/" /proc/[0-9]*/environ 2>/dev/null)"
    if [ "$got" = "$exit" ] && [ -z "$left" ]; then echo "ok   cleans up, exit $exit"
    else echo "FAIL cleans up: exit $got, wanted $exit; left behind: $left"; cat "$TMPDIR.out"; failed=1; fi
}
cleans 0
cleans 1 --open 1
[ ! -e "$TMPDIR.notes" ] || sort -u "$TMPDIR.notes"
exit $failed
