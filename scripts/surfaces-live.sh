#!/usr/bin/env bash
# The keyboard for the shell surfaces that focus-live.sh, dialog-focus-live.sh and popups-live.sh
# don't open: the desktop's right-click menu, the screenshot area picker and kyko's F12 drop-down
# (when kyko is installed). On a real (headless) Hyprland with the real shell and uQ's base.lua,
# driven by a virtual keyboard and pointer (tests/live/tools/uqinput). For each one: while a
# window has the keyboard, the surface opens; keys typed at once go to it and never to the window
# (wherever the pointer rests, also a second later); Esc (or F12) closes it; and the keyboard is
# back with the window. The lock screen is scripts/lock-live.sh.
#
#   scripts/surfaces-live.sh
#
# Exit 0 when it ran and the checks held; 77 when this environment can't run it; 1 when a check
# failed. With UQ_CAPTURE_DIR set it keeps a screenshot of each step.
set -u
root=$(cd "$(dirname "$0")/.." && pwd)
# shellcheck source=scripts/lib-live.sh
. "$root/scripts/lib-live.sh"

for bin in Hyprland hyprctl qs dbus-daemon jq gcc wayland-scanner; do
    command -v "$bin" >/dev/null 2>&1 || skip "$bin is not installed"
done
ls /dev/dri/card* >/dev/null 2>&1 || skip "no DRM device"
qmlbin=$(command -v qml6 || command -v qml) || skip "qml6 is not installed"
uqctl=${UQCTL:-$root/target/debug/uqctl}
[ -x "$uqctl" ] || skip "no uqctl binary"

tmp=$(mktemp -d /tmp/uqsf.XXXXXX)
rt="$tmp/rt"; mkdir -m 700 "$rt"
pids=()
trap cleanup EXIT

"$root/tests/live/tools/build-uqinput.sh" "$tmp/uqinput" || skip "uqinput didn't build"
mkdir -p "$tmp/state/uq" "$tmp/home"

dbus-daemon --session --address="unix:path=$tmp/bus" --nofork --nopidfile >"$tmp/dbus.log" 2>&1 &
pids+=($!)
cat >"$tmp/hypr.lua" <<LUA
require([[$root/config/hypr/base.lua]])
hl.monitor({ output = "", mode = "1280x720", position = "auto", scale = 1 })
hl.config({ misc = { disable_hyprland_logo = true, disable_splash_rendering = true } })
LUA
env XDG_RUNTIME_DIR="$rt" LIBGL_ALWAYS_SOFTWARE=1 UQ_DEV_SESSION=1 HOME="$tmp/home" DBUS_SESSION_BUS_ADDRESS="unix:path=$tmp/bus" \
    Hyprland -c "$tmp/hypr.lua" >"$tmp/hypr.log" 2>&1 &
pids+=($!)
live_wait_hypr
[ -n "$sig" ] || skip "Hyprland never opened its socket"
live_wait_wayland
[ -n "$wl" ] || skip "no Wayland socket"
[ -n "$(hc monitors -j | jq -r '.[0].name // empty')" ] || hc output create headless >/dev/null 2>&1
sleep 0.5
echo "hyprland: $(hc version -j | jq -r '.tag // .version')"

shell_env=(env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" HYPRLAND_INSTANCE_SIGNATURE="$sig"
    DBUS_SESSION_BUS_ADDRESS="unix:path=$tmp/bus" PATH="$(dirname "$uqctl"):$PATH" HOME="$tmp/home"
    XDG_STATE_HOME="$tmp/state" QT_QPA_PLATFORM=wayland LC_ALL=C.UTF-8)
# What base.lua does at login (UQ_DEV_SESSION skips it): programs the bus starts on demand, like
# kyko's drop-down on the first F12, get the display.
"${shell_env[@]}" dbus-update-activation-environment XDG_RUNTIME_DIR WAYLAND_DISPLAY \
    HYPRLAND_INSTANCE_SIGNATURE HOME XDG_STATE_HOME QT_QPA_PLATFORM LC_ALL >/dev/null 2>&1
"${shell_env[@]}" qs -p "$root/shell" --no-duplicate >"$tmp/qs.log" 2>&1 &
pids+=($!)
for _ in $(seq 1 50); do hc layers -j | grep -q uq-bar && break; sleep 0.2; done
hc layers -j | grep -q uq-bar || fail "the bar never appeared"
for _ in $(seq 1 15); do
    a=$(hc clients -j | jq -r '.[] | select(.class | test("hyprland")) | .address' | head -n1)
    [ -n "$a" ] && { hc dispatch "hl.dsp.window.close({ window = \"address:$a\" })" >/dev/null; sleep 0.5; break; }
    sleep 0.2
done

cap=${UQ_CAPTURE_DIR:-}
still() { [ -n "$cap" ] && command -v grim >/dev/null 2>&1 && { mkdir -p "$cap"; env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" grim "$cap/surfaces-$1.png" 2>/dev/null; }; }
live_start_input 1280 720
bad=0
settle() { sleep "${1:-0.7}"; }
layer() { hc layers -j | jq -e --arg n "$1" '[.. | objects | select(.namespace? == $n)] | length > 0' >/dev/null; }
wait_layer() { # wait_layer NAME 1|0
    for _ in $(seq 1 25); do
        if layer "$1"; then [ "$2" = 1 ] && return 0; else [ "$2" = 0 ] && return 0; fi
        sleep 0.2
    done
    return 1
}
typed() { grep -q "w1:.*$1" "$tmp/w1.log"; }
# The window keeps the keyboard: it logs "qml: w1:<text>" as its field changes.
words=0
back() {
    words=$((words + 1)); local w="zqb${words}x"
    send "type $w" "sleep 400"; drain
    typed "$w" && echo "ok: $1: the window has the keyboard again" || { check "$1: the window did not get the keyboard back"; still "fail-$words"; }
}
# Keys typed while a surface is up must not reach the window.
kept() {
    words=$((words + 1)); local w="zqk${words}x"
    send "type $w" "sleep 400"; drain
    typed "$w" && { check "$1: typing went to the window behind it"; still "fail-$words"; } || echo "ok: $1: the window got none of it"
}

env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" QT_QPA_PLATFORM=wayland QT_FORCE_STDERR_LOGGING=1 LC_ALL=C.UTF-8 \
    "$qmlbin" "$root/tests/live/fixtures/focus-win.qml" -- w1 >"$tmp/w1.log" 2>&1 &
pids+=($!)
for _ in $(seq 1 60); do [ -n "$(addr_of w1)" ] && break; sleep 0.2; done
[ -n "$(addr_of w1)" ] || fail "the test window never opened"
settle 1
# Float it (Super+V), so there is desktop to right-click beside it.
send "mod super down" "sleep 60" "key v" "sleep 60" "mod super up"; drain; settle
read -r wx wy ww wh < <(clients | jq -r '.[] | select(.title == "w1") | "\(.at[0]) \(.at[1]) \(.size[0]) \(.size[1])"')
echo "w1 at $wx,$wy ${ww}x${wh}"
send "move $((wx + ww / 2)) $((wy + wh / 2))" "sleep 200" "button 272 down" "sleep 80" "button 272 up"; drain; settle
back "start"

# --- the desktop's right-click menu --------------------------------------------------------------
send "move 40 690" "sleep 200" "button 273 down" "sleep 80" "button 273 up" "sleep 700"; drain
if wait_layer uq-desktop-menu 1; then
    still 1-desktop-menu
    kept "desktop menu"
    send "key Down" "sleep 200" "key Escape" "sleep 600"; drain
    wait_layer uq-desktop-menu 0 && echo "ok: desktop menu: Esc closed it" || check "desktop menu: Esc did not close it, so it never had the keyboard"
    # The click was on the desktop, so no window was clicked: the one used before has the keys.
    back "desktop menu closed"
else
    check "a right-click on the desktop opened no menu"
fi

# --- the screenshot area picker, with the pointer resting on the window --------------------------
send "move $((wx + ww / 2)) $((wy + wh / 2))" "sleep 200"; drain
"${shell_env[@]}" timeout 10 qs ipc -p "$root/shell" call areapick open shot >/dev/null 2>&1
if wait_layer uq-areapick 1; then
    settle 0.5; still 2-area-picker
    kept "area picker"
    settle 1; kept "area picker, a second later"
    send "key Escape" "sleep 600"; drain
    wait_layer uq-areapick 0 && echo "ok: area picker: Esc closed it" || check "area picker: Esc did not close it"
    back "area picker closed"
else
    check "the area picker never opened"
fi

# --- kyko's F12 drop-down, with the pointer resting on the window --------------------------------
if command -v kyko >/dev/null 2>&1; then
    send "move $((wx + ww / 2)) $((wy + wh / 2))" "sleep 200"; drain
    # Start the drop-down once from here, so its log is ours and its first start is out of the way.
    "${shell_env[@]}" kyko toggle >"$tmp/kyko.log" 2>&1 &
    pids+=($!)
    for _ in $(seq 1 60); do layer kyko && break; sleep 0.25; done
    layer kyko || { tail -n 20 "$tmp/kyko.log" "$tmp/dbus.log" | sed 's/^/    kyko: /'; fail "kyko's drop-down never appeared"; }
    settle 1; "${shell_env[@]}" kyko toggle >/dev/null 2>&1; wait_layer kyko 0 || check "kyko toggle did not hide it"
    back "kyko's first start"
    for round in 1 2; do
        send "key F12" "sleep 300"; drain
        wait_layer kyko 1 || { sleep 4; wait_layer kyko 1; } || { check "F12 opened no drop-down (round $round)"; break; }
        settle 1.2; still "3-kyko-$round"
        # A command typed at once, after the drop-down has had the keyboard a moment: it runs in
        # kyko's shell (the file appears), and the window gets none of it.
        send "type touch $tmp/kyko-got-$round" "key Return" "sleep 1500"; drain
        [ -e "$tmp/kyko-got-$round" ] && echo "ok: kyko (round $round): the drop-down's terminal has the keyboard" \
            || { check "kyko (round $round): what was typed never ran in the drop-down"; still "fail-kyko-$round"; }
        typed "kyko-got-$round" && check "kyko (round $round): typing went to the window under the pointer"
        send "key F12" "sleep 800"; drain
        wait_layer kyko 0 || check "kyko (round $round): F12 did not hide the drop-down"
        back "kyko hidden (round $round)"
    done
else
    echo "note: kyko is not installed, its drop-down is not checked"
fi

errs='TypeError|ReferenceError|is not a type|Cannot read property|is not a function'
grep -qE "$errs" "$tmp/qs.log" && { grep -E "$errs" "$tmp/qs.log" | head -n 10; check "QML errors"; }
echo "--- qs.log (tail)"; tail -n 8 "$tmp/qs.log"
[ "$bad" = 0 ] && echo "surfaces-live: all checks held"
exit "$bad"
