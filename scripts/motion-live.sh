#!/usr/bin/env bash
# How windows move, end to end, on a real (headless) Hyprland with the real shell and uQ's own
# animation speeds, driven by a virtual pointer and keyboard (tests/live/tools/uqinput).
#
#   scripts/motion-live.sh
#
# Every change people make to windows should show as one smooth move to where things end up: no
# window that slides away and comes back (a "slingshot"), no move in several steps, no window that
# vanishes and reappears. Each step below is grabbed about 25 times a second while it plays out,
# and scripts/motion/analyse.py follows every window (each test window is one flat colour) across
# the grabs: legs (separate moves), reversals (an edge that went one way, then back), blinks.
#
# Scrolling layout (screen pages): a window opened from a Full one and from a Half one; a tab
# pulled from the bar onto a Full window (right and left half), onto a Half alone, and onto a pair;
# Full and Half from the tab menu; Super+drag a window to the other half, and back where it was;
# focus moved to the next page; a window closed. Then, in each other layout (dwindle, master,
# monocle, grid, columns): windows opening, Super+drag, maximize and back, a window closed.
#
# With UQ_CAPTURE_DIR set (CI does) it keeps a GIF of every step, motion.md (a table of every
# step) and motion.jsonl there. Exit 0 when it ran and every step was smooth; 77 when this
# environment can't run it; 1 when a step was not. MOTION_REPORT_ONLY=1 reports without failing.
set -u
root=$(cd "$(dirname "$0")/.." && pwd)
# shellcheck source=scripts/lib-live.sh
. "$root/scripts/lib-live.sh"
live_log_filter='frame rendered\|qt.scenegraph'
live_drain_poll=0.05
# shellcheck source=scripts/motion/setup.sh
. "$root/scripts/motion/setup.sh"

# ---- colours ----------------------------------------------------------------------------------
declare -A colours=([r]=e01b1b [g]=1bb81b [b]=1b3ce0 [y]=e0c81b [m]=c81be0 [c]=1bc8c8)
colour_of() { local k=${1%%[0-9]*}; echo "${colours[$k]:-808080}"; }
colours_json() {
    local t out="{"; for t in "${!colours[@]}"; do out="$out\"$t\":\"${colours[$t]}\","; done
    echo "${out%,}}"
}

# ---- grabbing ---------------------------------------------------------------------------------
rec_pid="" rec_name=""
printf '| Step | Grabs | Window | Legs | Reversals | Blinks | Travel / net (px) | Smooth |\n|---|---|---|---|---|---|---|---|\n' >"$tmp/motion.md"
: >"$tmp/motion.jsonl"
rough=0
rec_begin() { # name
    rec_name=$1; rm -rf "$tmp/frames"; mkdir -p "$tmp/frames"
    echo "=========== $1"
    ( while :; do env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" grim -s 0.25 -t ppm "$tmp/frames/.grab.ppm" 2>/dev/null \
        && mv "$tmp/frames/.grab.ppm" "$tmp/frames/$(date +%s%3N).ppm"; done ) &
    rec_pid=$!; pids+=($rec_pid)
    # Where Hyprland means each window to be (goal x, width, fullscreen), every ~30 ms: the
    # step's trace shows which change sent a window the wrong way.
    rec_t0=$(date +%s%3N)
    ( while :; do printf '%s %s\n' "$(date +%s%3N)" "$(clients | jq -c '[.[] | select(.floating | not) | [.title, .at[0], .size[0], .fullscreen]]')"
        sleep 0.03; done ) >"$tmp/trace" 2>/dev/null &
    trace_pid=$!; pids+=($trace_pid)
    sleep 0.3
}
# rec_end [settle seconds]: stop grabbing once things have settled, and judge the step.
rec_end() {
    sleep "${1:-1.6}"
    kill "$rec_pid" 2>/dev/null; wait "$rec_pid" 2>/dev/null; rec_pid=""
    kill "$trace_pid" 2>/dev/null; wait "$trace_pid" 2>/dev/null
    if [ -n "${rec_from:-}" ]; then
        for f in "$tmp/frames"/*.ppm; do
            if [ "$(basename "$f" .ppm)" -lt "$rec_from" ]; then rm -f "$f"; fi
        done
        rec_from=""
    fi
    if [ -n "$cap" ]; then
        { echo "# goals (ms title x width fs), changes only"
          awk '$2 != last { print; last = $2 }' "$tmp/trace"
          echo "# shell dispatches"
          grep -a 'UQDSP ' "$tmp/qs.log" | sed 's/.*UQDSP //' | awk -v t="$rec_t0" '$1 >= t'
          echo "# hyprland events"
          awk -v t="$rec_t0" '$1 * 1000 >= t' "$tmp/events.log" | grep -av 'UQPROBE'
        } >"$cap/trace-$rec_name.txt" 2>/dev/null || true
    fi
    local json; json=$(python3 -I "$root/scripts/motion/analyse.py" "$tmp/frames" "$rec_name" "$(colours_json)")
    echo "$json" >>"$tmp/motion.jsonl"
    echo "$json" | python3 -I -c '
import json, sys
r = json.loads(sys.stdin.read())
bad = 0
for t, w in sorted(r["windows"].items()):
    ok = w["legs"] <= 1 and w["reversals"] == 0 and w["blinks"] == 0
    bad |= not ok
    print("| %s | %d | %s | %d | %d | %d | %d / %d | %s |" % (r["name"], r["frames"], t, w["legs"], w["reversals"],
          w["blinks"], w["travel"], w["net"], "yes" if ok else "**no**"))
sys.exit(1 if bad else 0)' >>"$tmp/motion.md" || { rough=$((rough + 1)); echo "ROUGH: $rec_name"; }
    tail -n +3 "$tmp/motion.md" | grep "^| $rec_name |" | sed 's/^/  /'
    if [ -n "$cap" ] && command -v ffmpeg >/dev/null 2>&1; then
        local n; n=$(ls "$tmp/frames" | grep -c '\.ppm$')
        [ "$n" -gt 1 ] && ffmpeg -loglevel error -y -pattern_type glob -framerate 25 -i "$tmp/frames/*.ppm" \
            -vf "split[a][b];[a]palettegen[p];[b][p]paletteuse" "$cap/motion-$rec_name.gif" || true
    fi
}

# ---- doing things -----------------------------------------------------------------------------
# drag_tab TITLE X Y: pull the window's tab off the bar and let go at X,Y on the screen.
drag_tab() {
    local tx ty
    read -r tx ty _ < <(tab_of "$1")
    [ -n "${tx:-}" ] || { check "no tab for $1 ($(tabs))"; return 1; }
    send "move $tx $ty" "sleep 200" "button 272 down" "sleep 80"
    for i in $(seq 1 12); do send "move $((tx + ($2 - tx) * i / 12)) $((ty + ($3 - ty) * i / 12))" "sleep 35"; done
    send "sleep 400"; drain
    rec_begin "$4"
    send "button 272 up"; drain
    # The drop preview (a see-through tint over the page) goes as it is let go of: grabs from
    # before then would count it as the window under it changing size.
    rec_from=$(( $(date +%s%3N) + 40 ))
}
# super_drag TITLE X Y NAME: Super+drag the window from its middle to X,Y and let go; grabbing
# starts just before it is let go (while it is held it follows the pointer, which is no animation).
super_drag() {
    local cx cy
    read -r cx cy < <(clients | jq -r --arg t "$1" '.[] | select(.title==$t) | "\((.at[0] + .size[0]/2)|floor) \((.at[1] + .size[1]/2)|floor)"')
    [ -n "${cx:-}" ] || { check "no window $1"; return 1; }
    send "move $cx $cy" "sleep 200" "mod super down" "sleep 80" "button 272 down" "sleep 80"
    for i in $(seq 1 12); do send "move $((cx + ($2 - cx) * i / 12)) $((cy + ($3 - cy) * i / 12))" "sleep 35"; done
    send "sleep 500"; drain
    rec_begin "$4"
    send "button 272 up" "sleep 60" "mod super up"; drain
    # While held, it rides under the pointer (no animation of uQ's or Hyprland's): judged from
    # when it is let go.
    rec_from=$(date +%s%3N)
}
focus() { dispatch "[\"focus_window\",{\"address\":\"$(addr_of "$1")\"}]"; settle 1.5; }
width() { # title full|half
    env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" qs ipc -p "$tmp/shell" call motion width "$(addr_of "$1")" \
        "$([ "$2" = full ] && echo true || echo false)" >/dev/null 2>&1 || check "the width call for $1 failed"
}
close() { hc dispatch "hl.dsp.window.close({ window = \"address:$(addr_of "$1")\" })" >/dev/null; }

# shellcheck source=scripts/motion/scrolling.sh
. "$root/scripts/motion/scrolling.sh"
# shellcheck source=scripts/motion/layouts.sh
. "$root/scripts/motion/layouts.sh"

cp "$tmp/motion.md" "$tmp/motion.jsonl" "${cap:-$tmp}/" 2>/dev/null
echo; cat "$tmp/motion.md"
[ "$bad" = 0 ] || fail "a step didn't end where it should"
if [ "$rough" -gt 0 ]; then
    [ "${MOTION_REPORT_ONLY:-}" = 1 ] && { echo "NOTE: $rough steps were not smooth (report only)"; exit 0; }
    fail "$rough steps were not smooth"
fi
echo "PASS: motion"
