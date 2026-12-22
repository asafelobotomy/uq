# shellcheck shell=bash
# The setup and helpers of scripts/pad-live.sh (sourced): a private session with Hyprland (or
# sway), a harness shell with the real Bar, launchers and on-screen keyboard, uqpad, a terminal
# to type into and a pad to press. Sets: tmp rt sway real uqctl bad, and the functions below.

skip() { echo "SKIP: $*"; exit 77; }
bad=0
check() { echo "FAIL: $*"; bad=1; }
pids=()
cleanup() { exec 8>&- 2>/dev/null; for p in "${pids[@]}"; do kill "$p" 2>/dev/null; done; wait 2>/dev/null; rm -rf "$tmp"; }
fail() {
    echo "FAIL: $*"
    for f in hypr sway qs pad; do [ -f "$tmp/$f.log" ] && { echo "--- $f.log"; tail -n 40 "$tmp/$f.log"; }; done
    exit 1
}

# The last value of KEY in the harness's STATE lines.
state() { grep 'STATE ' "$tmp/qs.log" | tail -n1 | tr ' ' '\n' | sed -n "s/^$1=//p"; }
expect() {   # expect "WHAT" KEY VALUE
    for _ in $(seq 1 30); do [ "$(state "$2")" = "$3" ] && { echo "ok: $1"; return 0; }; sleep 0.1; done
    check "$1: expected $2=$3, got $2=$(state "$2")"
}
# Send script lines to the pad (see `uqpad feed`).
pad() { printf '%s\n' "$@" >&8; }
typed_is() {   # typed_is "WHAT" EXPECTED-TEXT
    printf '%s' "$2" >"$tmp/want"
    for _ in $(seq 1 30); do cmp -s "$tmp/want" "$tmp/typed" && { echo "ok: $1"; return 0; }; sleep 0.1; done
    check "$1: the terminal got $(od -c "$tmp/typed" | head -n 3 | tr -s ' ' | tr '\n' '|')"
}
still() {
    [ -n "${UQ_CAPTURE_DIR:-}" ] && command -v grim >/dev/null 2>&1 || return 0
    mkdir -p "$UQ_CAPTURE_DIR"
    env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" grim "$UQ_CAPTURE_DIR/pad-$1.png" 2>/dev/null
}
hc() { env XDG_RUNTIME_DIR="$rt" HYPRLAND_INSTANCE_SIGNATURE="$sig" hyprctl "$@"; }
# The layer $1 is on screen. The shell says "open" a few frames before the window is drawn, so wait.
layer_mapped() {
    [ -n "$sway" ] && return 0
    for _ in $(seq 1 30); do hc layers -j | grep -q "\"$1\"" && return 0; sleep 0.1; done
    return 1
}
active() { hc activewindow -j | jq -r '.address // empty'; }
windows() { hc clients -j | jq 'length'; }
# A window whose class is $1, focused when this returns (Hyprland only).
open_window() {
    "${session[@]}" foot --app-id="$1" sh -c 'sleep 600' >/dev/null 2>&1 &
    pids+=($!)
    for _ in $(seq 1 50); do [ "$(hc activewindow -j | jq -r '.class // empty')" = "$1" ] && return 0; sleep 0.1; done
    check "the window $1 never took focus"
}

harness_qml() {
    cat <<QML
//@ pragma UseQApplication
import QtQuick
import Quickshell
import "file:$root/shell/bar"
import "file:$root/shell/core"
import "file:$root/shell/quick"
import "file:$root/shell/launcher"
import "file:$root/shell/osk"
import "file:$root/shell/input"
import "file:$root/shell/logic/osk.js" as K
ShellRoot {
    id: shellRoot
    Variants { id: bars; model: [Quickshell.screens[0]]; delegate: Bar {} }
    QuickSettings {}
    Launchers {}
    PadLinkIo {}
    OskRoutes {}
    Osk {}
    PadToast {}
    InputRoutes {}
    Radial { id: radial }
    function fill() {
        BarLayout.values = { shell: { bar: {
            start: [{ id: "clock", size: "medium" }, { id: "sysmon", size: "small" }],
            center: [],
            end: [{ id: "notif", size: "small" }, { id: "status", size: "large" }],
            options: {}
        } } };
        Bridge.sysmon = { cpu: 37.4, cores: [12, 55, 80, 41], mem: 62.5, mem_used: 20 * 1073741824,
            mem_total: 32 * 1073741824, temp_c: 58 };
        Bridge.notifOwner = { known: true, owner: null, self: false };
    }
    Timer { interval: 300; running: true; repeat: true; triggeredOnStart: true; onTriggered: shellRoot.fill() }
    // The bar walk's ring: the stop it is on, or "-".
    function ring(item) {
        var queue = [item];
        while (queue.length > 0) {
            var it = queue.shift();
            if (it.objectName === "barWalkRing")
                return it.visible ? it.parent.index : "-";
            for (var i = 0; i < it.children.length; i++)
                queue.push(it.children[i]);
        }
        return "-";
    }
    // The walk over the open panel: "-" with none open, "idle" before the first step, then
    // "on" when the pointer is on the ring's stop and "off" when it isn't.
    function walk() {
        var p = PadLink.panels;
        if (p.length === 0)
            return "-";
        var top = p[p.length - 1];
        return !top.walking ? "idle" : top.aimed ? "on" : "off";
    }
    property string was: ""
    Timer {
        interval: 100; running: true; repeat: true
        onTriggered: {
            var key = OskState.cursorShown ? K.at(OskState.layout, OskState.cursor).label : "-";
            var b = bars.instances[0];
            var s = "osk=" + OskState.open + " key=" + key + " surf=" + Surfaces.open
                + " popup=" + (BarLayout.activePopup ? "y" : "n") + " paused=" + PadLink.paused
                + " link=" + PadLink.connected + " ring=" + (b ? shellRoot.ring(b.contentItem) : "-")
                + " walk=" + shellRoot.walk() + " radial=" + radial.open + " slot=" + radial.index;
            if (s !== shellRoot.was) {
                shellRoot.was = s;
                console.log("STATE", s);
            }
        }
    }
}
QML
}

start_hyprland() {
    cat >"$tmp/hypr.lua" <<LUA
require([[$root/config/hypr/base.lua]])
hl.monitor({ output = "", mode = "1280x720", position = "auto", scale = 1 })
hl.config({ misc = { disable_hyprland_logo = true, disable_splash_rendering = true } })
LUA
    env XDG_RUNTIME_DIR="$rt" LIBGL_ALWAYS_SOFTWARE=1 UQ_DEV_SESSION=1 PATH="$tmp/bin:$PATH" \
        Hyprland -c "$tmp/hypr.lua" >"$tmp/hypr.log" 2>&1 &
    pids+=($!)
    for _ in $(seq 1 50); do
        sig=$(find "$rt/hypr" -mindepth 1 -maxdepth 1 -printf '%f\n' 2>/dev/null | head -n1)
        [ -n "$sig" ] && [ -S "$rt/hypr/$sig/.socket.sock" ] && break
        sleep 0.2
    done
    [ -n "$sig" ] || skip "Hyprland never opened its socket"
    [ -n "$(hc monitors -j | jq -r '.[0].name // empty')" ] || hc output create headless >/dev/null 2>&1
}

start_sway() {
    printf 'output HEADLESS-1 resolution 1280x720\ndefault_border none\n' >"$tmp/sway.conf"
    env XDG_RUNTIME_DIR="$rt" WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_LIBINPUT_NO_DEVICES=1 \
        sway -c "$tmp/sway.conf" >"$tmp/sway.log" 2>&1 &
    pids+=($!)
}

pad_live_setup() {
    sway=${UQ_PAD_LIVE_SWAY:-}
    real=""
    sig=""
    for bin in qs dbus-daemon jq foot; do
        command -v "$bin" >/dev/null 2>&1 || skip "$bin is not installed"
    done
    if [ -n "$sway" ]; then
        command -v sway >/dev/null 2>&1 || skip "sway is not installed"
    else
        command -v Hyprland >/dev/null 2>&1 && command -v hyprctl >/dev/null 2>&1 || skip "Hyprland is not installed"
        ls /dev/dri/card* >/dev/null 2>&1 || skip "no DRM device"
    fi
    local bins=${CARGO_TARGET_DIR:-$root/target}/debug
    local uqctl_bin=${UQCTL:-$bins/uqctl} uqpad=${UQPAD:-$bins/uqpad}
    [ -x "$uqctl_bin" ] || skip "no uqctl binary"
    [ -x "$uqpad" ] || skip "no uqpad binary"
    if [ -n "${UQ_PAD_UINPUT:-}" ]; then
        [ -w /dev/uinput ] && python3 -c 'import evdev' 2>/dev/null || skip "UQ_PAD_UINPUT needs /dev/uinput and python-evdev"
        real=1
    fi

    tmp=$(mktemp -d /tmp/uqpad.XXXXXX)
    rt="$tmp/rt"; mkdir -m 700 "$rt"
    trap cleanup EXIT
    mkdir -p "$tmp/bin" "$tmp/state" "$tmp/config" "$tmp/harness"
    harness_qml >"$tmp/harness/shell.qml"
    dbus-daemon --session --address="unix:path=$tmp/bus" --nofork --nopidfile >"$tmp/dbus.log" 2>&1 &
    pids+=($!)
    if [ -n "$sway" ]; then start_sway; else start_hyprland; fi
    wl=""
    for _ in $(seq 1 25); do
        wl=$(find "$rt" -maxdepth 1 -name 'wayland-*' ! -name '*.lock' -printf '%f\n' | head -n1)
        [ -n "$wl" ] && break; sleep 0.2
    done
    [ -n "$wl" ] || skip "no Wayland socket"
    sleep 0.5

    session=(env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" DBUS_SESSION_BUS_ADDRESS="unix:path=$tmp/bus"
        XDG_STATE_HOME="$tmp/state" XDG_CONFIG_HOME="$tmp/config" PATH="$tmp/bin:$PATH"
        QT_QPA_PLATFORM=wayland LC_ALL=C.UTF-8 QS_ICON_THEME="${QS_ICON_THEME:-breeze}")
    [ -n "$sig" ] && session+=(HYPRLAND_INSTANCE_SIGNATURE="$sig")
    # uqctl as the session sees it, for the script and for what Hyprland and the shell run.
    printf '#!/bin/sh\nexec %s "$@"\n' "$(printf '%q ' "${session[@]}" "$uqctl_bin")" >"$tmp/bin/uqctl"
    chmod +x "$tmp/bin/uqctl"
    uqctl="$tmp/bin/uqctl"

    mkfifo "$tmp/cmds"
    if [ -z "$real" ]; then
        mkfifo "$tmp/pad"
        "${session[@]}" UQPAD_FAKE_DEVICE="$tmp/pad" "$uqpad" >"$tmp/pad.log" 2>&1 &
        pids+=($!)
        "$uqpad" feed "$tmp/pad" <"$tmp/cmds" >"$tmp/feed.log" 2>&1 &
        pids+=($!)
        exec 8>"$tmp/cmds"
    else
        # uqpad first: the pad is plugged in while it runs.
        "${session[@]}" "$uqpad" >"$tmp/pad.log" 2>&1 &
        pids+=($!)
        sleep 0.5
        python3 "$root/tests/live/tools/uipad.py" <"$tmp/cmds" >"$tmp/feed.log" 2>&1 &
        pids+=($!)
        exec 8>"$tmp/cmds"
        for _ in $(seq 1 50); do grep -q ready "$tmp/feed.log" && break; sleep 0.1; done
        grep -q ready "$tmp/feed.log" || fail "the kernel gamepad wasn't made: $(cat "$tmp/feed.log")"
    fi
    for _ in $(seq 1 50); do "$uqctl" pad status --json 2>/dev/null | jq -e '(.pads | length) > 0' >/dev/null && break; sleep 0.1; done

    "${session[@]}" qs -p "$tmp/harness/shell.qml" --no-duplicate >"$tmp/qs.log" 2>&1 &
    pids+=($!)
    for _ in $(seq 1 80); do [ "$(state link)" = true ] && break; sleep 0.25; done
    [ "$(state link)" = true ] || fail "the shell never connected to uqpad"
    if [ -z "$sway" ]; then
        # Hyprland's own first-run window, when it shows one.
        local a
        a=$(hc clients -j | jq -r '.[] | select(.class | test("hyprland")) | .address' | head -n1)
        [ -n "$a" ] && hc dispatch "hl.dsp.window.close({ window = \"address:$a\" })" >/dev/null
    fi
    : >"$tmp/typed"
    "${session[@]}" foot --app-id=typing sh -c "cat > '$tmp/typed'" >/dev/null 2>&1 &
    pids+=($!)
    sleep 2
}
