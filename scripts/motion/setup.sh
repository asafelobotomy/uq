# Sourced by scripts/motion-live.sh: a headless Hyprland on base.lua plus uQ's default animation
# lines, the real shell with the Work island's tab probe (as in scripts/windows-live.sh), virtual
# input, and the helpers the scenarios use.
root=$(cd "$(dirname "$0")/.." && pwd)
# shellcheck source=scripts/lib-live.sh
. "$root/scripts/lib-live.sh"
live_log_filter='frame rendered\|qt.scenegraph'
live_drain_poll=0.05

for bin in Hyprland hyprctl qs dbus-daemon jq foot socat gcc wayland-scanner python3 grim; do
    command -v "$bin" >/dev/null 2>&1 || skip "$bin is not installed"
done
ls /dev/dri/card* >/dev/null 2>&1 || skip "no DRM device"
python3 -c "import numpy" 2>/dev/null || skip "python-numpy is not installed"
uqctl=${UQCTL:-$root/target/debug/uqctl}
[ -x "$uqctl" ] || skip "no uqctl binary"

tmp=$(mktemp -d /tmp/uqm.XXXXXX)
rt="$tmp/rt"; mkdir -m 700 "$rt"
pids=()
trap '[ -n "$cap" ] && cp "$tmp/qs.log" "$tmp/hypr.log" "$cap/" 2>/dev/null; cleanup' EXIT
bad=0
cap=${UQ_CAPTURE_DIR:-}
[ -n "$cap" ] && mkdir -p "$cap"

"$root/tests/live/tools/build-uqinput.sh" "$tmp/uqinput" || skip "uqinput didn't build"

# The shell, with the tab probe.
cp -r "$root/shell" "$tmp/shell"
# Every Dispatch the shell sends goes to qs.log (UQDSP <ms> <args>), for the step traces.
sed -i 's#^\(\s*\)var line = JSON.stringify({ v: 1, id: id, call: name, args: args || \[\] });#\1if (name === "Dispatch") console.log("UQDSP " + Date.now() + " " + JSON.stringify(args));\n&#' \
    "$tmp/shell/core/Bridge.qml"
grep -q UQDSP "$tmp/shell/core/Bridge.qml" || fail "could not add the Dispatch log to Bridge.qml"
python3 -I - "$tmp/shell/bar/WorkIsland.qml" <<'PY' || fail "couldn't add the tab probe"
import sys
p = sys.argv[1]
s = open(p).read().rstrip()
assert s.endswith("}")
probe = '''
    // windows-live.sh: where each tab is, in the bar window's coordinates.
    property string probeLast: ""
    onTabInfoChanged: Qt.callLater(probeTimer.probe)
    onTabKeysChanged: Qt.callLater(probeTimer.probe)
    Timer {
        id: probeTimer
        interval: 150; running: true; repeat: true
        onTriggered: probe()
        function probe() {
            var out = [];
            for (var k = 0; k < row.tabsRep.count; k++) {
                var it = row.tabsRep.itemAt(k);
                if (!it)
                    continue;
                var p = it.mapToItem(null, 0, 0);
                out.push({ a: it.win.address, t: it.name, x: Math.round(p.x), y: Math.round(p.y),
                           w: Math.round(it.width), h: Math.round(it.height),
                           m: it.win.minimised === true, f: it.win.focused === true });
            }
            var s = JSON.stringify(out);
            if (s !== root.probeLast) {
                root.probeLast = s;
                console.log("UQPROBE " + Date.now() + " " + s);
            }
        }
    }
    // motion-live.sh: Full and Half the way the tab menu asks for them.
    Io.IpcHandler {
        target: "motion"
        function width(address: string, full: bool): void { PageActions.setWidth(address, full); }
    }
}
'''
s = s.replace("import Quickshell.Hyprland\n", "import Quickshell.Hyprland\nimport Quickshell.Io as Io\n", 1)
open(p, "w").write(s[:-1] + probe)
PY

dbus-daemon --session --address="unix:path=$tmp/bus" --nofork --nopidfile >"$tmp/dbus.log" 2>&1 &
pids+=($!)

# uQ's default animation curves and leaves (what generated.lua sets), so moves run at the speeds
# people see.
golden=$root/crates/uq-core/tests/golden/generated/default.lua
grep -E '^hl\.(curve|animation)\(' "$golden" >"$tmp/anim.lua" || fail "no animation lines in $golden"
cat >"$tmp/hypr.lua" <<LUA
require([[$root/config/hypr/base.lua]])
require([[$tmp/anim.lua]])
hl.monitor({ output = "", mode = "1280x720", position = "auto", scale = 1 })
hl.config({ general = { layout = "scrolling", gaps_in = 5, gaps_out = 12, border_size = 2 },
            misc = { disable_hyprland_logo = true, disable_splash_rendering = true } })
LUA
env XDG_RUNTIME_DIR="$rt" LIBGL_ALWAYS_SOFTWARE=1 UQ_DEV_SESSION=1 Hyprland -c "$tmp/hypr.lua" >"$tmp/hypr.log" 2>&1 &
hypr_pid=$!; pids+=($hypr_pid)
live_wait_hypr
[ -n "$sig" ] || skip "Hyprland never opened its socket"
live_wait_wayland
[ -n "$wl" ] || skip "no Wayland socket"
[ -n "$(hc monitors -j | jq -r '.[0].name // empty')" ] || hc output create headless >/dev/null 2>&1
sleep 0.5
echo "hyprland: $(hc version -j | jq -r '.tag // .version')"
hc configerrors | grep -v '^\s*$' | sed 's/^/config error: /'

env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" HYPRLAND_INSTANCE_SIGNATURE="$sig" \
    DBUS_SESSION_BUS_ADDRESS="unix:path=$tmp/bus" PATH="$(dirname "$uqctl"):$PATH" XDG_STATE_HOME="$tmp/state" \
    QT_QPA_PLATFORM=wayland LC_ALL=C.UTF-8 \
    qs -p "$tmp/shell" --no-duplicate >"$tmp/qs.log" 2>&1 &
qs_pid=$!; pids+=($qs_pid)
for _ in $(seq 1 50); do hc layers -j | grep -q uq-bar && break; sleep 0.2; done
hc layers -j | grep -q uq-bar || fail "the bar never appeared"

for _ in $(seq 1 15); do
    a=$(hc clients -j | jq -r '.[] | select(.class | test("hyprland")) | .address' | head -n1)
    [ -n "$a" ] && { hc dispatch "hl.dsp.window.close({ window = \"address:$a\" })" >/dev/null; sleep 0.5; break; }
    sleep 0.2
done

socat -u "UNIX-CONNECT:$rt/hypr/$sig/.socket2.sock" - 2>/dev/null | while IFS= read -r l; do
    printf '%s %s\n' "$(date +%s.%N)" "$l"; done >"$tmp/events.log" &
pids+=($!)

live_start_input 1280 720
send "move 640 400"; drain

now_ms() { echo $(( $(date +%s%N) / 1000000 )); }
win() { clients | jq -r --arg t "$1" --arg k "$2" '.[] | select(.title == $t) | .[$k] | tostring'; }
wx() { clients | jq -r --arg t "$1" '.[] | select(.title == $t) | .at[0]'; }
wwidth() { clients | jq -r --arg t "$1" '.[] | select(.title == $t) | .size[0]'; }
active() { hc activewindow -j | jq -r '.title // ""'; }
snap() { clients | jq -r --arg l "$1" '.[] | "\($l) \(.title) at=\(.at|join(",")) size=\(.size|join(",")) floating=\(.floating) ws=\(.workspace.name) fs=\(.fullscreen) hidden=\(.hidden)"' | sort; }
dispatch() { bridge_call "{\"v\":1,\"id\":1,\"call\":\"Dispatch\",\"args\":$1}" >/dev/null; }
# The same, not waiting for the answer: for timing what follows a dispatch (the time includes
# starting a `uqctl bridge`, which the shell's long-running bridge doesn't pay).
dispatch_now() {
    ( { printf '%s\n' "{\"v\":1,\"id\":1,\"call\":\"Dispatch\",\"args\":$1}"; sleep 2; } |
        env XDG_RUNTIME_DIR="$rt" HYPRLAND_INSTANCE_SIGNATURE="$sig" DBUS_SESSION_BUS_ADDRESS="unix:path=$tmp/bus" "$uqctl" bridge >/dev/null 2>&1 ) &
}
# Wait for a condition (shell code, run here), polling every 25 ms; prints the ms it took, or "timeout".
wait_ms() { # timeout_s code
    local limit=$1 code=$2
    local t0; t0=$(now_ms)
    while :; do
        if eval "$code" >/dev/null 2>&1; then echo $(( $(now_ms) - t0 )); return 0; fi
        [ $(( $(now_ms) - t0 )) -gt $((limit * 1000)) ] && { echo timeout; return 1; }
        sleep 0.025
    done
}
# Where the tabs are: the probe's last line, with the bar layer's corner added.
bar_xy() { hc layers -j | jq -r '.. | objects | select(.namespace? == "uq-bar") | "\(.x) \(.y)"' | head -n1; }
tabs() { grep 'UQPROBE ' "$tmp/qs.log" | tail -n1 | sed 's/.*UQPROBE [0-9]* //'; }
# When Hyprland sent the first event matching a pattern since the step began (ms since the epoch).
event_ms() { awk -v t="$phase_t0" -v p="$1" '$1 * 1000 >= t && $2 ~ p { printf "%d\n", $1 * 1000; exit }' "$tmp/events.log"; }
# When the tabs first met a jq condition at or after a time (ms since the epoch).
probe_ms() { # since jq-condition
    grep 'UQPROBE ' "$tmp/qs.log" | sed 's/.*UQPROBE //' | while read -r t j; do
        [ "$t" -ge "$1" ] && echo "$j" | jq -e "$2" >/dev/null 2>&1 && { echo "$t"; break; }
    done
}
# The shell's part of a latency: from Hyprland's event to the tabs showing it.
shell_part() { # event-pattern jq-condition label
    local e p; e=$(event_ms "$1"); [ -n "$e" ] || return 0
    p=$(probe_ms "$e" "$2"); [ -n "$p" ] || return 0
    echo "shell part ($3): $((p - e)) ms after Hyprland's event"
    phase_what="$phase_what; the bar $((p - e)) ms after Hyprland's event"
}
tab_of() { # title -> "cx cy w" (centre, screen coordinates)
    local bx by; read -r bx by < <(bar_xy)
    tabs | jq -r --arg t "$1" --argjson bx "$bx" --argjson by "$by" \
        '.[] | select(.t == $t) | "\((.x + .w/2 + $bx)|floor) \((.y + .h/2 + $by)|floor) \(.w)"' | head -n1
}
tab_flag() { tabs | jq -r --arg t "$1" --arg k "$2" '.[] | select(.t == $t) | .[$k] | tostring' | head -n1; }
tab_order() { tabs | jq -r 'sort_by(.x) | map(.t) | join(" | ")'; }
col_order() { clients | jq -r '[.[] | select(.workspace.id == 1 and .floating == false)] | sort_by(.at[0]) | map(.title) | join(" | ")'; }
# A window on the workspace shown must be on the screen or off it, not cut by its edge. A strip of
# up to 8 px (a neighbouring page's frame, which the gaps don't cover) is counted as a sliver.
on_screen() { # title: fully inside the 1280x720 screen
    clients | jq -e --arg t "$1" '.[] | select(.title == $t) | (.at[0] >= 0 and .at[1] >= 0 and .at[0] + .size[0] <= 1280 and .at[1] + .size[1] <= 720)'
}
# open_window TITLE: a foot window filled with the title's colour (colour_of), so the analysis can
# find it on every grab.
open_window() {
    local c; c=$(colour_of "$1")
    env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" LIBGL_ALWAYS_SOFTWARE=1 foot -T "$1" \
        -o "colors-dark.background=$c" -o "colors-dark.foreground=$c" -o "colors-dark.alpha=1" \
        -o "colors-dark.cursor=$c $c" -o "colors-light.background=$c" -o "colors-light.foreground=$c" \
        sleep 900 >"$tmp/foot-$1.log" 2>&1 &
    pids+=($!)
    wait_ms 10 "[ -n \"\$(addr_of $1)\" ]" >/dev/null || fail "$1 never opened"
}
shot() { [ -n "$cap" ] && command -v grim >/dev/null 2>&1 && env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" grim "$cap/motion-$1.png" 2>/dev/null; return 0; }
settle() { sleep "${1:-1.5}"; }
