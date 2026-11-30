#!/usr/bin/env bash
# Where the keyboard goes, for every way a window, dialog or popup comes and goes: on a real
# (headless) Hyprland with the real shell, with a virtual keyboard and pointer
# (tests/live/tools/uqinput). Each test window (tests/live/fixtures/focus-win.qml) prints what is
# typed into it, so "who has the keyboard" is asked by typing a word and seeing who got it; that is
# what matters to a person, and it can differ from the window Hyprland calls active.
#
#   scripts/focus-live.sh
#
# Once in the dwindle layout and once in the scrolling layout (where the shell moves the view):
# a window opens, closes, is clicked, hovered, floated, made fullscreen, minimised and restored,
# moved to another workspace and to the scratchpad; an app's modal dialog, second window, popup
# menu, "are you sure?" on close and a dialog that opens by itself; the shell's popups, opened by
# their shortcuts and closed with Esc. Exit 77 = skipped.
set -u
root=$(cd "$(dirname "$0")/.." && pwd)

skip() { echo "SKIP: $*"; exit 77; }
for bin in Hyprland hyprctl qs dbus-daemon jq foot socat gcc wayland-scanner; do
    command -v "$bin" >/dev/null 2>&1 || skip "$bin is not installed"
done
ls /dev/dri/card* >/dev/null 2>&1 || skip "no DRM device"
qmlbin=$(command -v qml6 || command -v qml) || skip "qml6 is not installed"
uqctl=${UQCTL:-$root/target/debug/uqctl}
[ -x "$uqctl" ] || skip "no uqctl binary"

tmp=$(mktemp -d /tmp/uqf.XXXXXX)
rt="$tmp/rt"; mkdir -m 700 "$rt"
pids=()
cleanup() { for p in "${pids[@]}"; do kill "$p" 2>/dev/null; done; wait 2>/dev/null; rm -rf "$tmp"; }
trap cleanup EXIT
fail() { echo "FAIL: $*"; for f in hypr qs; do [ -f "$tmp/$f.log" ] && { echo "--- $f.log"; tail -n 40 "$tmp/$f.log"; }; done; exit 1; }

"$root/tests/live/tools/build-uqinput.sh" "$tmp/uqinput" || skip "uqinput didn't build"

# Stubs: the scope the launch runs in, and the terminal uQ falls back to.
mkdir -p "$tmp/bin" "$tmp/data/applications" "$tmp/state/uq"
cat >"$tmp/bin/systemd-run" <<'SH'
#!/bin/sh
while [ $# -gt 0 ] && [ "$1" != -- ]; do shift; done
shift
exec "$@"
SH
cat >"$tmp/bin/kitty" <<'SH'
#!/bin/sh
shift
exec foot "$@"
SH
chmod +x "$tmp/bin/systemd-run" "$tmp/bin/kitty"
printf '[Desktop Entry]\nType=Application\nName=Kitty\nExec=kitty\nIcon=utilities-terminal\n' >"$tmp/data/applications/kitty.desktop"


dbus-daemon --session --address="unix:path=$tmp/bus" --nofork --nopidfile >"$tmp/dbus.log" 2>&1 &
pids+=($!)

cat >"$tmp/hypr.lua" <<LUA
require([[$root/config/hypr/base.lua]])
hl.monitor({ output = "", mode = "1280x720", position = "auto", scale = 1 })
hl.config({ misc = { disable_hyprland_logo = true, disable_splash_rendering = true } })
LUA
env XDG_RUNTIME_DIR="$rt" LIBGL_ALWAYS_SOFTWARE=1 UQ_DEV_SESSION=1 PATH="$tmp/bin:$PATH" \
    Hyprland -c "$tmp/hypr.lua" >"$tmp/hypr.log" 2>&1 &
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
hc configerrors | grep -v '^\s*$' | sed 's/^/config error: /'

shell_env=(env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" HYPRLAND_INSTANCE_SIGNATURE="$sig"
    DBUS_SESSION_BUS_ADDRESS="unix:path=$tmp/bus" PATH="$tmp/bin:$(dirname "$uqctl"):$PATH"
    XDG_STATE_HOME="$tmp/state" XDG_DATA_HOME="$tmp/data" QT_QPA_PLATFORM=wayland LC_ALL=C.UTF-8)
"${shell_env[@]}" qs -p "$root/shell" --no-duplicate >"$tmp/qs.log" 2>&1 &
pids+=($!)
for _ in $(seq 1 50); do hc layers -j | grep -q uq-bar && break; sleep 0.2; done
hc layers -j | grep -q uq-bar || fail "the bar never appeared"
# Hyprland's own first-run notice is a floating window: close it.
for _ in $(seq 1 15); do
    a=$(hc clients -j | jq -r '.[] | select(.class | test("hyprland")) | .address' | head -n1)
    [ -n "$a" ] && { hc dispatch "hl.dsp.window.close({ window = \"address:$a\" })" >/dev/null; sleep 0.5; break; }
    sleep 0.2
done

cap=${UQ_CAPTURE_DIR:-}; grabber=""
shot() { :; }
if [ -n "$cap" ] && command -v grim >/dev/null 2>&1; then
    mkdir -p "$cap"
    shot() { env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" grim "$@" 2>/dev/null; }
fi
still() { [ -n "$cap" ] && shot "$cap/focus-$1.png"; }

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
        sleep 0.1
    done
    fail "uqinput didn't finish its commands ($(tail -n 3 "$tmp/uqinput.out"))"
}
ipc() { "${shell_env[@]}" timeout 10 qs ipc -p "$root/shell" call uq "$1" "$2" 2>/dev/null; }
wait_active() { hc activewindow -j | jq -r '.class // ""'; }
bad=0
check() { echo "FAIL: $*"; bad=1; }

# ---- helpers ----------------------------------------------------------------------------------
clients() { hc clients -j; }
addr_of() { clients | jq -r --arg t "$1" '.[] | select(.title == $t) | .address'; }
active() { hc activewindow -j | jq -r '.title // ""'; }
ws_now() { hc activeworkspace -j | jq -r .name; }
settle() { sleep "${1:-0.7}"; }
keys() { # "super shift" Left
    local m; for m in $1; do send "mod $m down"; done
    send "sleep 60" "key $2" "sleep 60"
    for m in $1; do send "mod $m up"; done
    drain; settle "${3:-0.7}"
}
key() { send "key $1" "sleep 60"; drain; settle "${2:-0.7}"; }
open_win() { # name [confirm]
    env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" QT_QPA_PLATFORM=wayland QT_FORCE_STDERR_LOGGING=1 LC_ALL=C.UTF-8 \
        "$qmlbin" "$root/tests/live/fixtures/focus-win.qml" -- "$@" >"$tmp/w-$1.log" 2>&1 &
    pids+=($!)
    for _ in $(seq 1 80); do [ -n "$(addr_of "$1")" ] && { settle 0.8; return 0; }; sleep 0.1; done
    fail "$1 never opened ($(tail -n 3 "$tmp/w-$1.log"))"
}
# Who has the keyboard: type a word nobody has typed yet and name the field that got it.
words=0
who() {
    words=$((words + 1)); local w="q${words}z"
    send "type $w" "sleep 350"; drain
    local got; got=$(grep -ho "qml: [a-z0-9-]*:[^ ]*$w" "$tmp"/w-*.log 2>/dev/null | head -n1 | sed 's/^qml: //; s/:.*//')
    holder=${got:-nobody}
}
# expect <who> <what happened>
expect() {
    who; local got=$holder
    if [ "$got" = "$1" ]; then echo "ok: $tag: $2: $1 has the keyboard"
    else
        check "$tag: $2: $got has the keyboard, not $1 (Hyprland's active window: '$(active)')"; still "$tag-fail-$words"
        clients | jq -c '[.[] | {t: .title, ws: .workspace.name, at, f: .focusHistoryID, fl: .floating}]' | sed 's/^/    windows: /'
        hc layers -j | jq -c '[.. | objects | select(.namespace?) | .namespace] | unique' | sed 's/^/    layers: /'
        [ -z "$(active)" ] && tail -n 30 "$tmp/events.log" | cut -c1-160 | sed 's/^/    event: /'
    fi
}
# A point of a window that is on the screen and that no floating window covers ("" if there is none).
spot() {
    clients | jq -r --arg t "$1" '. as $all | (.[] | select(.title == $t)) as $w
        | [[0.5, 1], [0, 1], [1, 1], [0, 0], [1, 0]]
        | map([($w.at[0] + 30 + (.[0] * ($w.size[0] - 60)) | floor), ($w.at[1] + 30 + (.[1] * ($w.size[1] - 60)) | floor)])
        | map(select(.[0] > 5 and .[0] < 1275 and .[1] > 50 and .[1] < 715))
        | map(. as $p | select([$all[] | select(.floating and .address != $w.address and .workspace.id == $w.workspace.id
            and .at[0] <= $p[0] and $p[0] <= .at[0] + .size[0] and .at[1] <= $p[1] and $p[1] <= .at[1] + .size[1])] | length == 0))
        | .[0] // empty | "\(.[0]) \(.[1])"'
}
click() { # a window by title; one that is off the screen is picked from its tab instead
    local r; r=$(spot "$1")
    if [ -z "$r" ]; then dispatch "[\"focus_window\",{\"address\":\"$(addr_of "$1")\"}]"; return; fi
    send "move $r" "sleep 200" "button 272 down" "sleep 80" "button 272 up"; drain; settle
}
hover() {
    local r; r=$(spot "$1"); [ -n "$r" ] || { echo "note: $tag: $1 is off the screen, nothing to hover"; return; }
    send "move $r" "sleep 300"; drain; settle 0.4
}
# Close whatever dialogs, tool windows and menus a failed step left open, and start again from a window.
tidy() {
    local x; for x in $(clients | jq -r '.[] | select(.title | test("-(modal|tool|menu|confirm)$")) | .address'); do
        hc dispatch "hl.dsp.window.close({ window = \"address:$x\" })" >/dev/null
    done
    settle 0.5; click "$1"
}
bridge_call() {
    { printf '%s\n' "$1"; sleep 1; } |
        env XDG_RUNTIME_DIR="$rt" HYPRLAND_INSTANCE_SIGNATURE="$sig" DBUS_SESSION_BUS_ADDRESS="unix:path=$tmp/bus" "$uqctl" bridge 2>/dev/null
}
dispatch() { bridge_call "{\"v\":1,\"id\":1,\"call\":\"Dispatch\",\"args\":$1}" >/dev/null; settle; }
lua() { hc eval "$1" >/dev/null; }
send "move 640 400"; drain
socat -u "UNIX-CONNECT:$rt/hypr/$sig/.socket2.sock" - >"$tmp/events.log" 2>/dev/null &
pids+=($!)

n=0
for layout in dwindle scrolling; do
    n=$((n + 1)); ws=$n; other=$((n + 4)); tag=$layout; p=${layout:0:1}
    a="${p}a"; b="${p}b"; c="${p}c"
    echo "=========== $layout (workspace $ws)"
    lua "hl.workspace_rule({ workspace = \"$ws\", layout = \"$layout\" })"
    lua "hl.workspace_rule({ workspace = \"$other\", layout = \"$layout\" })"
    hc dispatch "hl.dsp.focus({ workspace = $ws })" >/dev/null; settle
    expect nobody "an empty workspace"

    # ---- windows ----
    open_win "$a"; expect "$a" "the first window opened"
    open_win "$b"; expect "$b" "a second window opened"
    open_win "$c"; expect "$c" "a third window opened"
    still "$tag-1-three"
    keys super q; expect "$b" "the focused window closed (the one used before it gets the keyboard)"
    click "$a"; expect "$a" "a click on another window"
    hover "$b"; expect "$a" "the pointer resting on another window (no click)"
    dispatch "[\"focus_window\",{\"address\":\"$(addr_of "$b")\"}]"; expect "$b" "a click on a window's tab"
    click "$a"
    open_win "$c"; click "$a"
    dispatch "[\"close\",{\"address\":\"$(addr_of "$c")\"}]"; expect "$a" "another window closed from its tab"

    # ---- an app's own windows ----
    key F5; expect "$a-modal" "a modal dialog opened"; still "$tag-2-modal"
    hover "$b"; expect "$a-modal" "the pointer left the dialog"
    key Escape; expect "$a" "the dialog closed (back to its own window)"
    tidy "$a"
    key F6; expect "$a-tool" "the app's second window opened"
    keys super q; expect "$a" "the app's second window closed"
    tidy "$a"
    key F7; expect "$a-menu" "a popup menu opened"; still "$tag-3-menu"
    key Escape; expect "$a" "the popup menu closed"
    key F9; click "$b"; expect "$b" "another window clicked, before the first one's dialog opens"
    settle 4.5
    who; echo "note: $tag: a dialog that a background window opened by itself: $holder has the keyboard"
    still "$tag-4-late-dialog"
    tidy "$a"
    open_win "$c" confirm; expect "$c" "a window that asks before it closes"
    keys super q; expect "$c-confirm" "its \"are you sure?\" opened"; still "$tag-5-confirm"
    key Escape; expect "$c" "\"are you sure?\" cancelled"
    keys super q; key Return 1; expect "$a" "\"are you sure?\" confirmed and the window gone"
    if [ "$holder" = nobody ]; then # PROBE
        echo "probe: activewindow: $(hc activewindow -j | tr -d '\n' | cut -c1-200)"
        echo "probe: lua active: $(hc eval 'local ok, w = pcall(hl.get_active_window); hl.notification = nil; error(tostring(ok) .. " " .. tostring(w and w.address) .. " " .. tostring(w and w.title))' 2>&1 | tail -n 1 | cut -c1-200)"
        hc dispatch "hl.dsp.focus({ window = \"address:$(addr_of "$a")\" })"; settle
        who; echo "probe: after a plain focus dispatch: $holder has the keyboard, active '$(active)'"
        hc dispatch "hl.dsp.focus({ window = \"address:$(addr_of "$b")\" })"; settle
        who; echo "probe: after focusing the other window: $holder has the keyboard, active '$(active)'"
        hc dispatch "hl.dsp.focus({ window = \"address:$(addr_of "$a")\" })"; settle
        who; echo "probe: and back: $holder has the keyboard, active '$(active)'"
    fi

    # ---- float, fullscreen, minimise ----
    tidy "$a"
    keys super v; expect "$a" "the window floated"
    click "$b"; expect "$b" "a tiled window clicked beside a floating one"
    click "$a"; keys super v; expect "$a" "the window tiled again"
    lua "hl.dispatch(hl.dsp.window.fullscreen({ mode = \"fullscreen\" }))"; settle; expect "$a" "the window went fullscreen"
    key F5; expect "$a-modal" "a dialog opened over its fullscreen window"; still "$tag-6-fullscreen-dialog"
    key Escape; expect "$a" "the dialog over the fullscreen window closed"
    lua "hl.dispatch(hl.dsp.window.fullscreen({ mode = \"fullscreen\" }))"; settle; click "$a"
    dispatch "[\"minimise\",{\"address\":\"$(addr_of "$a")\",\"from_ws\":$ws}]"; expect "$b" "the focused window was minimised"
    dispatch "[\"restore\",{\"address\":\"$(addr_of "$a")\",\"to_ws\":$ws}]"; expect "$a" "the minimised window was restored"

    # ---- workspaces and the scratchpad ----
    tidy "$a"
    keys super "$other"; expect nobody "a switch to an empty workspace"
    keys super "$ws"; expect "$a" "back on the workspace (the window that had the keyboard keeps it)"
    keys "super shift" "$other"; echo "note: $tag: after Super+Shift+$other the workspace is $(ws_now)"
    if [ "$(ws_now)" = "$other" ]; then expect "$a" "the window moved to another workspace, and the view with it"
    else expect "$b" "the window moved to another workspace"; fi
    keys super "$other"; expect "$a" "the workspace the window moved to"
    keys "super shift" "$ws"; keys super "$ws"; click "$a"
    # Sent to the scratchpad, a window is shown there straight away, still with the keyboard.
    keys "super shift" s; expect "$a" "the focused window sent to the scratchpad (which opens)"; still "$tag-7-scratchpad"
    keys super s; expect "$b" "the scratchpad hidden"
    keys super s; expect "$a" "the scratchpad shown again"
    keys "super shift" "$ws"; settle; tidy "$a"; expect "$a" "the window taken back out of the scratchpad"

    # ---- the shell's popups: they take the keyboard, and give it back to the same window ----
    for combo in "super:space:look=see>do_" "super:a:quick settings" "super:n:the notification centre" "super:Escape:the power menu"; do
        IFS=: read -r mod k name <<<"$combo"
        keys "$mod" "$k" 0.9
        who; got=$holder; [ "$got" = nobody ] || check "$tag: $name open: typing reached $got"
        key Escape 0.8; expect "$a" "$name closed with Esc"
    done
    send "mod super down" "sleep 60" "mod super up"; drain; settle 0.9
    who; got=$holder; [ "$got" = nobody ] || check "$tag: the app menu open: typing reached $got"
    key Escape 0.8; expect "$a" "the app menu closed with Esc"
    # A click outside a popup opened by key only closes it (the grab takes the click); the next one lands.
    keys super a 0.9; send "move 640 600" "sleep 200" "button 272 down" "sleep 80" "button 272 up"; drain; settle
    expect "$a" "a click outside quick settings (it closes, the window keeps the keyboard)"
    click "$b"; expect "$b" "the next click on another window"
    click "$a"
    # Things that show without asking for the keyboard.
    if command -v notify-send >/dev/null 2>&1; then
        env DBUS_SESSION_BUS_ADDRESS="unix:path=$tmp/bus" notify-send "focus-live" "a notification" 2>/dev/null; settle 1
        expect "$a" "a notification popped up"; still "$tag-8-notification"
    fi
    for w in "$a" "$b"; do dispatch "[\"close\",{\"address\":\"$(addr_of "$w")\"}]"; done
    expect nobody "the last window closed"
done

warned=$(grep -c 'uq\[WIN-001\]' "$tmp/qs.log")
[ "$warned" = 0 ] || { check "the shell logged $warned window errors"; grep 'uq\[WIN-001\]' "$tmp/qs.log" | head -n 10; }
[ "$bad" = 0 ] || fail "focus"
echo "PASS: focus"
