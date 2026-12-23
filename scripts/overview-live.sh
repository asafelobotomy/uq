#!/usr/bin/env bash
# The overview and the windows' pictures (shell/overview/) on a real (headless) Hyprland with the
# real shell and a virtual keyboard and pointer (tests/live/tools/uqinput). Each window is one
# plain colour (tests/live/fixtures/color-win.qml), so its picture is found on a screenshot by it.
#
#   scripts/overview-live.sh
#
# Super+Tab shows the overview with a picture of every window: on this workspace (also the ones
# scrolled out of view), on another one, and minimised. Typing keeps the windows that match, Enter
# goes to one, also on another workspace; Ctrl and a number moves one, dragging does too, Ctrl+W
# closes one, Esc gives the keyboard back. Alt+Tab's cards and a bar tab under the pointer show
# pictures as well, also of a window that changed its title. Exit 77 = skipped.
set -u
root=$(cd "$(dirname "$0")/.." && pwd)
# shellcheck source=scripts/lib-live.sh
. "$root/scripts/lib-live.sh"

for bin in Hyprland hyprctl qs dbus-daemon jq grim python3 gcc wayland-scanner; do
    command -v "$bin" >/dev/null 2>&1 || skip "$bin is not installed"
done
python3 -c 'import numpy' 2>/dev/null || skip "python-numpy is not installed"
ls /dev/dri/card* >/dev/null 2>&1 || skip "no DRM device"
qmlbin=$(command -v qml6 || command -v qml) || skip "qml6 is not installed"
uqctl=${UQCTL:-$root/target/debug/uqctl}
[ -x "$uqctl" ] || skip "no uqctl binary"

tmp=$(mktemp -d /tmp/uqo.XXXXXX)
rt="$tmp/rt"; mkdir -m 700 "$rt"
pids=()
trap cleanup EXIT
"$root/tests/live/tools/build-uqinput.sh" "$tmp/uqinput" || skip "uqinput didn't build"
mkdir -p "$tmp/state/uq"

dbus-daemon --session --address="unix:path=$tmp/bus" --nofork --nopidfile >"$tmp/dbus.log" 2>&1 &
pids+=($!)
cat >"$tmp/hypr.lua" <<LUA
require([[$root/config/hypr/base.lua]])
dofile([[$root/crates/uq-core/src/lua/input.lua]])
hl.monitor({ output = "", mode = "1280x720", position = "auto", scale = 1 })
hl.config({ misc = { disable_hyprland_logo = true, disable_splash_rendering = true }, debug = { disable_logs = false } })
LUA
env XDG_RUNTIME_DIR="$rt" LIBGL_ALWAYS_SOFTWARE=1 UQ_DEV_SESSION=1 Hyprland -c "$tmp/hypr.lua" >"$tmp/hypr.log" 2>&1 &
hypr_pid=$!
pids+=("$hypr_pid")
live_wait_hypr
[ -n "$sig" ] || skip "Hyprland never opened its socket"
live_wait_wayland
[ -n "$wl" ] || skip "no Wayland socket"
[ -n "$(hc monitors -j | jq -r '.[0].name // empty')" ] || hc output create headless >/dev/null 2>&1
sleep 0.5

shell_env=(env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" HYPRLAND_INSTANCE_SIGNATURE="$sig"
    DBUS_SESSION_BUS_ADDRESS="unix:path=$tmp/bus" PATH="$(dirname "$uqctl"):$PATH"
    XDG_STATE_HOME="$tmp/state" QT_QPA_PLATFORM=wayland LC_ALL=C.UTF-8)
"${shell_env[@]}" qs -p "$root/shell" --no-duplicate >"$tmp/qs.log" 2>&1 &
qs_pid=$!
pids+=("$qs_pid")
for _ in $(seq 1 50); do hc layers -j | grep -q uq-bar && break; sleep 0.2; done
hc layers -j | grep -q uq-bar || fail "the bar never appeared"
sleep 1
for _ in $(seq 1 15); do
    a=$(clients | jq -r '.[] | select(.class | test("hyprland")) | .address' | head -n1)
    [ -n "$a" ] && { hc dispatch "hl.dsp.window.close({ window = \"address:$a\" })" >/dev/null; sleep 0.5; break; }
    sleep 0.2
done

cap=${UQ_CAPTURE_DIR:-$tmp/captures}
mkdir -p "$cap"
# One capture only, kept as a PNG too: a capture counts as sharing the screen, so uQ hides its
# pictures of windows after it and a second one would show them empty.
shot() {
    env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" grim -t ppm "$tmp/$1.ppm" 2>/dev/null
    python3 - "$tmp/$1.ppm" "$cap/overview-$1.png" <<'PY'
import struct, sys, zlib
_, size, _, body = open(sys.argv[1], "rb").read().split(b"\n", 3)
w, h = map(int, size.split())
rows = b"".join(b"\0" + body[y * w * 3 : (y + 1) * w * 3] for y in range(h))
part = lambda name, data: struct.pack(">I", len(data)) + name + data + struct.pack(">I", zlib.crc32(name + data))
head = struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0)
open(sys.argv[2], "wb").write(b"\x89PNG\r\n\x1a\n" + part(b"IHDR", head) + part(b"IDAT", zlib.compress(rows)) + part(b"IEND", b""))
PY
}
# spot SHOT COLOUR: where that colour is, as "COUNT X Y" (pixels and their centre).
spot() {
    python3 - "$tmp/$1.ppm" "$2" <<'PY'
import sys
import numpy as np
raw = open(sys.argv[1], "rb").read()
_, size, _, body = raw.split(b"\n", 3)
w, h = map(int, size.split())
img = np.frombuffer(body, np.uint8)[: w * h * 3].reshape(h, w, 3).astype(int)
want = [int(sys.argv[2][i : i + 2], 16) for i in (1, 3, 5)]
ys, xs = np.nonzero((abs(img - want) < 14).all(axis=2))
print(len(xs), int(np.median(xs)) if len(xs) else -1, int(np.median(ys)) if len(ys) else -1)
PY
}
live_start_input 1280 720
bad=0
declare -A colour=([red]='#c02020' [green]='#20a040' [blue]='#2040c0' [plum]='#902090' [amber]='#c08010' [sky]='#30a0d0')

active() { hc activewindow -j | jq -r '.title // ""'; }
layer() { hc layers -j | grep -q "\"$1\""; }
where() { clients | jq -r --arg t "$1" '.[] | select(.title == $t) | .workspace.name'; }
key() { send "key $1" "sleep 60"; drain; sleep "${2:-0.5}"; }
chord() {
    local m; for m in $1; do send "mod $m down"; done
    send "sleep 60" "key $2" "sleep 60"
    for m in $1; do send "mod $m up"; done
    drain; sleep "${3:-0.6}"
}
ok_if() { if [ "$1" = "$2" ]; then echo "ok: $3"; else check "$3: got '$1', not '$2'"; fi; }
open_win() {
    env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" QT_QPA_PLATFORM=wayland LC_ALL=C.UTF-8 \
        "$qmlbin" "$root/tests/live/fixtures/color-win.qml" -- "$1" "${colour[$1]}" >"$tmp/w-$1.log" 2>&1 &
    pids+=($!)
    for _ in $(seq 1 80); do [ -n "$(addr_of "$1")" ] && { sleep 0.8; return 0; }; sleep 0.1; done
    fail "$1 never opened ($(tail -n 3 "$tmp/w-$1.log"))"
}
# pictured SHOT NAME: its colour is on that screenshot, and enough of it to be a picture.
pictured() {
    local n; read -r n _ _ <<<"$(spot "$1" "${colour[$2]}")"
    if [ "$n" -gt 1500 ]; then echo "ok: $1: a picture of $2 ($n px)"; else check "$1: no picture of $2 ($n px)"; fi
}

# uncut SHOT NAME PIXELS: a picture at least that large, or its icon and none of its colour. A Qt
# window that changed size while hidden may give Hyprland only a part, which must never show.
uncut() {
    local n; read -r n _ _ <<<"$(spot "$1" "${colour[$2]}")"
    if [ "$n" -gt "$3" ]; then echo "ok: $1: a whole picture of $2 ($n px)"
    elif [ "$n" -lt 200 ]; then echo "ok: $1: $2's icon ($n px)"
    else check "$1: the picture of $2 is cut off ($n px)"; fi
}

# Workspace 1: red, green, blue (the last ones push the first out of view); 2: plum; minimised: amber.
open_win red; open_win green; open_win blue; open_win plum; open_win amber
hc dispatch "hl.dsp.window.move({ workspace = 2, follow = false, window = \"address:$(addr_of plum)\" })" >/dev/null
hc dispatch "hl.dsp.window.move({ workspace = \"special:minimized\", follow = false, window = \"address:$(addr_of amber)\" })" >/dev/null
sleep 0.5
hc dispatch "hl.dsp.focus({ window = \"address:$(addr_of blue)\" })" >/dev/null
sleep 0.8
ok_if "$(active)" blue "blue has the focus"

chord super Tab 2
layer uq-overview && echo "ok: Super+Tab shows the overview" || check "Super+Tab: no overview"
shot open
for w in red green blue; do pictured open "$w"; done
for w in plum amber; do uncut open "$w" 40000; done

# Typing narrows it down; Esc clears, then closes, and the window has its focus back.
send "type plu"; drain; sleep 0.8
shot search
uncut search plum 40000
read -r n _ _ <<<"$(spot search "${colour[red]}")"
[ "$n" -lt 200 ] && echo "ok: the search leaves red out" || check "red is still there after searching for plum ($n px)"
key Escape; layer uq-overview && echo "ok: Esc clears the search first" || check "Esc closed it with a search typed"
key Escape 0.8; layer uq-overview && check "Esc left the overview up"
ok_if "$(active)" blue "Esc gives the focus back"

# Enter goes to a window on another workspace.
chord super Tab 1
send "type plum"; drain; sleep 0.4; key Return 1
ok_if "$(active)" plum "Enter goes to plum on workspace 2"
layer uq-overview && check "the overview stayed up after Enter"

# Ctrl and a number moves the highlighted window; Ctrl+W closes it.
chord super Tab 1
send "type green"; drain; sleep 0.4
chord ctrl 3 1
ok_if "$(where green)" 3 "Ctrl+3 moves green to workspace 3"
key Escape; key Escape 0.6

# A drag moves one too: red's picture onto plum's card.
chord super Tab 1.8
shot drag-before
read -r _ x y <<<"$(spot drag-before "${colour[red]}")"
read -r _ tx ty <<<"$(spot drag-before "${colour[plum]}")"
if [ "$x" -gt 0 ] && [ "$tx" -gt 0 ]; then
    send "move $x $y" "sleep 100" "button 272 down" "sleep 80" "move $(((x + tx) / 2)) $(((y + ty) / 2))" "sleep 120" "move $tx $ty" "sleep 200"; drain
    shot dragging
    send "button 272 up"; drain; sleep 1.2
    ok_if "$(where red)" 2 "dragging moves red to workspace 2"
    shot dragged
else
    check "nothing to drag (red at $x,$y, plum at $tx,$ty)"
fi
layer uq-overview && echo "ok: it stays up after a drag" || check "the overview closed after a drag"
send "type red"; drain; sleep 0.4
chord ctrl w 1.2
ok_if "$(addr_of red)" "" "Ctrl+W closes red"
key Escape; key Escape 0.6

# Opened and closed quickly, thirty times over: nothing falls over, and it is closed in the end.
for _ in $(seq 1 15); do chord super Tab 0.05; chord super Tab 0.05; done
sleep 0.8
layer uq-overview && check "the overview is up after an even number of Super+Tabs"
kill -0 "$hypr_pid" 2>/dev/null && echo "ok: Hyprland is still running" || fail "Hyprland died"
kill -0 "$qs_pid" 2>/dev/null && echo "ok: the shell is still running" || fail "the shell died"

# Alt+Tab's cards.
send "mod alt down" "sleep 60" "key Tab"; drain; sleep 1.2
shot switcher
uncut switcher blue 10000
send "mod alt up"; drain; sleep 0.7

# A bar tab under the pointer: red covers the workspace, so blue is only on its tab's picture. The
# tabs are in the middle of the bar, which starts below the gap at the top.
hc dispatch "hl.dsp.focus({ workspace = 1 })" >/dev/null; sleep 0.4
open_win red
hc dispatch "hl.dsp.window.fullscreen({ mode = \"maximized\", window = \"address:$(addr_of red)\" })" >/dev/null
sleep 0.8
shot bar-before
read -r n0 _ _ <<<"$(spot bar-before "${colour[blue]}")"
for x in 260 330 400 470 540 610 680; do
    send "move $x 38"; drain; sleep 1.1
    shot tab
    read -r n _ _ <<<"$(spot tab "${colour[blue]}")"
    [ "$n" -gt $((n0 + 1500)) ] && break
done
[ "$n" -gt $((n0 + 1500)) ] && echo "ok: a bar tab shows its window ($n px)" || check "no picture under the bar's tabs ($n px, $n0 before)"
send "move 640 500"; drain; sleep 0.5

# A window that changed its title since its first picture: Hyprland still tells of its pictures by
# the old one, which must not count as someone sharing the screen (that hides every picture).
hc dispatch "hl.dsp.window.close({ window = \"address:$(addr_of red)\" })" >/dev/null
hc dispatch "hl.dsp.focus({ workspace = 5 })" >/dev/null; sleep 0.6
open_win sky
chord super Tab 1.5; key Escape 0.8
ok_if "$(active)" sky "sky has the focus"
key F9 0.8
ok_if "$(active)" "sky again" "sky has another title"
chord super Tab 2
shot retitled
pictured retitled sky
key Escape 0.6

errors=$(grep -E 'TypeError|ReferenceError|is not a type|Binding loop' "$tmp/qs.log" | grep -i 'overview\|Switcher\|TabTip')
[ -z "$errors" ] && echo "ok: no QML errors" || check "QML errors: $errors"

if [ "$bad" != 0 ]; then
    grep -h "uq-input\|uq\[\|screencopy\|buffer" "$tmp/qs.log" | tail -n 40 | sed 's/^/    shell: /'
    clients | jq -c '.[] | [.title, .workspace.name, .at, .size]' | sed 's/^/    window: /'
fi
[ "$bad" = 0 ] && echo "overview-live: all passed"
exit "$bad"
