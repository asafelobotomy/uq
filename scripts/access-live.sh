#!/usr/bin/env bash
# Night light, the colour filter and screen zoom end to end, on a real (headless) Hyprland with a
# real uqd and a real hyprsunset; the zoom shortcuts are pressed on a virtual keyboard
# (tests/live/tools/uqinput).
#
#   scripts/access-live.sh
#
# Each setting is written the way Settings writes it (SetSetting on uqd), and Hyprland and
# hyprsunset are asked what they have afterwards. Exit 77 = skipped.
set -u
root=$(cd "$(dirname "$0")/.." && pwd)

skip() { echo "SKIP: $*"; exit 77; }
for bin in Hyprland hyprctl hyprsunset dbus-daemon busctl jq gcc wayland-scanner; do
    command -v "$bin" >/dev/null 2>&1 || skip "$bin is not installed"
done
ls /dev/dri/card* >/dev/null 2>&1 || skip "no DRM device"
uqctl=${UQCTL:-$root/target/debug/uqctl}
uqd=${UQD:-$root/target/debug/uqd}
[ -x "$uqctl" ] || skip "no uqctl binary"
[ -x "$uqd" ] || skip "no uqd binary"

tmp=$(mktemp -d /tmp/uqa.XXXXXX)
rt="$tmp/rt"; mkdir -m 700 "$rt"
pids=()
cleanup() { pkill -x hyprsunset 2>/dev/null; for p in "${pids[@]}"; do kill "$p" 2>/dev/null; done; wait 2>/dev/null; rm -rf "$tmp"; }
trap cleanup EXIT
fail() { echo "FAIL: $*"; for f in hypr uqd; do [ -f "$tmp/$f.log" ] && { echo "--- $f.log"; tail -n 40 "$tmp/$f.log"; }; done; exit 1; }
bad=0
check() { echo "FAIL: $*"; bad=1; }

"$root/tests/live/tools/build-uqinput.sh" "$tmp/uqinput" || skip "uqinput didn't build"

dbus-daemon --session --address="unix:path=$tmp/bus" --nofork --nopidfile >"$tmp/dbus.log" 2>&1 &
pids+=($!)

# The session's own three-file chain: base.lua, then what uqd writes, then yours.
mkdir -p "$tmp/config/hypr/uq" "$tmp/share" "$tmp/home"
ln -s "$root/config/hypr" "$tmp/share/hypr"; ln -s "$root/themes" "$tmp/share/themes"; ln -s "$root/templates" "$tmp/share/templates"
touch "$tmp/config/hypr/uq/generated.lua" "$tmp/config/hypr/uq/user.lua"
cat >"$tmp/hypr.lua" <<LUA
require([[$root/config/hypr/base.lua]])
hl.monitor({ output = "", mode = "1280x720", position = "auto", scale = 1 })
hl.config({ misc = { disable_hyprland_logo = true, disable_splash_rendering = true } })
dofile([[$tmp/config/hypr/uq/generated.lua]])
LUA
env XDG_RUNTIME_DIR="$rt" LIBGL_ALWAYS_SOFTWARE=1 UQ_DEV_SESSION=1 Hyprland -c "$tmp/hypr.lua" >"$tmp/hypr.log" 2>&1 &
pids+=($!)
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

# uqd's hyprctl, with a note of each thing it tells hyprsunset.
mkdir -p "$tmp/bin"
real_hyprctl=$(command -v hyprctl)
cat >"$tmp/bin/hyprctl" <<SH
#!/bin/sh
[ "\$1" = hyprsunset ] && echo "\$*" >>"$tmp/sunset.log"
exec "$real_hyprctl" "\$@"
SH
chmod +x "$tmp/bin/hyprctl"
told() { tail -n 1 "$tmp/sunset.log" 2>/dev/null; }

env=(env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" HYPRLAND_INSTANCE_SIGNATURE="$sig"
    DBUS_SESSION_BUS_ADDRESS="unix:path=$tmp/bus" PATH="$tmp/bin:$(dirname "$uqctl"):$PATH"
    HOME="$tmp/home" XDG_CONFIG_HOME="$tmp/config" UQ_DATA_DIR="$tmp/share"
    XDG_STATE_HOME="$tmp/state" XDG_DATA_HOME="$tmp/data" LC_ALL=C.UTF-8 UQ_DEV_SESSION=1)
"${env[@]}" "$uqd" >"$tmp/uqd.log" 2>&1 &
pids+=($!)
bus() { env DBUS_SESSION_BUS_ADDRESS="unix:path=$tmp/bus" busctl --user "$@"; }
for _ in $(seq 1 100); do bus status org.uq.Desktop1 >/dev/null 2>&1 && break; sleep 0.1; done
bus status org.uq.Desktop1 >/dev/null 2>&1 || fail "uqd never came up: $(tail -n 5 "$tmp/uqd.log")"

set_() { # key json : as Settings writes it; prints uqd's refusal
    bus call org.uq.Desktop1 /org/uq/Desktop1 org.uq.Desktop1 SetSetting sss "$1" "$2" settings 2>&1 | grep -v '^$'
    sleep "${3:-1}"
}
opt() { hc getoption "$1" -j | jq -r '.custom // .str // .float // .int // empty' 2>/dev/null; }
errors() { hc configerrors | grep -v '^\s*$'; }
sunset() { hc hyprsunset temperature 2>&1 | tr -d '\n'; }

# ---- the colour filter -------------------------------------------------------------------------
for f in greyscale inverted protanopia deuteranopia tritanopia; do
    set_ a11y.color_filter "\"$f\""
    s=$(opt decoration:screen_shader)
    case $s in *"/shaders/$f.frag") ;; *) check "colour filter $f: screen_shader is '$s'" ;; esac
    [ -s "$s" ] || check "colour filter $f: $s is missing or empty"
    e=$(errors); [ -z "$e" ] || check "colour filter $f: config errors: $e"
    grep -qi "shader.*\(fail\|error\)" "$tmp/hypr.log" && check "colour filter $f: Hyprland's log has a shader error: $(grep -i 'shader.*\(fail\|error\)' "$tmp/hypr.log" | tail -n 2)"
done
echo "  colour filters: $(opt decoration:screen_shader)"
set_ a11y.color_filter '"off"'
s=$(opt decoration:screen_shader)
case $s in ""|"[[EMPTY]]") ;; *) check "colour filter off: screen_shader is still '$s'" ;; esac

# ---- zoom: the saved value, then the shortcuts ---------------------------------------------------
zoom() { hc getoption cursor:zoom_factor -j | jq -r '.float'; }
is() { awk -v a="$1" -v b="$2" 'BEGIN { exit !(a - b < 0.01 && b - a < 0.01) }'; }
set_ a11y.zoom 2
is "$(zoom)" 2 || check "zoom 2: Hyprland has $(zoom)"
set_ a11y.zoom 1
is "$(zoom)" 1 || check "zoom off: Hyprland has $(zoom)"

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
keys() { # "super ctrl" equal
    local m; for m in $1; do send "mod $m down"; done
    send "sleep 60" "key $2" "sleep 60"
    for m in $1; do send "mod $m up"; done
    drain; sleep 0.6
}
keys "super ctrl" equal
z1=$(zoom); awk -v z="$z1" 'BEGIN { exit !(z > 1.01) }' || check "Super+Ctrl+=: zoom is $z1, expected more than 1"
keys "super ctrl" equal
z2=$(zoom); awk -v a="$z1" -v b="$z2" 'BEGIN { exit !(b > a) }' || check "a second Super+Ctrl+=: zoom went from $z1 to $z2"
keys "super ctrl" minus
is "$(zoom)" "$z1" || check "Super+Ctrl+-: zoom is $(zoom), expected $z1"
keys "super ctrl" 0
is "$(zoom)" 1 || check "Super+Ctrl+0: zoom is $(zoom), expected 1"
echo "  zoom shortcuts: 1 -> $z1 -> $z2 -> $z1 -> 1"

# ---- night light ---------------------------------------------------------------------------------
set_ night.schedule '"always"'
set_ night.temperature 3400
set_ night.enabled true 3
t=$(sunset); [ "$t" = 3400 ] || check "night light on: hyprsunset has '$t', expected 3400"
pgrep -x hyprsunset >/dev/null || check "night light on: hyprsunset isn't running"
set_ night.temperature 2800 2
t=$(sunset); [ "$t" = 2800 ] || check "warmer: hyprsunset has '$t', expected 2800"
set_ night.enabled false 2
[ "$(told)" = "hyprsunset identity" ] || check "night light off: uqd last told hyprsunset '$(told)'"
# Hours that can't include now: on by the switch, off by the clock.
h=$(date +%H); from=$(printf '%02d:00' $(( (10#$h + 2) % 24 ))); to=$(printf '%02d:00' $(( (10#$h + 3) % 24 )))
set_ night.schedule '"custom"'; set_ night.from "\"$from\""; set_ night.to "\"$to\""
n=$(wc -l <"$tmp/sunset.log")
set_ night.enabled true 2
[ "$(wc -l <"$tmp/sunset.log")" = "$n" ] || check "outside its hours ($from to $to): uqd told hyprsunset '$(told)'"
set_ night.schedule '"always"' 2
t=$(sunset); [ "$t" = 2800 ] || check "all day again: hyprsunset has '$t', expected 2800"
echo "  night light: 3400, 2800, off, and off outside $from to $to"
grep -q 'NIGHT-001' "$tmp/uqd.log" && check "uqd logged: $(grep 'NIGHT-001' "$tmp/uqd.log" | tail -n 2)"

e=$(errors); [ -z "$e" ] || check "config errors at the end: $e"
[ "$bad" = 0 ] || fail "see above"
echo "PASS: colour filters, zoom and night light"
