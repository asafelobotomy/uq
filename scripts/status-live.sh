#!/usr/bin/env bash
# The Status island's dropdowns, quick settings' tabs and the clock's 12/24-hour switch on a real
# (headless) compositor with the real Bar, quick settings and power menu, driven by a virtual
# keyboard and pointer (tests/live/tools/uqinput): each status icon opens a dropdown of its own
# on a click (Esc and a second click close it), a VPN switches on from the network dropdown and
# its lock appears, each dropdown's and each tab's Settings link opens the right page, Restart
# asks first, and the clock's own switch sends the 12-hour setting to uqd.
#
#   scripts/status-live.sh
#
# There is no uqd here: a harness shell puts the Bar up with a layout of its own and prints what
# the bridge would be sent; nmcli and uqctl are stubs that record their arguments. It runs on
# Hyprland where there is a DRM device (CI) and on sway's headless backend where there isn't.
# With UQ_CAPTURE_DIR set (CI does) it keeps a screenshot of each step. Exit 0 when it ran and
# the checks held; 77 when this environment can't run it; 1 when a check failed.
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

tmp=$(mktemp -d /tmp/uqs.XXXXXX)
rt="$tmp/rt"; mkdir -m 700 "$rt"
pids=()
trap cleanup EXIT
fail() { echo "FAIL: $*"; for f in comp qs; do [ -f "$tmp/$f.log" ] && { echo "--- $f.log"; tail -n 40 "$tmp/$f.log"; }; done; exit 1; }

"$root/tests/live/tools/build-uqinput.sh" "$tmp/uqinput" || skip "uqinput didn't build"

# Stubs: a NetworkManager with two saved VPNs (one that connects, one that fails), and a uqctl
# that only records what it was asked to open.
mkdir -p "$tmp/bin" "$tmp/state"
echo no >"$tmp/vpn"
cat >"$tmp/bin/nmcli" <<SH
#!/bin/sh
echo "\$*" >>"$tmp/nmcli.calls"
up=\$(cat "$tmp/vpn")
case "\$*" in
*monitor*) exec sleep 100000 ;;
*"NAME,TYPE,ACTIVE"*) printf 'wired:802-3-ethernet:yes\nWork VPN:vpn:%s\nHome WireGuard:wireguard:no\n' "\$up" ;;
*--active*) [ "\$up" = yes ] && printf 'Work VPN:vpn\n'; printf 'wired:802-3-ethernet\n' ;;
*"connection up id Work VPN") echo yes >"$tmp/vpn" ;;
*"connection down id Work VPN") echo no >"$tmp/vpn" ;;
*"connection up id"*) echo "Error: no secrets were given" >&2; exit 4 ;;
*) printf 'connection.id:Work VPN\nvpn.service-type:org.freedesktop.NetworkManager.openvpn\n' ;;
esac
SH
cat >"$tmp/bin/uqctl" <<SH
#!/bin/sh
echo "\$*" >>"$tmp/uqctl.calls"
SH
chmod +x "$tmp/bin"/*
: >"$tmp/uqctl.calls"; : >"$tmp/nmcli.calls"

mkdir -p "$tmp/harness"
cat >"$tmp/harness/shell.qml" <<QML
//@ pragma UseQApplication
import QtQuick
import Quickshell
import Quickshell.Io
import "file:$root/shell/bar"
import "file:$root/shell/core"
import "file:$root/shell/quick"
import "file:$root/shell/power"
import "file:$root/shell/logic/shellprefs.js" as ShellPrefs
ShellRoot {
    id: shellRoot
    Variants {
        id: bars
        model: [Quickshell.screens[0]]
        delegate: Bar {}
    }
    QuickSettings { id: quick }
    PowerMenu {}
    function fill() {
        BarLayout.values = { shell: { bar: {
            start: [{ id: "clock", size: "medium" }], center: [],
            end: [{ id: "status", size: "large" }], options: {}
        } } };
    }
    Timer { interval: 300; running: true; repeat: true; triggeredOnStart: true; onTriggered: shellRoot.fill() }
    // What uqd would be sent, and the setting it would then report back.
    Component.onCompleted: Bridge.writer = function (line) {
        console.log("CALL", line);
        var m = JSON.parse(line);
        if (m.call === "SetSetting" && m.args[0] === "shell.clock_24h")
            Settings.values = { shell: { clock_24h: m.args[1] } };
    }
    property string state: ""
    Timer {
        interval: 100; running: true; repeat: true
        onTriggered: {
            var s = Surfaces.open + " " + (BarLayout.activePopup ? "popup" : "none");
            if (s !== shellRoot.state) {
                shellRoot.state = s;
                console.log("STATE", s);
            }
        }
    }
    // The middle of the first visible item called \`name\` under \`item\`, on the screen.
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
        function open(name: string): string { Surfaces.toggle(name, null, null); return "ok"; }
        // Where to click for \`name\`: in the open popup, else quick settings, else the bar.
        function at(name: string): string {
            var p = BarLayout.activePopup, b = bars.instances[0], r = "";
            if (p)
                r = shellRoot.find(p.contentItem, name, p.margins.left, p.margins.top);
            if (r === "" && Surfaces.open === "quicksettings")
                r = shellRoot.find(quick.contentItem, name, quick.margins.left, quick.margins.top);
            if (r === "" && b)
                r = shellRoot.find(b.contentItem, name, b.margins.left, b.margins.top);
            return r;
        }
        // The middle of the island with this id on the bar.
        function island(id: string): string {
            var b = bars.instances[0];
            for (var i = 0; b && i < b.items.length; i++) {
                var s = b.items[i].id === id ? b.slotFor(b.items[i].key) : null;
                if (s && s.visible) {
                    var p = s.mapToItem(null, 0, 0);
                    return Math.round(b.margins.left + p.x + s.width / 2) + " " + Math.round(b.margins.top + p.y + s.height / 2);
                }
            }
            return "";
        }
        // The objectName (or type) of the item with the keyboard in the open bar popup.
        function focused(): string {
            var p = BarLayout.activePopup, f = p ? p.contentItem.Window.activeFocusItem : null;
            return f ? (f.objectName !== "" ? f.objectName : String(f).replace(/[_(].*/, "")) : "";
        }
        function clock(): string { return Qt.formatTime(new Date(2026, 0, 1, 15, 4), ShellPrefs.clockFormat(Settings.values.shell)); }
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
wl=""
for _ in $(seq 1 60); do
    wl=$(find "$rt" -maxdepth 1 -name 'wayland-*' ! -name '*.lock' -printf '%f\n' | head -n1)
    [ -n "$wl" ] && break; sleep 0.2
done
[ -n "$wl" ] || skip "$comp opened no Wayland socket"
sig=$(find "$rt/hypr" -mindepth 1 -maxdepth 1 -printf '%f\n' 2>/dev/null | head -n1)
if [ "$comp" = Hyprland ]; then
        for _ in $(seq 1 25); do [ -S "$rt/hypr/$sig/.socket.sock" ] && break; sleep 0.2; done
    hc monitors 2>/dev/null | grep -q Monitor || hc output create headless >/dev/null 2>&1
fi
sleep 0.5

shell_env=(env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" HYPRLAND_INSTANCE_SIGNATURE="$sig"
    DBUS_SESSION_BUS_ADDRESS="unix:path=$tmp/bus" DBUS_SYSTEM_BUS_ADDRESS="unix:path=$tmp/bus"
    PATH="$tmp/bin:$PATH" XDG_STATE_HOME="$tmp/state" QT_QPA_PLATFORM=wayland LC_ALL=C.UTF-8)
"${shell_env[@]}" qs -p "$tmp/harness/shell.qml" --no-duplicate >"$tmp/qs.log" 2>&1 &
pids+=($!)
ipc() { "${shell_env[@]}" timeout 10 qs ipc -p "$tmp/harness/shell.qml" call t "$@" 2>/dev/null; }
at() { ipc at "$1"; }
for _ in $(seq 1 60); do [ -n "$(at netButton)" ] && break; sleep 0.25; done
[ -n "$(at netButton)" ] || fail "the Status island never appeared"
sleep 1.5    # the first nmcli answers are in by now

cap=${UQ_CAPTURE_DIR:-}
still() { [ -n "$cap" ] && command -v grim >/dev/null 2>&1 && { mkdir -p "$cap"; env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" grim "$cap/status-$1.png" 2>/dev/null; }; }

live_start_input 1280 720
bad=0
state() { grep 'STATE ' "$tmp/qs.log" | tail -n1 | sed 's/.*STATE //'; }
expect() {   # expect "WHAT" "SURFACE POPUP"
    for _ in $(seq 1 15); do [ "$(state)" = "$2" ] && { echo "ok: $1 ($2)"; return 0; }; sleep 0.1; done
    check "$1: expected '$2', got '$(state)'"
}
click() { send "move $1 $2" "sleep 250" "button 272 down" "sleep 80" "button 272 up" "sleep 800"; drain; }
tap() {   # tap NAME: a real click on the middle of the item with that objectName
    local p; p=$(at "$1")
    [ -n "$p" ] || { check "nothing called '$1' is showing"; return 1; }
    click $p
}
esc() { send "key Escape" "sleep 500"; drain; }
logged() {   # logged FILE TEXT WHAT: FILE gains a line that is TEXT ($tmp/calls: the bridge's calls)
    for _ in $(seq 1 30); do
        sed -n 's/.*CALL .*"args":\(.*\)}$/\1/p' "$tmp/qs.log" >"$tmp/calls"
        grep -qxF -- "$2" "$1" && { echo "ok: $3"; return 0; }
        sleep 0.1
    done
    check "$3: no '$2' in $(basename "$1") ($(tail -n 3 "$1" | tr '\n' '|'))"
}
still 1-bar

# --- each status icon has a dropdown of its own ------------------------------------------------
# The network icon is always there; sound, Bluetooth and the battery need the hardware.
for b in netButton audioButton btButton batteryButton; do
    [ -n "$(at $b)" ] || { [ $b = netButton ] && check "$b is not on the bar"; echo "note: no $b here"; continue; }
    tap $b
    expect "$b opens its dropdown" "closed popup"
    # The keyboard starts on a control in the dropdown, not on its card (keys did nothing).
    sleep 0.3; f=$(ipc focused)
    case "$f" in ""|UqCard) check "$b: the keyboard is on '${f:-nothing}', not a control in the dropdown" ;;
        *) echo "ok: $b: the keyboard starts on $f" ;; esac
    [ -n "$(at dropSettings)" ] || check "$b: the dropdown has no Settings link"
    still "2-$b"
    esc
    expect "$b: Esc closes the dropdown" "closed none"
    tap $b; tap $b
    expect "$b: a second click closes the dropdown" "closed none"
done

# --- the network dropdown: a VPN on from the bar, and its Settings link ---------------------------
tap netButton
if [ -n "$(at vpnRow)" ]; then
    tap vpnRow
    logged "$tmp/nmcli.calls" "--wait 30 connection up id Work VPN" "the VPN row turns the VPN on"
    for _ in $(seq 1 40); do [ -n "$(at vpnLock)" ] && break; sleep 0.25; done
    [ -n "$(at vpnLock)" ] && echo "ok: the VPN lock shows on the bar" || check "the VPN lock never showed after the VPN came up"
    still 3-vpn-on
else
    check "the network dropdown lists no VPN"
fi
tap dropSettings
logged "$tmp/uqctl.calls" "settings network" "the network dropdown's link opens Settings on Network"
expect "the Settings link closes the dropdown" "closed none"
if [ -n "$(at vpnLock)" ]; then
    tap vpnLock
    expect "the VPN lock opens its details" "closed popup"
    esc
fi

# --- the privacy indicator: a camera in use, from uqd's file ---------------------------------------
[ -n "$(at privacyButton)" ] && check "the privacy indicator shows with nothing in use"
printf '[{"pid":4242,"app":"zoom"}]' >"$rt/uq-camera.json"
for _ in $(seq 1 20); do [ -n "$(at privacyButton)" ] && break; sleep 0.2; done
if [ -n "$(at privacyButton)" ]; then
    echo "ok: a camera in use lights the privacy indicator"
    tap privacyButton
    expect "the privacy indicator opens its list" "closed popup"
    still 3b-privacy
    esc
    printf '[]' >"$rt/uq-camera.json"
    for _ in $(seq 1 20); do [ -z "$(at privacyButton)" ] && break; sleep 0.2; done
    [ -z "$(at privacyButton)" ] && echo "ok: the indicator goes when the camera is closed" || check "the privacy indicator stayed after the camera closed"
else
    check "the privacy indicator never showed for a camera in use"
fi

# --- quick settings: every tab's own Settings link, and Restart asks first -----------------------
ipc open quicksettings >/dev/null; sleep 0.8
expect "quick settings opens" "quicksettings none"
for pair in sound:sound network:network display:displays system:power; do
    tab=${pair%%:*}; page=${pair##*:}
    tap "tab-$tab" || continue
    still "4-quick-$tab"
    tap settingsEntry
    logged "$tmp/uqctl.calls" "settings $page" "the $tab tab's link opens Settings on $page"
    expect "the $tab tab's link closes quick settings" "closed none"
    ipc open quicksettings >/dev/null; sleep 0.8
done
tap tab-system
for s in lock suspend logout reboot poweroff; do
    [ -n "$(at session-$s)" ] || check "the System tab has no '$s' button"
done
tap session-reboot
expect "Restart from quick settings asks first" "powermenu none"
still 5-restart-asks
esc
expect "Esc leaves the restart question" "closed none"
grep -q '"call":"Power"' "$tmp/qs.log" && check "Restart was sent without a yes"

# --- the clock: 12-hour and back, from its own popup -----------------------------------------------
[ "$(ipc clock)" = "15:04" ] || check "the clock doesn't start as 24-hour ($(ipc clock))"
clock=$(ipc island clock)
if [ -n "$clock" ]; then
    click $clock
    expect "the clock opens its calendar" "closed popup"
    tap clock12
    logged "$tmp/calls" '["shell.clock_24h",false]' "the 12-hour button sends the setting to uqd"
    [ "$(ipc clock)" = "3:04 PM" ] && echo "ok: the clock reads 3:04 PM" || check "the clock didn't turn to 12-hour ($(ipc clock))"
    still 6-clock-12
    tap clock24
    logged "$tmp/calls" '["shell.clock_24h",true]' "the 24-hour button sends the setting to uqd"
    [ "$(ipc clock)" = "15:04" ] && echo "ok: the clock reads 15:04 again" || check "the clock didn't turn back to 24-hour ($(ipc clock))"
    esc
    expect "the calendar closes on Esc" "closed none"
else
    check "the Time island is not on the bar"
fi

errs='TypeError|ReferenceError|is not a type|Cannot assign|Unable to assign|Cannot read property|is not a function|[A-Za-z]+\.qml:[0-9]+:[0-9]*:? '
grep -qE "$errs" "$tmp/qs.log" && { grep -E "$errs" "$tmp/qs.log" | head -n 10; check "QML errors"; }
[ -n "$cap" ] && ls -l "$cap" | grep status-
echo "--- qs.log (tail)"; grep -v -e STATE "$tmp/qs.log" | tail -n 15
[ "$bad" = 0 ] && echo "status-live: all checks held ($comp)"
exit "$bad"
