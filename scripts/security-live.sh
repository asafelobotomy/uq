#!/usr/bin/env bash
# The Security island while a scan runs, on a real (headless) Hyprland with the real Bar, driven by
# a virtual keyboard and pointer (tests/live/tools/uqinput).
#
#   scripts/security-live.sh
#
# A stub `oyst-cli` answers `status summary` the way oysterAV does, with a scan that advances 4%
# a second once `oyst-cli scan` has been run from the island's popup. Checks: the island reads
# "Scanning NN%" while it runs and "Protected" after, and the popup opens with the bar showing.
# Then tamper protection: with it off the island reads "Protection is off", and with oyst-cli gone
# while the policy file still says on it stays on the bar and reads "oysterAV missing".
# With UQ_CAPTURE_DIR set (CI does) it keeps screenshots and a GIF. Exit 0 when it ran and the
# checks held; 77 when this environment can't run it; 1 when a check failed.
set -u
root=$(cd "$(dirname "$0")/.." && pwd)
# shellcheck source=scripts/lib-live.sh
. "$root/scripts/lib-live.sh"

for bin in Hyprland hyprctl qs dbus-daemon jq socat gcc wayland-scanner; do
    command -v "$bin" >/dev/null 2>&1 || skip "$bin is not installed"
done
ls /dev/dri/card* >/dev/null 2>&1 || skip "no DRM device"
uqctl=${UQCTL:-$root/target/debug/uqctl}
[ -x "$uqctl" ] || skip "no uqctl binary"

tmp=$(mktemp -d /tmp/uqi.XXXXXX)
rt="$tmp/rt"; mkdir -m 700 "$rt"
pids=()
trap cleanup EXIT

"$root/tests/live/tools/build-uqinput.sh" "$tmp/uqinput" || skip "uqinput didn't build"

log="$tmp/home/.local/share/oysterav/events.db"   # the island reads again when it changes
mkdir -p "$tmp/bin" "$tmp/oyst" "${log%/*}" "$tmp/data/icons/hicolor/48x48/apps"
# oysterAV's own icon, so the island shows it the way it does on a desktop with oysterAV installed.
cp "$root/tests/live/fixtures/oysterav.png" "$tmp/data/icons/hicolor/48x48/apps/oysterav.png"
echo -1 >"$tmp/oyst/pct"
echo 0 >"$log"
echo ok >"$tmp/oyst/state"
echo '[]' >"$tmp/oyst/checks"
cat >"$tmp/bin/oyst-cli" <<SH
#!/bin/sh
d="$tmp/oyst"
echo "\$*" >>"\$d/calls"
case "\$1 \$2" in
"updates definitions")
    echo '{"ok":true,"steps":[],"message":"Definitions and signatures are up to date (4 of 4 sets)"}'
    ;;
"status summary")
    p=\$(cat "\$d/pct")
    if [ "\$p" -ge 0 ]; then
        s='"scanning":true,"scan_progress":{"percent":'\$p',"pack":"clamav","message":"Scanning /home","state":"running"}'
    else
        s='"scanning":false,"scan_progress":null'
    fi
    st=\$(cat "\$d/state")
    echo '{"schema":1,"state":"'\$st'","reasons":[],'\$s',"last_scan_age_hours":2,"last_scan_profile":"quick","last_scan_state":"done","open_findings":0,"signature_age_hours":3,"signatures_stale":false,"quarantine_count":0,"checks":'"\$(cat "\$d/checks")"',"setup_completed":true}'
    ;;
"scan --profile")
    # Renamed into place: a status read between emptying and filling the file would say no scan runs.
    put() { echo "\$1" >"\$d/pct.new"; mv "\$d/pct.new" "\$d/pct"; }
    ( echo scan >>"$log"; i=0; while [ \$i -le 100 ]; do put \$i; i=\$((i + 4)); sleep 1; done; put -1 ) >/dev/null 2>&1 &
    ;;
esac
SH
chmod +x "$tmp/bin/oyst-cli"

mkdir -p "$tmp/harness"
cat >"$tmp/harness/shell.qml" <<QML
import QtQuick
import Quickshell
import "file:$root/shell/bar"
import "file:$root/shell/core"
ShellRoot {
    id: shellRoot
    Variants {
        id: bars
        model: [Quickshell.screens[0]]
        delegate: Bar {}
    }
    QtObject {
        id: feed
        function fill() {
            BarLayout.values = { shell: { bar: {
                start: [{ id: "security", size: "medium" }], center: [], end: [], options: {}
            } } };
        }
    }
    Timer { interval: 300; running: true; repeat: true; triggeredOnStart: true; onTriggered: feed.fill() }
    Timer {
        interval: 500; running: true; repeat: true
        onTriggered: {
            var b = bars.instances[0];
            var s = b ? b.slotFor("start:0") : null;
            if (s && s.island) {
                var p = s.island.mapToItem(null, 0, 0);
                console.log("SLOT", Math.round(p.x), Math.round(p.y), Math.round(s.width), Math.round(s.height));
                console.log("WORD", s.island.shown, s.island.word);
            }
        }
    }
}
QML

dbus-daemon --session --address="unix:path=$tmp/bus" --nofork --nopidfile >"$tmp/dbus.log" 2>&1 &
pids+=($!)
cat >"$tmp/hypr.lua" <<LUA
require([[$root/config/hypr/base.lua]])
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

shell_env=(env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" HYPRLAND_INSTANCE_SIGNATURE="$sig"
    DBUS_SESSION_BUS_ADDRESS="unix:path=$tmp/bus" PATH="$tmp/bin:$(dirname "$uqctl"):$PATH"
    HOME="$tmp/home" XDG_STATE_HOME="$tmp/state" UQ_OYST_POLICY="$tmp/oyst/policy.toml" XDG_DATA_DIRS="$tmp/data:/usr/local/share:/usr/share" QT_QPA_PLATFORM=wayland LC_ALL=C.UTF-8)
"${shell_env[@]}" qs -p "$tmp/harness/shell.qml" --no-duplicate >"$tmp/qs.log" 2>&1 &
pids+=($!)
for _ in $(seq 1 50); do hc layers -j | grep -q uq-bar && break; sleep 0.2; done
hc layers -j | grep -q uq-bar || fail "the bar never appeared"
for _ in $(seq 1 15); do
    a=$(hc clients -j | jq -r '.[] | select(.class | test("hyprland")) | .address' | head -n1)
    [ -n "$a" ] && { hc dispatch "hl.dsp.window.close({ window = \"address:$a\" })" >/dev/null; sleep 0.5; break; }
    sleep 0.2
done

cap=${UQ_CAPTURE_DIR:-}; grabber=""
shot() { :; }
if [ -n "$cap" ] && command -v grim >/dev/null 2>&1; then
    mkdir -p "$cap/frames"
    shot() { env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" grim "$@" 2>/dev/null; }
    (n=0; while :; do shot "$cap/frames/$(printf %04d $n).png"; n=$((n + 1)); sleep 0.25; done) &
    grabber=$!; pids+=($!)
fi
still() { [ -n "$cap" ] && shot "$cap/security-$1.png"; }

live_start_input 1280 720
bad=0
word() { grep 'WORD' "$tmp/qs.log" | tail -n1 | sed 's/.*WORD [a-z]* //'; }
wait_word() {   # wait_word REGEX SECONDS
    for _ in $(seq 1 $(($2 * 4))); do word | grep -Eq "$1" && return 0; sleep 0.25; done
    return 1
}

for _ in $(seq 1 40); do grep -q 'WORD true' "$tmp/qs.log" && break; sleep 0.25; done
grep -q 'WORD true' "$tmp/qs.log" || fail "the Security island never appeared"
read -r bx by < <(hc layers -j | jq -r '.. | objects | select(.namespace? == "uq-bar") | "\(.x) \(.y)"' | head -n1)
read -r sx sy sw sh < <(grep 'SLOT' "$tmp/qs.log" | tail -n1 | sed 's/.*SLOT //')
cx=$((bx + sx + sw / 2)); cy=$((by + sy + sh / 2))
echo "island at $cx,$cy; word: $(word)"
word | grep -q 'Protected' || check "idle island should read Protected, reads: $(word)"
sleep 1; still 1-idle

click() { send "move $1 $2" "sleep 300" "button 272 down" "sleep 80" "button 272 up" "sleep 900"; drain; }
# The popup's first action (Update definitions & signatures) has focus: Enter runs it and the
# popup stays open. Down then moves to Run a quick scan: Enter starts the scan and closes it.
click $cx $cy
send "key Return" "sleep 1500"; drain
grep -q '^updates definitions' "$tmp/oyst/calls" 2>/dev/null || check "Update definitions & signatures never ran oyst-cli updates definitions"
still 1-definitions
send "key Down" "sleep 200" "key Return" "sleep 500"; drain
wait_word 'Scanning' 12 || check "the island never said Scanning, reads: $(word)"
sleep 6; still 2-scanning
wait_word 'Scanning [0-9]+%' 12 || check "the island never showed a percentage, reads: $(word)"
click $cx $cy
still 3-popup-progress
send "key Escape" "sleep 500"; drain
# The scan runs 25 s; the island goes back to Protected.
wait_word 'Protected' 40 || check "the island never went back to Protected, reads: $(word)"
still 4-done
# The other states keep oysterAV's icon too, in their own colours.
echo warning >"$tmp/oyst/state"; echo 1 >>"$log"
wait_word 'Needs attention' 10 || check "the island never said Needs attention, reads: $(word)"
sleep 1; still 5-warning
echo threat >"$tmp/oyst/state"; echo 2 >>"$log"
wait_word 'Threat found' 10 || check "the island never said Threat found, reads: $(word)"
sleep 1; still 6-threat

# Tamper protection off: red, with the fix as the popup's first row.
echo ok >"$tmp/oyst/state"
echo '[{"id":"protection","state":"warning","detail":"Protection is off"}]' >"$tmp/oyst/checks"
wait_word 'Protection is off' 70 || check "the island never said Protection is off, reads: $(word)"
sleep 1; still 7-protection-off
click $cx $cy
still 8-protection-off-popup
send "key Escape" "sleep 500"; drain
# On again: the policy file says so and the check is fine.
printf 'protection = "on"\nchanged_by = "tester"\n' >"$tmp/oyst/policy.toml"
echo '[{"id":"protection","state":"ok","detail":"Protection is on and guarded"}]' >"$tmp/oyst/checks"
wait_word 'Protected' 70 || check "the island never went back to Protected, reads: $(word)"
# oysterAV's program goes while protection is on: the island stays and says so.
rm -f "$tmp/bin/oyst-cli"
wait_word 'oysterAV missing' 75 || check "the island never said oysterAV missing, reads: $(word)"
grep 'WORD' "$tmp/qs.log" | tail -n1 | grep -q 'WORD true' || check "the island hid while oysterAV is missing"
sleep 1; still 9-missing
click $cx $cy
still 10-missing-popup
send "key Escape" "sleep 500"; drain
grep -q 'uq\[SEC-001\]' "$tmp/qs.log" || check "SEC-001 was not logged"
grep -q 'uq\[SEC-002\]' "$tmp/qs.log" || check "SEC-002 was not logged"

grep -qE 'TypeError|ReferenceError|is not a type|Cannot assign|Unable to assign|Cannot read property|is not a function|[A-Za-z]+\.qml:[0-9]+:[0-9]*:? ' "$tmp/qs.log" &&
    { grep -E 'TypeError|ReferenceError|is not a type|Cannot assign|Unable to assign|Cannot read property|is not a function|[A-Za-z]+\.qml:[0-9]+:[0-9]*:? ' "$tmp/qs.log" | head -n 10; check "QML errors"; }
if [ -n "$grabber" ]; then
    sleep 0.5; kill "$grabber" 2>/dev/null
    command -v ffmpeg >/dev/null 2>&1 && ffmpeg -loglevel error -y -framerate 4 -i "$cap/frames/%04d.png" \
        -vf "scale=960:-1:flags=lanczos,split[a][b];[a]palettegen[p];[b][p]paletteuse" "$cap/security-scan.gif" 2>&1 | tail -n 3
    rm -rf "$cap/frames"; ls -l "$cap"
fi
echo "--- qs.log (tail)"; tail -n 12 "$tmp/qs.log"
[ "$bad" = 0 ] && echo "security-live: all checks held"
exit "$bad"
