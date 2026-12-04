#!/usr/bin/env bash
# The mouse wheel only scrolls (native/uq-wheel): uQ Settings on a real (headless) compositor
# with the KDE desktop style, and a real wheel from a virtual pointer (tests/live/tools/uqinput).
# The page (tests/live/wheel-page) has one of every control the wheel would change: a combo box,
# two sliders, a spin box and a tab bar. With the pointer over each one the wheel is turned, and
# the check is that no control changed and the page moved, as it does beside a control.
#
#   scripts/wheel-live.sh [path/to/uq-settings]
#
# With UQ_WHEEL_UNGUARDED=1 the check is turned round, for a build without the guard: it passes
# when the wheel does change the controls (which shows the test can see the fault). With
# UQ_CAPTURE_DIR set it keeps a screenshot before and after. Exit 0 when it ran and the checks
# held; 77 when this environment can't run it; 1 when a check failed.
set -u
root=$(cd "$(dirname "$0")/.." && pwd)
# shellcheck source=scripts/lib-live.sh
. "$root/scripts/lib-live.sh"

settings=${1:-}
[ -n "$settings" ] || for c in "$root/target/release/uq-settings" "$root/target/debug/uq-settings"; do
    [ -x "$c" ] && { settings=$c; break; }
done
[ -x "$settings" ] || skip "no uq-settings build (cargo build -p uq-settings)"
for bin in sway dbus-run-session gcc wayland-scanner; do
    command -v "$bin" >/dev/null 2>&1 || skip "$bin is not installed"
done
[ -e /usr/lib/qt6/qml/org/kde/desktop/qmldir ] || skip "qqc2-desktop-style is not installed"

tmp=$(mktemp -d /tmp/uqw.XXXXXX)
rt="$tmp/rt"; mkdir -m 700 "$rt"
pids=()
bad=0
trap cleanup EXIT
live_logs=(sway settings)
"$root/tests/live/tools/build-uqinput.sh" "$tmp/uqinput" || skip "uqinput didn't build"

W=1280 H=800
cat >"$tmp/sway.conf" <<CONF
output HEADLESS-1 resolution ${W}x${H}
default_border none
CONF
# A copy of sway: the packaged binary carries a file capability (cap_sys_nice), and a container
# that doesn't grant it (CI) refuses to start it at all. The copy has none and runs anywhere.
cp "$(command -v sway)" "$tmp/sway"
env XDG_RUNTIME_DIR="$rt" WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_LIBINPUT_NO_DEVICES=1 \
    "$tmp/sway" -c "$tmp/sway.conf" >"$tmp/sway.log" 2>&1 &
pids+=($!)
live_wait_wayland
[ -n "$wl" ] || skip "sway didn't start here ($(tail -n 1 "$tmp/sway.log"))"

mkdir -p "$tmp/pages" "$tmp/home"
cp -r "$root/tests/live/wheel-page" "$tmp/pages/wheeltest"
env -u DBUS_SESSION_BUS_ADDRESS HOME="$tmp/home" XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" \
    XDG_STATE_HOME="$tmp/home/state" XDG_CONFIG_HOME="$tmp/home/config" XDG_CACHE_HOME="$tmp/home/cache" \
    QT_QPA_PLATFORM=wayland QT_QUICK_BACKEND=software QT_FORCE_STDERR_LOGGING=1 \
    dbus-run-session -- "$settings" --plugin-dir "$tmp/pages" --page wheeltest >"$tmp/settings.log" 2>&1 &
pids+=($!)
log="$tmp/settings.log"

# at NAME: the last "x y" the page printed for that control (window = screen: no borders).
at() { grep "WHEELTEST at $1 " "$log" | tail -n 1 | awk '{print $(NF-1), $NF}'; }
for _ in $(seq 1 100); do [ -n "$(at gap)" ] && break; sleep 0.2; done
[ -n "$(at gap)" ] || fail "the test page didn't open"
sleep 1
live_start_input "$W" "$H"
shot() { [ -n "${UQ_CAPTURE_DIR:-}" ] && command -v grim >/dev/null 2>&1 || return 0
    mkdir -p "$UQ_CAPTURE_DIR"; env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" grim "$UQ_CAPTURE_DIR/$1.png" 2>/dev/null; }

unguarded=${UQ_WHEEL_UNGUARDED:-0}
shot wheel-before
: >"$tmp/changed"
for name in combo slider spin plainSlider tabs gap; do
    # Back to the top, by the wheel over the gap (which holds nothing to change).
    read -r x y <<<"$(at gap)"
    send "move $x $y" "wheel -40" "sleep 600"; drain
    read -r x y <<<"$(at "$name")"
    y0=$y
    marks=$(grep -c "WHEELTEST changed" "$log")
    send "move $x $y" "sleep 150" "wheel 3" "sleep 900"; drain
    read -r _ y1 <<<"$(at "$name")"
    changed=$(($(grep -c "WHEELTEST changed" "$log") - marks))
    echo "$name: at $x,$y0, after 3 notches at y=$y1, value changes: $changed"
    [ "$changed" -gt 0 ] && echo "$name" >>"$tmp/changed"
    if [ "$name" = gap ] || [ "$unguarded" != 1 ]; then
        [ "$changed" -eq 0 ] || check "the wheel changed $name ($(grep "WHEELTEST changed" "$log" | tail -n 1))"
        [ "$y1" -lt "$y0" ] || check "the page didn't scroll with the pointer over $name"
    fi
done
shot wheel-after
if [ "$unguarded" = 1 ]; then
    [ "$(wc -l <"$tmp/changed")" -ge 4 ] || check "without the guard the wheel should change the controls; changed: $(tr '\n' ' ' <"$tmp/changed")"
fi
[ "$bad" = 0 ] && echo "ok: wheel-live ($([ "$unguarded" = 1 ] && echo "unguarded build: the wheel changes controls" || echo "the wheel only scrolls"))"
exit "$bad"
