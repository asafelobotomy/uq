#!/usr/bin/env bash
# packaging/uq-hyprland (start-hyprland's Hyprland for uQ) with a stub Hyprland:
#   - a normal start passes every argument on unchanged
#   - --safe-mode is never passed on: a first crash starts the person's own config again
#   - a second crash within 5 minutes starts uQ's recovery config; older crashes don't count
#   - --locked and --watchdog-fd survive both
set -u
root=$(cd "$(dirname "$0")/../.." && pwd)
script="$root/packaging/uq-hyprland"
[ -x "$script" ] || { echo "FAIL: packaging/uq-hyprland missing or not executable"; exit 1; }
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fail=0
mkdir -p "$tmp/rt" "$tmp/home"
printf '#!/bin/sh\necho "Hyprland $*" >> "$CALLS"\n' > "$tmp/Hyprland"
chmod +x "$tmp/Hyprland"

run() {
    : > "$tmp/calls"
    env -i HOME="$tmp/home" PATH=/usr/bin:/bin XDG_RUNTIME_DIR="$tmp/rt" CALLS="$tmp/calls" \
        UQ_HYPRLAND_BIN="$tmp/Hyprland" UQ_HYPRLAND_RECOVERY=/rec.lua "$script" "$@"
}
expect() { # expected-line description
    [ "$(cat "$tmp/calls")" = "$1" ] || { echo "FAIL: $2: got '$(cat "$tmp/calls")', want '$1'"; fail=1; }
}

run --watchdog-fd 5
expect "Hyprland --watchdog-fd 5" "normal start"
[ -e "$tmp/rt/uq/hyprland-crashes" ] && { echo "FAIL: a normal start counted as a crash"; fail=1; }

run --watchdog-fd 5 --safe-mode --locked
expect "Hyprland --watchdog-fd 5 --locked" "first crash"
grep -q 'starting the uQ desktop again' "$tmp/home/.local/state/uq/session.log" || { echo "FAIL: first crash not logged"; fail=1; }

run --watchdog-fd 5 --safe-mode
expect "Hyprland --config /rec.lua --watchdog-fd 5" "second crash"
grep -q "recovery desktop" "$tmp/home/.local/state/uq/session.log" || { echo "FAIL: recovery not logged"; fail=1; }

# Crashes older than 5 minutes are forgotten; junk lines are ignored.
printf '%s\nnot-a-number\n' "$(( $(date +%s) - 400 ))" > "$tmp/rt/uq/hyprland-crashes"
run --safe-mode
expect "Hyprland " "crash after an old one"

[ "$fail" = 0 ] && echo "uq_hyprland ok"
exit "$fail"
