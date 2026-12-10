#!/usr/bin/env bash
# "Allow this USB device?" (shell/power/UsbPrompt.qml) on a real (headless) compositor, answered
# with a virtual pointer (tests/live/tools/uqinput). `usbguard` is a stub: its watch prints what
# the real one prints (src/CLI/IPCSignalWatcher.cpp) when this script drops a file, and it
# records allow-device calls. Checks: a device blocked before the shell started is asked about;
# a new one is asked about, with the keyboard warning when it also says it is a keyboard; the
# answers run the right command; a device pulled out before an answer stops being asked about.
#
#   scripts/usb-live.sh
#
# Hyprland where there is a DRM device, sway's headless backend where there isn't. With
# UQ_CAPTURE_DIR set it keeps a screenshot of each prompt. Exit 0 when the checks held; 77 when
# this environment can't run it; 1 when a check failed.
set -u
root=$(cd "$(dirname "$0")/.." && pwd)
# shellcheck source=scripts/lib-live.sh
. "$root/scripts/lib-live.sh"

for bin in qs dbus-daemon gcc wayland-scanner; do
    command -v "$bin" >/dev/null 2>&1 || skip "$bin is not installed"
done
comp=Hyprland
if ! ls /dev/dri/card* >/dev/null 2>&1 || ! command -v Hyprland >/dev/null 2>&1; then
    command -v sway >/dev/null 2>&1 || skip "no DRM device for Hyprland, and no sway"
    comp=sway
fi

tmp=$(mktemp -d /tmp/uqusb.XXXXXX)
rt="$tmp/rt"; mkdir -m 700 "$rt"
pids=()
trap cleanup EXIT
fail() { echo "FAIL: $*"; for f in comp qs; do [ -f "$tmp/$f.log" ] && { echo "--- $f.log"; tail -n 40 "$tmp/$f.log"; }; done; exit 1; }

"$root/tests/live/tools/build-uqinput.sh" "$tmp/uqinput" || skip "uqinput didn't build"

mkdir -p "$tmp/bin" "$tmp/ev" "$tmp/state"
cat >"$tmp/bin/usbguard" <<SH
#!/bin/sh
case "\$1" in
watch)
    echo "[IPC] Connected"
    while :; do
        for f in "$tmp/ev"/*; do
            [ -f "\$f" ] || continue
            cat "\$f"; rm -f "\$f"
        done
        sleep 0.2
    done ;;
list-devices) printf '7: block id 0781:5583 serial "" name "Old Stick" hash "x" with-interface 08:06:50\n' ;;
*) echo "\$*" >>"$tmp/usbguard.calls" ;;
esac
SH
chmod +x "$tmp/bin/usbguard"
: >"$tmp/usbguard.calls"
event() {   # event ID EVENT 'RULE': what usbguard watch prints for a device plugged in or out
    printf '[device] PresenceChanged: id=%s\n event=%s\n target=block\n device_rule=%s\n' "$1" "$2" "$3" >"$tmp/ev/.$1$2"
    mv "$tmp/ev/.$1$2" "$tmp/ev/$1$2"
}

mkdir -p "$tmp/harness"
cat >"$tmp/harness/shell.qml" <<QML
//@ pragma UseQApplication
import QtQuick
import Quickshell
import Quickshell.Io
import "file:$root/shell/power"
ShellRoot {
    id: shellRoot
    UsbPrompt { id: prompt }
    function find(item, name, ox, oy) {
        var queue = [item];
        while (queue.length > 0) {
            var it = queue.shift();
            if (it.objectName === name && it.visible && it.width > 0) {
                var p = it.mapToItem(null, 0, 0);
                return Math.round(ox + p.x + it.width / 2) + " " + Math.round(oy + p.y + it.height / 2);
            }
            for (var i = 0; i < it.children.length; i++)
                queue.push(it.children[i]);
        }
        return "";
    }
    IpcHandler {
        target: "t"
        function at(name: string): string {
            if (!prompt.shown)
                return "";
            return shellRoot.find(prompt.contentItem, name, Math.round((prompt.screen.width - prompt.width) / 2), prompt.margins.top);
        }
        function asking(): string { return prompt.shown ? prompt.device.id + " " + prompt.device.name + (prompt.device.warn ? " warn" : "") : ""; }
    }
}
QML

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
sig=""
[ "$comp" = Hyprland ] && live_wait_hypr
sleep 0.5

shell_env=(env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" HYPRLAND_INSTANCE_SIGNATURE="$sig"
    DBUS_SESSION_BUS_ADDRESS="unix:path=$tmp/bus" DBUS_SYSTEM_BUS_ADDRESS="unix:path=$tmp/bus"
    UQ_USBGUARD="$tmp/bin/usbguard" XDG_STATE_HOME="$tmp/state" QT_QPA_PLATFORM=wayland LC_ALL=C.UTF-8)
"${shell_env[@]}" qs -p "$tmp/harness/shell.qml" --no-duplicate >"$tmp/qs.log" 2>&1 &
pids+=($!)
ipc() { "${shell_env[@]}" timeout 10 qs ipc -p "$tmp/harness/shell.qml" call t "$@" 2>/dev/null; }

cap=${UQ_CAPTURE_DIR:-}
still() { sleep 0.8; [ -n "$cap" ] && command -v grim >/dev/null 2>&1 && { mkdir -p "$cap"; env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" grim "$cap/usb-$1.png" 2>/dev/null; }; }
asks() {   # asks WANT WHAT: the prompt shows WANT ("" = no prompt) within 5 s
    for _ in $(seq 1 25); do [ "$(ipc asking)" = "$1" ] && { echo "ok: $2"; return 0; }; sleep 0.2; done
    check "$2: expected '$1', got '$(ipc asking)'"
}
called() {
    for _ in $(seq 1 25); do grep -qxF -- "$1" "$tmp/usbguard.calls" && { echo "ok: $2"; return 0; }; sleep 0.2; done
    check "$2: no '$1' in usbguard calls ($(tr '\n' '|' <"$tmp/usbguard.calls"))"
}
bad=0
live_start_input 1280 720
tap() {
    local p; p=$(ipc at "$1")
    [ -n "$p" ] || { check "nothing called '$1' is showing"; return 1; }
    send "move $p" "sleep 250" "button 272 down" "sleep 80" "button 272 up" "sleep 600"; drain
}

asks "7 Old Stick" "a device blocked before the shell started is asked about"
still 1-blocked-before
tap usbOnce
called "allow-device 7" "Allow this time allows it until it is unplugged"
asks "" "the prompt goes after an answer"

event 12 Insert 'block id dead:beef serial "" name "Free Stick" hash "y" with-interface { 08:06:50 03:01:01 } with-connect-type "hotplug"'
asks "12 Free Stick warn" "a new drive that is also a keyboard is asked about, with the warning"
still 2-keyboard-warning
tap usbAlways
called "allow-device -p 12" "Always allow adds a rule"

event 13 Insert 'block id 04f2:b6dd name "Webcam" with-interface { 0e:01:00 0e:02:00 }'
asks "13 Webcam" "a camera is asked about"
still 3-camera
event 13 Remove 'block id 04f2:b6dd name "Webcam"'
asks "" "unplugging it before an answer takes the question away"

event 14 Insert 'block id 1234:5678 name "Phone" with-interface ff:42:01'
asks "14 Phone" "a phone is asked about"
tap usbKeep
asks "" "Keep it off closes the prompt"
grep -q "14" "$tmp/usbguard.calls" && check "Keep it off ran usbguard"

errs='TypeError|ReferenceError|is not a type|Cannot assign|Unable to assign|Cannot read property|is not a function|[A-Za-z]+\.qml:[0-9]+:[0-9]*:? '
grep -qE "$errs" "$tmp/qs.log" && { grep -E "$errs" "$tmp/qs.log" | head -n 10; check "QML errors"; }
[ "$bad" = 0 ] && echo "usb-live: all checks held ($comp)"
exit "$bad"
