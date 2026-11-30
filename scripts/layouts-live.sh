#!/usr/bin/env bash
# Every window layout end to end, on a real (headless) Hyprland with the real shell and the
# default shortcuts pressed on a virtual keyboard (tests/live/tools/uqinput).
#
#   scripts/layouts-live.sh
#
# EXPLORE (first pass): prints what each layout does with four windows and each shortcut.
set -u
root=$(cd "$(dirname "$0")/.." && pwd)

skip() { echo "SKIP: $*"; exit 77; }
for bin in Hyprland hyprctl qs dbus-daemon jq foot socat gcc wayland-scanner python3; do
    command -v "$bin" >/dev/null 2>&1 || skip "$bin is not installed"
done
ls /dev/dri/card* >/dev/null 2>&1 || skip "no DRM device"
uqctl=${UQCTL:-$root/target/debug/uqctl}
[ -x "$uqctl" ] || skip "no uqctl binary"

tmp=$(mktemp -d /tmp/uqw.XXXXXX)
rt="$tmp/rt"; mkdir -m 700 "$rt"
pids=()
cleanup() { for p in "${pids[@]}"; do kill "$p" 2>/dev/null; done; wait 2>/dev/null; rm -rf "$tmp"; }
trap cleanup EXIT
fail() { echo "FAIL: $*"; for f in hypr qs; do [ -f "$tmp/$f.log" ] && { echo "--- $f.log"; grep -v 'frame rendered\|qt.scenegraph' "$tmp/$f.log" | tail -n 40; }; done; exit 1; }
bad=0
check() { echo "FAIL: $*"; bad=1; }
cap=${UQ_CAPTURE_DIR:-}
[ -n "$cap" ] && mkdir -p "$cap"

"$root/tests/live/tools/build-uqinput.sh" "$tmp/uqinput" || skip "uqinput didn't build"

cp -r "$root/shell" "$tmp/shell"

dbus-daemon --session --address="unix:path=$tmp/bus" --nofork --nopidfile >"$tmp/dbus.log" 2>&1 &
pids+=($!)

cat >"$tmp/hypr.lua" <<LUA
require([[$root/config/hypr/base.lua]])
hl.monitor({ output = "", mode = "1280x720", position = "auto", scale = 1 })
hl.config({ general = { gaps_in = 5, gaps_out = 12, border_size = 2 },
            misc = { disable_hyprland_logo = true, disable_splash_rendering = true } })
LUA
env XDG_RUNTIME_DIR="$rt" LIBGL_ALWAYS_SOFTWARE=1 UQ_DEV_SESSION=1 Hyprland -c "$tmp/hypr.lua" >"$tmp/hypr.log" 2>&1 &
hypr_pid=$!; pids+=($hypr_pid)
sig=""
for _ in $(seq 1 50); do
    sig=$(find "$rt/hypr" -mindepth 1 -maxdepth 1 -printf '%f\n' 2>/dev/null | head -n1)
    [ -n "$sig" ] && [ -S "$rt/hypr/$sig/.socket.sock" ] && break
    sleep 0.2
done
[ -n "$sig" ] || skip "Hyprland never opened its socket"
hc() { env XDG_RUNTIME_DIR="$rt" HYPRLAND_INSTANCE_SIGNATURE="$sig" hyprctl "$@"; }
wl=""
for _ in $(seq 1 25); do
    wl=$(find "$rt" -maxdepth 1 -name 'wayland-*' ! -name '*.lock' -printf '%f\n' | head -n1)
    [ -n "$wl" ] && break; sleep 0.2
done
[ -n "$wl" ] || skip "no Wayland socket"
[ -n "$(hc monitors -j | jq -r '.[0].name // empty')" ] || hc output create headless >/dev/null 2>&1
sleep 0.5
echo "hyprland: $(hc version -j | jq -r '.tag // .version')"
hc configerrors | grep -v '^\s*$' | sed 's/^/config error: /'

env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" HYPRLAND_INSTANCE_SIGNATURE="$sig" \
    DBUS_SESSION_BUS_ADDRESS="unix:path=$tmp/bus" PATH="$(dirname "$uqctl"):$PATH" XDG_STATE_HOME="$tmp/state" \
    QT_QPA_PLATFORM=wayland LC_ALL=C.UTF-8 QSG_RENDER_TIMING=1 \
    qs -p "$tmp/shell" --no-duplicate >"$tmp/qs.log" 2>&1 &
qs_pid=$!; pids+=($qs_pid)
for _ in $(seq 1 50); do hc layers -j | grep -q uq-bar && break; sleep 0.2; done
hc layers -j | grep -q uq-bar || fail "the bar never appeared"

for _ in $(seq 1 15); do
    a=$(hc clients -j | jq -r '.[] | select(.class | test("hyprland")) | .address' | head -n1)
    [ -n "$a" ] && { hc dispatch "hl.dsp.window.close({ window = \"address:$a\" })" >/dev/null; sleep 0.5; break; }
    sleep 0.2
done

socat -u "UNIX-CONNECT:$rt/hypr/$sig/.socket2.sock" - 2>/dev/null | while IFS= read -r l; do
    printf '%s %s\n' "$(date +%s.%N)" "$l"; done >"$tmp/events.log" &
pids+=($!)

mkfifo "$tmp/in"
env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" "$tmp/uqinput" 1280 720 <"$tmp/in" >"$tmp/uqinput.out" 2>&1 &
pids+=($!)
exec 7>"$tmp/in"
for _ in $(seq 1 50); do grep -q ready "$tmp/uqinput.out" && break; sleep 0.1; done
grep -q ready "$tmp/uqinput.out" || fail "uqinput: $(cat "$tmp/uqinput.out")"
sent=0
send() { sent=$((sent + $#)); printf '%s\n' "$@" >&7; }
drain() {
    for _ in $(seq 1 300); do
        [ "$(grep -c '^ok' "$tmp/uqinput.out")" -ge "$sent" ] && return 0
        sleep 0.05
    done
    fail "uqinput didn't finish its commands ($(tail -n 3 "$tmp/uqinput.out"))"
}
send "move 640 400"; drain

# ---- helpers ----------------------------------------------------------------------------------
clients() { hc clients -j; }
addr_of() { clients | jq -r --arg t "$1" '.[] | select(.title == $t) | .address'; }
active() { hc activewindow -j | jq -r '.title // ""'; }
snap() { clients | jq -r --arg l "$1" '.[] | select(.workspace.id == '"$ws"') | "\($l) \(.title) at=\(.at|join(",")) size=\(.size|join(",")) fl=\(.floating) fs=\(.fullscreen) hid=\(.hidden)"' | sort; echo "$1 active=$(active) grips=$(hc layers -j | jq '[.. | objects | select(.namespace? == "uq-resize")] | length')"; }
open_window() {
    env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" LIBGL_ALWAYS_SOFTWARE=1 foot -T "$1" sleep 900 >"$tmp/foot-$1.log" 2>&1 &
    pids+=($!)
    for _ in $(seq 1 100); do [ -n "$(addr_of "$1")" ] && return 0; sleep 0.1; done
    fail "$1 never opened"
}
shot() { [ -n "$cap" ] && env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" grim "$cap/layouts-$1.png" 2>/dev/null; return 0; }
settle() { sleep "${1:-1.2}"; }
keys() { # "super shift" Left
    local m; for m in $1; do send "mod $m down"; done
    send "sleep 60" "key $2" "sleep 60"
    for m in $1; do send "mod $m up"; done
    drain; settle
}
lua() { hc eval "$1"; }

echo "=========== lua api"
lua 'local f = io.open("'"$tmp"'/api.txt", "w")
local function dump(name, o)
  f:write(name, " type=", type(o), "\n")
  local ok, e = pcall(function() for k, v in pairs(o) do f:write("  ", tostring(k), " = ", tostring(v), "\n") end end)
  if not ok then f:write("  pairs: ", tostring(e), "\n") end
  local mt = getmetatable(o)
  if mt then for k, v in pairs(mt) do f:write("  mt.", tostring(k), " = ", tostring(v), "\n")
    if type(v) == "table" then for k2, v2 in pairs(v) do f:write("    ", tostring(k2), " = ", tostring(v2), "\n") end end end end
  for _, k in ipairs({"layout", "tiled_layout", "tiledLayout", "id", "name", "windows", "has_fullscreen"}) do
    local ok2, v = pcall(function() return o[k] end)
    f:write("  .", k, " -> ", tostring(ok2), " ", tostring(v), "\n")
  end
end
dump("workspace", hl.get_active_workspace())
dump("hl", hl)
dump("hl.layout", hl.layout)
dump("hl.dsp", hl.dsp)
dump("hl.dsp.window", hl.dsp.window)
f:close()'
cat "$tmp/api.txt" 2>/dev/null | head -150

gap_drag() { # x y dx dy : press at x,y in a gap and drag
    send "move $(($1 - 30)) $2" "sleep 150" "move $1 $2" "sleep 400" "button 272 down" "sleep 100"
    local i; for i in $(seq 1 10); do send "move $(($1 + $3 * i / 10)) $(($2 + $4 * i / 10))" "sleep 30"; done
    send "sleep 200" "button 272 up"; drain; settle
}
ws=1
n=0
for layout in dwindle master scrolling monocle lua:grid lua:columns; do
    n=$((n + 1)); ws=$n; tag=${layout#lua:}
    echo "=========== $layout (workspace $ws)"
    lua "hl.workspace_rule({ workspace = \"$ws\", layout = \"$layout\" })"
    hc dispatch "hl.dsp.focus({ workspace = $ws })" >/dev/null; settle 0.6
    for w in a b c d; do open_window "$tag-$w"; settle 0.8; done
    snap "  open"
    keys super Left;  echo "  super+left active=$(active)"
    keys super Left;  echo "  super+left active=$(active)"
    keys super Right; echo "  super+right active=$(active)"
    keys super Up;    echo "  super+up active=$(active)"
    keys super Down;  echo "  super+down active=$(active)"
    hc dispatch "hl.dsp.focus({ window = \"address:$(addr_of "$tag-d")\" })" >/dev/null; settle 0.5
    keys "super shift" Left;  snap "  super+shift+left"
    keys "super shift" Right; snap "  super+shift+right"
    keys "super shift" Up;    snap "  super+shift+up"
    keys "super shift" Down;  snap "  super+shift+down"
    keys "super ctrl" Right;  snap "  super+ctrl+right"
    keys "super ctrl" Left;   snap "  super+ctrl+left"
    hc dispatch "hl.dsp.focus({ window = \"address:$(addr_of "$tag-a")\" })" >/dev/null; settle 0.5
    keys "super ctrl" Right;  snap "  a: super+ctrl+right"
    keys "super ctrl" Left;   snap "  a: super+ctrl+left"
    if [ "$layout" = dwindle ] || [ "$layout" = master ]; then
        ax=$(clients | jq -r --arg t "$tag-a" '.[] | select(.title == $t) | .at[0] + .size[0]')
        gap_drag $((ax + 7)) 360 100 0; snap "  col grip +100 (gap at $((ax + 7)))"; shot "$tag-grip"
        bx=$(clients | jq -r --arg t "$tag-b" '.[] | select(.title == $t) | .at[0] + 100')
        by=$(clients | jq -r --arg t "$tag-b" '.[] | select(.title == $t) | .at[1] + .size[1]')
        gap_drag "$bx" $((by + 7)) 0 60; snap "  row grip +60 (gap at $bx,$((by + 7)))"
    fi
    hc dispatch "hl.dsp.focus({ window = \"address:$(addr_of "$tag-d")\" })" >/dev/null; settle 0.5
    : >"$tmp/mark"; ev0=$(wc -l <"$tmp/events.log")
    keys super v; snap "  super+v (float)"; shot "$tag-float"
    tail -n +$((ev0 + 1)) "$tmp/events.log" | cut -d' ' -f2- | grep -v "^activelayout\|^windowtitle" | head -n 20 | sed 's/^/    ev: /'
    keys "super shift" Right; snap "  floating: super+shift+right"
    keys "super ctrl" Right; snap "  floating: super+ctrl+right"
    keys super v; snap "  super+v again"
done
echo "=========== options"
for o in 'hl.config({ decoration = { wobble = { enabled = true } } })' \
         'hl.config({ decoration = { dim_inactive = true, dim_strength = 0.2 } })' \
         'hl.curve("uqSpring", { type = "spring", mass = 1, stiffness = 238.12, damping = 24.21 })' \
         'hl.animation({ leaf = "windows", enabled = true, speed = 4.79, spring = "uqSpring" })' \
         'hl.animation({ leaf = "windowsIn", enabled = true, speed = 4.1, bezier = "easeOutQuint", style = "gnomed" })' \
         'hl.animation({ leaf = "windowsIn", enabled = true, speed = 4.1, bezier = "easeOutQuint", style = "slide" })' \
         'hl.animation({ leaf = "workspaces", enabled = true, speed = 1.94, bezier = "almostLinear", style = "slidefade 20%" })' \
         'hl.animation({ leaf = "specialWorkspace", enabled = true, speed = 1.94, bezier = "almostLinear", style = "slidefadevert 20%" })' \
         'hl.config({ decoration = { nonsense = true } })'; do
    echo "$o -> $(lua "$o" 2>&1 | tr '\n' ' ') | errors: $(hc configerrors | tr '\n' ' ')"
done
shot options
echo "=========== scrolling float without the shell"
kill "$qs_pid" 2>/dev/null; sleep 1
ws=7; lua 'hl.workspace_rule({ workspace = "7", layout = "scrolling" })'
hc dispatch "hl.dsp.focus({ workspace = 7 })" >/dev/null; settle 0.6
for w in a b; do open_window "bare-$w"; settle 0.8; done
snap "  open"
ev0=$(wc -l <"$tmp/events.log")
keys super v; snap "  super+v (float)"
tail -n +$((ev0 + 1)) "$tmp/events.log" | cut -d' ' -f2- | grep -v "^activelayout\|^windowtitle" | head -n 20 | sed 's/^/    ev: /'
keys super v; snap "  super+v again"
echo "=========== logs"
grep -i "uq\[" "$tmp/qs.log" | tail -n 30
hc configerrors
exit 0
