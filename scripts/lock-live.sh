#!/usr/bin/env bash
# The lock screen's keyboard on a real (headless) compositor with the real uq-lock (lock/), driven
# by a virtual keyboard (tests/live/tools/uqinput): while a window has the keyboard, the screen
# locks; what is typed then goes to the lock's password field and never to the window; a wrong
# password is refused and the field keeps the keyboard for another go; the right one unlocks, and
# the keyboard is back with the window.
#
#   UQ_LIVE_PASSWORD=<this user's password> scripts/lock-live.sh
#
# Needs PAM's /etc/pam.d/uq-lock (packaging/pam/uq-lock) and this user's password: CI's container
# sets both up (scripts/smoke-in-container.sh). Runs on Hyprland where there is a DRM device and
# on sway's headless backend where there isn't. With UQ_CAPTURE_DIR set it keeps a screenshot of
# each step. Exit 0 when it ran and the checks held; 77 when this environment can't run it; 1 when
# a check failed.
set -u
root=$(cd "$(dirname "$0")/.." && pwd)
# shellcheck source=scripts/lib-live.sh
. "$root/scripts/lib-live.sh"

pass=${UQ_LIVE_PASSWORD:-}
[ -n "$pass" ] || skip "UQ_LIVE_PASSWORD is not set (this user's password, for the unlock)"
[ -f /etc/pam.d/uq-lock ] || skip "no /etc/pam.d/uq-lock"
for bin in qs dbus-daemon jq gcc wayland-scanner; do
    command -v "$bin" >/dev/null 2>&1 || skip "$bin is not installed"
done
qmlbin=$(command -v qml6 || command -v qml) || skip "qml6 is not installed"
comp=Hyprland
if ! ls /dev/dri/card* >/dev/null 2>&1 || ! command -v Hyprland >/dev/null 2>&1; then
    command -v sway >/dev/null 2>&1 || skip "no DRM device for Hyprland, and no sway"
    comp=sway
fi

tmp=$(mktemp -d /tmp/uqlk.XXXXXX)
rt="$tmp/rt"; mkdir -m 700 "$rt"
pids=()
trap cleanup EXIT
live_logs=(comp lock)

"$root/tests/live/tools/build-uqinput.sh" "$tmp/uqinput" || skip "uqinput didn't build"

dbus-daemon --session --address="unix:path=$tmp/bus" --nofork --nopidfile >"$tmp/dbus.log" 2>&1 &
pids+=($!)
if [ "$comp" = Hyprland ]; then
    cat >"$tmp/hypr.lua" <<LUA
require([[$root/config/hypr/base.lua]])
hl.monitor({ output = "", mode = "1280x720", position = "auto", scale = 1 })
hl.config({ misc = { disable_hyprland_logo = true, disable_splash_rendering = true } })
LUA
    env XDG_RUNTIME_DIR="$rt" LIBGL_ALWAYS_SOFTWARE=1 UQ_DEV_SESSION=1 Hyprland -c "$tmp/hypr.lua" >"$tmp/comp.log" 2>&1 &
else
    echo 'output HEADLESS-1 resolution 1280x720 bg #20242c solid_color' >"$tmp/sway.conf"
    env XDG_RUNTIME_DIR="$rt" WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_LIBINPUT_NO_DEVICES=1 \
        sway -c "$tmp/sway.conf" >"$tmp/comp.log" 2>&1 &
fi
pids+=($!)
live_wait_wayland
[ -n "$wl" ] || skip "$comp opened no Wayland socket"
if [ "$comp" = Hyprland ]; then
    live_wait_hypr
    [ -n "$sig" ] || skip "Hyprland never opened its socket"
    [ -n "$(hc monitors -j | jq -r '.[0].name // empty')" ] || hc output create headless >/dev/null 2>&1
fi
sleep 0.5

cap=${UQ_CAPTURE_DIR:-}
still() { [ -n "$cap" ] && command -v grim >/dev/null 2>&1 && { mkdir -p "$cap"; env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" grim "$cap/lock-$1.png" 2>/dev/null; }; }

# The window that has the keyboard before the lock: it logs "qml: w1:<text>" as its field changes.
env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" QT_QPA_PLATFORM=wayland QT_FORCE_STDERR_LOGGING=1 LC_ALL=C.UTF-8 \
    "$qmlbin" "$root/tests/live/fixtures/focus-win.qml" -- w1 >"$tmp/w1.log" 2>&1 &
pids+=($!)
live_start_input 1280 720
bad=0
typed() { grep -q "w1:.*$1" "$tmp/w1.log"; }
for _ in $(seq 1 100); do
    send "type a" "sleep 150"; drain
    typed a && break
done
typed a || fail "the test window never got the keyboard ($(tail -n 3 "$tmp/w1.log"))"
if [ "$comp" = Hyprland ]; then
    # Hyprland's own first-run notice is a floating window: close it, and give w1 the keyboard.
    for _ in $(seq 1 10); do
        n=$(hc clients -j | jq -r '.[] | select(.class | test("hyprland")) | .address' | head -n1)
        [ -n "$n" ] && { hc dispatch "hl.dsp.window.close({ window = \"address:$n\" })" >/dev/null; sleep 0.5; break; }
        sleep 0.2
    done
    a=$(hc clients -j | jq -r '.[] | select(.title == "w1") | .address')
    hc dispatch "hl.dsp.focus({ window = \"address:$a\" })" >/dev/null; sleep 0.3
fi
# The pointer rests off the window (on the bar's strip), as it often does when you walk away: on
# unlocking, the keyboard must still go back to the window that had it, not to what is under it.
send "move 640 8" "sleep 200"; drain
send "type b" "sleep 200"; drain
typed ab || fail "the test window lost the keyboard before the lock ($(tail -n 3 "$tmp/w1.log"))"
echo "ok: the window has the keyboard"

# --- lock ----------------------------------------------------------------------------------------
env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" HYPRLAND_INSTANCE_SIGNATURE="${sig:-}" \
    DBUS_SESSION_BUS_ADDRESS="unix:path=$tmp/bus" QT_QPA_PLATFORM=wayland LC_ALL=C.UTF-8 \
    XDG_STATE_HOME="$tmp/state" qs -p "$root/lock" >"$tmp/lock.log" 2>&1 &
lockpid=$!; pids+=($lockpid)
sleep 2.5
kill -0 "$lockpid" 2>/dev/null || fail "uq-lock exited before it locked"
still 1-locked

# Typed straight after locking, without a click: the field has the keyboard, the window doesn't.
send "type zqlocked" "sleep 400"; drain
typed zqlocked && check "typing on the lock screen reached the window behind it"
still 2-typed
# Clear it, then a wrong password: refused, and the field keeps the keyboard.
send "mod ctrl down" "key a" "mod ctrl up" "key BackSpace" "type not-the-password" "key Return" "sleep 4500"; drain
still 3-wrong
grep -q 'uq-lock: password' "$tmp/lock.log" && echo "ok: Enter in the field ran a password check" \
    || check "Enter on the lock screen ran no password check, so the field never had the keyboard"
kill -0 "$lockpid" 2>/dev/null && echo "ok: a wrong password leaves the screen locked" \
    || check "uq-lock ended after a wrong password"
# The right one, typed without a click: the field still has the keyboard after the failure.
send "type $pass" "key Return" "sleep 300"; drain
for _ in $(seq 1 40); do kill -0 "$lockpid" 2>/dev/null || break; sleep 0.25; done
if kill -0 "$lockpid" 2>/dev/null; then
    check "the right password, typed after a wrong one, did not unlock (the field lost the keyboard?)"
    still 4-still-locked
else
    wait "$lockpid"; rc=$?
    [ "$rc" = 0 ] && echo "ok: the right password unlocked" || check "uq-lock exited $rc, not 0"
    # The keyboard is back with the window.
    sleep 0.8
    send "type zqback" "sleep 400"; drain
    if typed zqback; then echo "ok: after unlocking, the window has the keyboard again"
    else
        check "after unlocking, typing did not reach the window"
        if [ "$comp" = Hyprland ]; then
            echo "    active window: $(hc activewindow -j | jq -c '{title, address, focusHistoryID}')"
            echo "    cursor: $(hc cursorpos)"
            a=$(hc clients -j | jq -r '.[] | select(.title == "w1") | .address')
            hc dispatch "hl.dsp.focus({ window = \"address:$a\" })" >/dev/null; sleep 0.5
            send "type zqrefocus" "sleep 400"; drain
            typed zqrefocus && echo "    after focusing w1 by address it has the keyboard" || echo "    focusing w1 by address did not help"
        fi
    fi
    still 4-unlocked
fi
typed "$pass" && check "the password reached the window"

echo "--- lock.log (tail)"; grep -v -e '^\s*$' "$tmp/lock.log" | tail -n 8
[ "$bad" = 0 ] && echo "lock-live: all checks held ($comp)"
exit "$bad"
