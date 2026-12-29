#!/usr/bin/env bash
# The desktop from the keyboard alone (shell/input/, crates/uq-core/src/lua/input.lua), on a real
# (headless) Hyprland with the real shell and a virtual keyboard (tests/live/tools/uqinput). The
# windows are tests/live/fixtures/focus-win.qml, which print what is typed into them, so "who has
# the keyboard" is asked by typing a word.
#
#   scripts/input-live.sh
#
# Alt+Tab shows the switcher while Alt is held and picks the window when Alt comes up; Tab again
# goes one further; Esc closes it and keeps the window. Super+R moves and resizes the focused
# window with the arrow keys until Enter, and the arrows are the window's again after. Super+B
# takes the keyboard to the bar until Esc. Alt+Space opens the window's menu and Esc closes it; its
# Close, End task and Minimise do what they say.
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

tmp=$(mktemp -d /tmp/uqi.XXXXXX)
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
-- The longest key repeat delay: on a slow machine one press could count as several.
hl.config({ input = { repeat_delay = 2000 }, misc = { disable_hyprland_logo = true, disable_splash_rendering = true }, debug = { disable_logs = false } })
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
still() { [ -n "$cap" ] && command -v grim >/dev/null && { mkdir -p "$cap"; env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" grim "$cap/input-$1.png" 2>/dev/null; }; }
live_start_input 1280 720
bad=0

active() { hc activewindow -j | jq -r '.title // ""'; }
layer() { hc layers -j | grep -q "\"$1\""; }
submap() { hc submap 2>/dev/null | tr -d '[:space:]'; }
key() { send "key $1" "sleep 60"; drain; sleep "${2:-0.5}"; }
# chord "alt shift" Tab: hold the modifiers, press the key, let them go.
chord() {
    local m; for m in $1; do send "mod $m down"; done
    send "sleep 60" "key $2" "sleep 60"
    for m in $1; do send "mod $m up"; done
    drain; sleep "${3:-0.6}"
}
open_win() {
    env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" QT_QPA_PLATFORM=wayland QT_FORCE_STDERR_LOGGING=1 LC_ALL=C.UTF-8 \
        "$qmlbin" "$root/tests/live/fixtures/focus-win.qml" -- "$1" >"$tmp/w-$1.log" 2>&1 &
    pids+=($!)
    for _ in $(seq 1 80); do [ -n "$(addr_of "$1")" ] && { sleep 0.8; return 0; }; sleep 0.1; done
    fail "$1 never opened ($(tail -n 3 "$tmp/w-$1.log"))"
}
# Who has the keyboard: type a word nobody has typed yet and name the field that got it. Sets
# `holder`; never call it inside $(...), where the word count would not move on.
words=0
who() {
    words=$((words + 1)); local w="q${words}z"
    send "type $w" "sleep 350"; drain
    holder=$(grep -ho "qml: [a-z0-9-]*:[^ ]*$w" "$tmp"/w-*.log 2>/dev/null | head -n1 | sed 's/^qml: //; s/:.*//')
    holder=${holder:-nobody}
}
layers_now() { hc layers -j | jq -c '[.. | objects | select(.namespace?) | .namespace] | unique'; }
expect_keys() {
    who; local got=$holder
    if [ "$got" = "$1" ]; then echo "ok: $2: $1 has the keyboard"
    else check "$2: $got has the keyboard, not $1 (active: '$(active)', layers: $(layers_now))"; still "fail-$words"; fi
}
expect_active() { local got; got=$(active); if [ "$got" = "$1" ]; then echo "ok: $2: $1 is active"; else check "$2: '$got' is active, not $1"; still "fail-active-$1"; fi; }

open_win a; open_win b; open_win c
expect_active c "three windows"

# Alt+Tab: the switcher while Alt is held, the window before when Alt comes up.
send "mod alt down" "sleep 60" "key Tab"; drain; sleep 0.6
if layer uq-switcher; then echo "ok: Alt+Tab shows the switcher"; else check "Alt+Tab showed no switcher"; fi
still switcher
send "mod alt up"; drain; sleep 0.7
expect_active b "Alt+Tab once"
layer uq-switcher && check "the switcher stayed up after Alt"
expect_keys b "Alt+Tab once"

# Tab twice while Alt is held: one further back.
send "mod alt down" "sleep 60" "key Tab" "sleep 200" "key Tab" "sleep 200" "mod alt up"; drain; sleep 0.7
expect_active a "Alt+Tab twice"
# Alt+Shift+Tab goes the other way round: the last window in the list.
chord "alt shift" Tab 0.8
expect_active c "Alt+Shift+Tab"

# Esc while Alt is held: nothing changes.
send "mod alt down" "sleep 60" "key Tab" "sleep 300" "key Escape" "sleep 200" "mod alt up"; drain; sleep 0.7
expect_active c "Alt+Tab then Esc"
expect_keys c "Alt+Tab then Esc"
layer uq-switcher && check "Esc left the switcher up"

# Super+R: the arrow keys move the window (floated here) until Enter.
chord super v 0.8
t=$(active)
expect_keys "$t" "floated"
geo() { clients | jq -r --arg t "$t" ".[] | select(.title == \$t) | $1"; }
x0=$(geo '.at[0]'); h0=$(geo '.size[1]')
chord super r 0.6
[ "$(submap)" = uq_arrange ] && echo "ok: Super+R starts arranging" || check "Super+R: submap is '$(submap)'"
layer uq-arrange && echo "ok: the arrange panel is up" || check "no arrange panel"
still arrange
key Right 0.25; key Right 0.25; key Right 0.4
x1=$(geo '.at[0]')
[ "$((x1 - x0))" = 120 ] && echo "ok: three Rights moved it 120" || check "three Rights moved it $((x1 - x0)), not 120"
key Tab 0.3; key Down 0.5
h1=$(geo '.size[1]')
[ "$((h1 - h0))" = 40 ] && echo "ok: Tab then Down made it 40 taller" || check "Tab then Down: height changed by $((h1 - h0)), not 40"
key Return 0.6
[ -z "$(submap)" ] || [ "$(submap)" = default ] && echo "ok: Enter ends arranging" || check "Enter: submap is still '$(submap)'"
layer uq-arrange && check "the arrange panel stayed up"
expect_keys "$t" "after arranging"

# Super+B: the bar takes the keyboard until Esc.
chord super b 0.8
still bar
who; got=$holder; [ "$got" = nobody ] && echo "ok: Super+B: the bar has the keyboard" || check "Super+B: $got still got the typing (layers: $(layers_now))"
key Escape 0.6
expect_keys "$t" "Esc leaves the bar"

# Alt+Space: the window's menu has the keyboard until Esc.
chord alt space 0.9
still menu
who; got=$holder; [ "$got" = nobody ] && echo "ok: Alt+Space: the menu has the keyboard" || check "Alt+Space: $got still got the typing (layers: $(layers_now))"
key Escape 0.7
expect_keys "$t" "Esc closes the menu"

# What the menu's rows do. Up from the first row goes round to the last (the Island Menu), then End
# task, then Close.
menu_up() { layer uq-bar-popup; }
gone() { for _ in $(seq 1 30); do [ -z "$(addr_of "$1")" ] && return 0; sleep 0.1; done; return 1; }
chord alt space 0.9
key Up 0.2; key Up 0.2; key Up 0.3
still menu-close
key Return 1
gone "$t" && echo "ok: the menu's Close closes the window" || check "the menu's Close left $t open"
if menu_up; then check "the menu stayed up after Close"; key Escape 0.5; fi
t=$(active)
chord alt space 0.9
key Up 0.2; key Up 0.3; key Return 0.4
still menu-end-task
key Return 1
[ -n "$t" ] && gone "$t" && echo "ok: the menu's End task ends the app" || check "the menu's End task left '$t' open"
if menu_up; then check "the menu stayed up after End task"; key Escape 0.5; fi
t=$(active)
chord alt space 0.9
key Return 1
[ "$(clients | jq -r --arg t "$t" '.[] | select(.title == $t) | .workspace.name')" = special:minimized ] \
    && echo "ok: the menu's Minimise minimises the window" || check "the menu's Minimise left '$t' where it was"
if menu_up; then check "the menu stayed up after Minimise"; key Escape 0.5; fi
errs=$(grep -E 'TypeError|ReferenceError' "$tmp/qs.log" | sort -u | head -n 10)
[ -z "$errs" ] || check "QML errors: $errs"

if [ "$bad" != 0 ]; then
    grep -h "uq-input\|uq\[" "$tmp/qs.log" | tail -n 40 | sed 's/^/    shell: /'
    echo "    pointer: $(hc cursorpos)"
    find "$rt/hypr" -name 'hyprland.log' -exec grep -iE "focus|layer|keyboard" {} + 2>/dev/null | tail -n 80 | cut -c1-200 | sed 's/^/    hyprland: /'
fi
[ "$bad" = 0 ] && echo "input-live: all passed"
exit "$bad"
