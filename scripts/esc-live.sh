#!/usr/bin/env bash
# Esc on popup windows and uQ's close button (shell/windows/WindowButtons.qml), on a real
# (headless) Hyprland with the real shell and a virtual keyboard and pointer (tests/live/tools/
# uqinput). The windows are tests/live/fixtures/esc-win.qml; the Escape bind is the one uqd
# renders (crates/uq-core/src/lua/esc.lua).
#
#   scripts/esc-live.sh
#
# A dialog that closes itself on Esc gets no hint; one that ignores Esc gets the hint and a second
# Esc closes it; a second Esc too late only shows the hint again; an Esc an open menu used doesn't
# close the dialog under it; a lone window and a dialog behind the launcher are left alone; uQ's
# close button sits on Qt windows that draw none and a click on it closes the window; Hyprland's own
# boxes, which Hyprland won't let anyone close, get none.
# Exit 77 = skipped.
set -u
root=$(cd "$(dirname "$0")/.." && pwd)
# shellcheck source=scripts/lib-live.sh
. "$root/scripts/lib-live.sh"

for bin in Hyprland hyprctl qs dbus-daemon jq socat gcc wayland-scanner; do
    command -v "$bin" >/dev/null 2>&1 || skip "$bin is not installed"
done
ls /dev/dri/card* >/dev/null 2>&1 || skip "no DRM device"
qmlbin=$(command -v qml6 || command -v qml) || skip "qml6 is not installed"
uqctl=${UQCTL:-$root/target/debug/uqctl}
[ -x "$uqctl" ] || skip "no uqctl binary"

tmp=$(mktemp -d /tmp/uqe.XXXXXX)
rt="$tmp/rt"; mkdir -m 700 "$rt"
pids=()
trap cleanup EXIT
"$root/tests/live/tools/build-uqinput.sh" "$tmp/uqinput" || skip "uqinput didn't build"
mkdir -p "$tmp/state/uq"

dbus-daemon --session --address="unix:path=$tmp/bus" --nofork --nopidfile >"$tmp/dbus.log" 2>&1 &
pids+=($!)
cat >"$tmp/hypr.lua" <<LUA
require([[$root/config/hypr/base.lua]])
dofile([[$root/crates/uq-core/src/lua/esc.lua]])
hl.monitor({ output = "", mode = "1280x720", position = "auto", scale = 1 })
hl.config({ misc = { disable_hyprland_logo = true, disable_splash_rendering = true } })
LUA
env XDG_RUNTIME_DIR="$rt" LIBGL_ALWAYS_SOFTWARE=1 UQ_DEV_SESSION=1 Hyprland -c "$tmp/hypr.lua" >"$tmp/hypr.log" 2>&1 &
pids+=($!)
live_wait_hypr
[ -n "$sig" ] || skip "Hyprland never opened its socket"
live_wait_wayland
[ -n "$wl" ] || skip "no Wayland socket"
[ -n "$(hc monitors -j | jq -r '.[0].name // empty')" ] || hc output create headless >/dev/null 2>&1
sleep 0.5
echo "hyprland: $(hc version -j | jq -r '.tag // .version')"
hc configerrors | grep -v '^\s*$' | sed 's/^/config error: /'

shell_env=(env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" HYPRLAND_INSTANCE_SIGNATURE="$sig"
    DBUS_SESSION_BUS_ADDRESS="unix:path=$tmp/bus" PATH="$(dirname "$uqctl"):$PATH"
    XDG_STATE_HOME="$tmp/state" QT_QPA_PLATFORM=wayland LC_ALL=C.UTF-8)
"${shell_env[@]}" qs -p "$root/shell" --no-duplicate >"$tmp/qs.log" 2>&1 &
pids+=($!)
for _ in $(seq 1 50); do hc layers -j | grep -q uq-bar && break; sleep 0.2; done
hc layers -j | grep -q uq-bar || fail "the bar never appeared"
for _ in $(seq 1 15); do
    a=$(clients | jq -r '.[] | select(.class | test("hyprland")) | .address' | head -n1)
    [ -n "$a" ] && { hc dispatch "hl.dsp.window.close({ window = \"address:$a\" })" >/dev/null; sleep 0.5; break; }
    sleep 0.2
done

cap=${UQ_CAPTURE_DIR:-}
still() { [ -n "$cap" ] && command -v grim >/dev/null && { mkdir -p "$cap"; env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" grim "$cap/esc-$1.png" 2>/dev/null; }; }
live_start_input 1280 720
bad=0
key() { send "key $1" "sleep 60"; drain; sleep "${2:-0.6}"; }
click() { send "move $1 $2" "sleep 250" "button 272 down" "sleep 80" "button 272 up" "sleep 700"; drain; }
is_open() { [ -n "$(addr_of "$1")" ]; }
hints() { grep -c "uq-esc: hint" "$tmp/qs.log"; }
expect_open() { if is_open "$1"; then echo "ok: $2: $1 is open"; else check "$2: $1 closed"; fi; }
expect_closed() { if is_open "$1"; then check "$2: $1 is still open"; still "fail-$1"; else echo "ok: $2: $1 closed"; fi; }
expect_hints() { local n; n=$(hints); if [ "$n" = "$1" ]; then echo "ok: $2: $n hints"; else check "$2: $n hints, not $1"; fi; }

env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" QT_QPA_PLATFORM=wayland QT_FORCE_STDERR_LOGGING=1 LC_ALL=C.UTF-8 \
    "$qmlbin" "$root/tests/live/fixtures/esc-win.qml" -- e >"$tmp/win.log" 2>&1 &
pids+=($!)
for _ in $(seq 1 80); do is_open e && break; sleep 0.1; done
is_open e || fail "the test window never opened ($(tail -n 3 "$tmp/win.log"))"
sleep 1

# A window on its own is no popup: Esc leaves it alone, whether tiled or floating.
key Escape 0.8
expect_open e "lone window"
expect_hints 0 "lone window"

# A dialog that closes itself on Esc: no hint, nothing for uQ to do.
key F5 1; is_open e-polite || fail "the polite dialog never opened"
key Escape 0.8
expect_closed e-polite "polite dialog, one Esc"
expect_hints 0 "polite dialog"

# A dialog that ignores Esc: the first Esc shows the hint, the second closes it.
key F6 1; is_open e-deaf || fail "the deaf dialog never opened"
key Escape 0.45
still "hint"
expect_open e-deaf "deaf dialog, first Esc"
expect_hints 1 "deaf dialog, first Esc"
key Escape 0.8
expect_closed e-deaf "deaf dialog, second Esc"
expect_open e "deaf dialog closed"

# Too late: the second Esc after the hint has gone only shows the hint again.
key F6 1
key Escape 2.2
key Escape 0.5
expect_open e-deaf "second Esc too late"
expect_hints 3 "second Esc too late"
key Escape 0.8
expect_closed e-deaf "third Esc in time"

# The launcher over a dialog that ignores Esc: Esc closes the launcher, never the dialog.
key F7 1; is_open e-tool || fail "the second window never opened"
send "mod super down" "sleep 60" "key space" "sleep 60" "mod super up"; drain; sleep 1
if hc layers -j | grep -q uq-lookseedo; then echo "ok: the launcher is open"; else check "the launcher never opened"; fi
key Escape 0.8
if hc layers -j | grep -q uq-lookseedo; then check "Esc left the launcher open"; fi
expect_open e-tool "Esc in the launcher"
expect_hints 3 "Esc in the launcher"
# The launcher gone, the next Esc is the window's again: it ignores it, so the hint shows.
key Escape 0.8
expect_open e-tool "Esc after the launcher"
expect_hints 4 "Esc after the launcher"
sleep 1.6

# uQ's close button: a floating Qt window draws none, so uQ adds one; a click closes the window.
sleep 0.5
if hc layers -j | grep -q uq-winbuttons; then echo "ok: close button layer is up"; else check "no close button layer"; fi
still "button"
is_open e-tool || { key F7 1; }
read -r bx by < <(clients | jq -r '.[] | select(.title == "e-tool") | "\(.at[0] + .size[0] - 6 - 13) \(.at[1] + 6 + 13)"')
click "$bx" "$by"
expect_closed e-tool "close button"

# An Esc the dialog's menu used: the menu closes, the dialog stays.
key F8 1.4; is_open e-menu-host || fail "the menu dialog never opened"
grep -q "open menu" "$tmp/win.log" || check "the menu never opened"
key Escape 2.2
expect_open e-menu-host "Esc taken by the menu"
key Escape 0.8
expect_closed e-menu-host "the dialog's own Esc"

# Hyprland's own "not responding" box: Hyprland refuses to close it, so it gets no close button.
if command -v hyprland-dialog >/dev/null 2>&1; then
    key F7 1; is_open e-tool || fail "the second window never opened"
    win_pid=$(clients | jq -r '.[] | select(.title == "e-tool") | .pid')
    kill -STOP "$win_pid"
    box=""
    for _ in $(seq 1 120); do
        box=$(clients | jq -c --argjson p "$win_pid" '[.[] | select(.pid != $p)][0] // empty')
        [ -n "$box" ] && break; sleep 0.25
    done
    sleep 1.5
    still "not-responding"
    if [ -z "$box" ]; then check "Hyprland never showed its not-responding box"
    else
        echo "box: $(jq -c '{class, title, floating, size}' <<<"$box")"
        read -r bx by < <(clients | jq -r --arg a "$(jq -r .address <<<"$box")" '.[] | select(.address == $a) | "\(.at[0] + .size[0] - 6 - 13) \(.at[1] + 6 + 13)"')
        click "$bx" "$by"
        if grep -q "uq-esc: close $(jq -r .address <<<"$box")" "$tmp/qs.log"; then check "Hyprland's own box has uQ's close button"
        else echo "ok: Hyprland's own box has no close button"; fi
    fi
    kill -CONT "$win_pid"
fi

[ "$bad" = 0 ] && echo "esc-live: all passed"
exit "$bad"
