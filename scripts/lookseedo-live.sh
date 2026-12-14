#!/usr/bin/env bash
# look=see>do_ on a real (headless) Hyprland with the real shell, driven by a virtual keyboard and
# pointer (tests/live/tools/uqinput): Recents and the five pinned squares, what hides when typing
# starts, filling a square, the calculator panel (a key clicked on the pad, Enter copies), a typed
# path (Tab fills it in; Enter opens the folder in the file manager or the file in its default
# app), and the terminal that drops from the pill for a `>` command and stays
# docked under it: a click on it keeps look=see>do_, the next command is a new tab, closing tucks
# it away and opening brings it back.
#
#   scripts/lookseedo-live.sh
#
# With UQ_CAPTURE_DIR set (CI does) it keeps a screenshot of each step and a GIF of the whole run.
# Needs the same as scripts/drag-live.sh, and kitty. The bridge has no uqd here, so the terminal is
# the fallback `kitty -e` (the real kitty, for its tabs), and systemd-run (the launch scope) is a
# stub that just runs the command. Exit 0 when it ran and the checks held; 77 when this environment
# can't run it; 1 when a check failed.
set -u
root=$(cd "$(dirname "$0")/.." && pwd)
# shellcheck source=scripts/lib-live.sh
. "$root/scripts/lib-live.sh"

for bin in Hyprland hyprctl qs dbus-daemon jq foot kitty socat gcc wayland-scanner; do
    command -v "$bin" >/dev/null 2>&1 || skip "$bin is not installed"
done
ls /dev/dri/card* >/dev/null 2>&1 || skip "no DRM device"
uqctl=${UQCTL:-$root/target/debug/uqctl}
[ -x "$uqctl" ] || skip "no uqctl binary"

tmp=$(mktemp -d /tmp/uql.XXXXXX)
rt="$tmp/rt"; mkdir -m 700 "$rt"
pids=()
trap cleanup EXIT

"$root/tests/live/tools/build-uqinput.sh" "$tmp/uqinput" || skip "uqinput didn't build"

# Stub: the scope the launch runs in.
mkdir -p "$tmp/bin" "$tmp/data/applications" "$tmp/state/uq"
cat >"$tmp/bin/systemd-run" <<'SH'
#!/bin/sh
while [ $# -gt 0 ] && [ "$1" != -- ]; do shift; done
shift
exec "$@"
SH
chmod +x "$tmp/bin/systemd-run"
# Stubs: what a typed path opens with, noted in opened.log.
for opener in xdg-open dolphin; do
    printf '#!/bin/sh\necho "%s $*" >>"%s/opened.log"\n' "$opener" "$tmp" >"$tmp/bin/$opener"
    chmod +x "$tmp/bin/$opener"
done
printf '[Desktop Entry]\nType=Application\nName=Kitty\nExec=kitty\nIcon=utilities-terminal\n' >"$tmp/data/applications/kitty.desktop"
# Recents and the pinned squares, as the shell saves them.
printf '{"v":1,"pins":["","","","",""],"recents":["foot"]}' >"$tmp/state/uq/lookseedo.json"

# Files to search: Documents is a link to another drive, as on many setups.
mkdir -p "$tmp/home" "$tmp/drive/Documents/Taxes"
: >"$tmp/drive/Documents/Taxes/Tax_Return-2026.pdf"; : >"$tmp/drive/Documents/cv-final.odt"
ln -s "$tmp/drive/Documents" "$tmp/home/Documents"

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
live_wait_hypr
[ -n "$sig" ] || skip "Hyprland never opened its socket"
live_wait_wayland
[ -n "$wl" ] || skip "no Wayland socket"
[ -n "$(hc monitors -j | jq -r '.[0].name // empty')" ] || hc output create headless >/dev/null 2>&1
sleep 0.5
echo "hyprland: $(hc version -j | jq -r '.tag // .version')"
hc configerrors | grep -v '^\s*$' | sed 's/^/config error: /'

shell_env=(env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" HYPRLAND_INSTANCE_SIGNATURE="$sig"
    DBUS_SESSION_BUS_ADDRESS="unix:path=$tmp/bus" PATH="$tmp/bin:$(dirname "$uqctl"):$PATH"
    HOME="$tmp/home" XDG_CONFIG_HOME="$tmp/config" XDG_STATE_HOME="$tmp/state" XDG_DATA_HOME="$tmp/data" UQ_SEARCH_ROOTS="$tmp/home" QT_QPA_PLATFORM=wayland LC_ALL=C.UTF-8)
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
    mkdir -p "$cap/frames"
    shot() { env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" grim "$@" 2>/dev/null; }
    (n=0; while :; do shot "$cap/frames/$(printf %04d $n).png"; n=$((n + 1)); sleep 0.25; done) &
    grabber=$!; pids+=($!)
fi
still() { [ -n "$cap" ] && shot "$cap/lookseedo-$1.png"; }

live_start_input 1280 720
ipc() { "${shell_env[@]}" timeout 10 qs ipc -p "$root/shell" call uq "$1" lookseedo 2>/dev/null; }
layers() { hc layers -j | jq '[.. | objects | select(has("levels")) | .levels["3"][]? | select(.namespace == "uq-lookseedo")] | length'; }
wait_layers() { for _ in $(seq 1 40); do [ "$(layers)" -eq "$1" ] && return 0; sleep 0.2; done; return 1; }
active() { hc activewindow -j | jq -r '.class // ""'; }
bad=0

# --- 1. open: Recents and the pinned squares ------------------------------------------------
[ "$(ipc open)" = ok ] || fail "qs ipc open lookseedo did not answer ok"
wait_layers 1 || fail "no uq-lookseedo layer after opening"
sleep 1.5
hc layers -j | jq -c '.. | objects | select(has("levels")) | .levels["3"][]? | select(.namespace == "uq-lookseedo") | {x, y, w, h}'
still 1-home

# --- 2. an empty square opens the picker, which pins what is chosen ---------------------------
# Square 2: the squares sit under the pill (44), the Recent list and the Pinned heading.
read -r lx ly < <(hc layers -j | jq -r '.. | objects | select(has("levels")) | .levels["3"][]? | select(.namespace == "uq-lookseedo") | "\(.x) \(.y)"' | head -n1)
echo "layer at $lx,$ly"
# The squares sit under the pill (44), the Recent list (a heading and one row: foot is the only seeded
# app installed) and the Pinned heading; square 2 is the second of five.
sqy=$((ly + 44 + 5 + 12 + 57 + 5 + 22 + 5 + 38))
send "move $((lx + 12 + 135 + 38)) $sqy" "sleep 300" "button 272 down" "sleep 80" "button 272 up" "sleep 600"
drain; still 2-picker
send "type fo" "sleep 600"; drain; still 3-picker-typed
send "key Return" "sleep 800"; drain
saved=$(cat "$tmp/state/uq/lookseedo.json" 2>/dev/null)
echo "state after pinning: $saved"
echo "$saved" | jq -e '.pins[1] != ""' >/dev/null || check "no app was pinned to square 2 ($saved)"
still 4-pinned

# --- 3. typing a search hides Recents and the squares -----------------------------------------
send "type fo" "sleep 800"; drain; still 5-searching
send "key Escape" "sleep 600"; drain
wait_layers 0 || check "Escape did not close look=see>do_"

# --- 3b. documents: found by name through a linked Documents folder, several words in any order ---
ipc open >/dev/null; wait_layers 1 || fail "look=see>do_ did not reopen for the file search"
sleep 2
send "type return tax" "sleep 1000"; drain; still 5b-documents
send "key Escape" "sleep 600"; drain
wait_layers 0 || check "Escape did not close look=see>do_ after the file search"

# --- 3c. a typed path: Tab fills it in and steps into the folder, Enter opens it -----------------
ipc open >/dev/null; wait_layers 1 || fail "look=see>do_ did not reopen for the typed path"
sleep 1
send "type ~/Doc" "sleep 900"; drain; still 5c-path-typed
send "key Tab" "sleep 900"; drain; still 5d-path-completed
send "key Tab" "sleep 900"; drain; still 5e-path-stepped-in
send "key Return" "sleep 1200"; drain
wait_layers 0 || check "Enter on a typed folder did not close look=see>do_"
grep -qx "dolphin $tmp/home/Documents/Taxes" "$tmp/opened.log" 2>/dev/null \
    || check "the typed folder did not open in the file manager ($(cat "$tmp/opened.log" 2>/dev/null))"
# A file, with Enter straight after the last letter (inside the search's delay).
ipc open >/dev/null; wait_layers 1 || fail "look=see>do_ did not reopen for the typed file"
sleep 1
send "type ~/Documents/cv-final.odt" "key Return" "sleep 1500"; drain
wait_layers 0 || check "Enter on a typed file did not close look=see>do_"
grep -qx "xdg-open $tmp/home/Documents/cv-final.odt" "$tmp/opened.log" 2>/dev/null \
    || check "the typed file did not open in its default app ($(cat "$tmp/opened.log" 2>/dev/null))"
# Shift+Enter shows the file picked in its folder instead of opening it.
ipc open >/dev/null; wait_layers 1 || fail "look=see>do_ did not reopen for Shift+Enter"
sleep 1
send "type ~/Documents/cv-final.odt" "sleep 900"; drain; still 5f-path-file
send "mod shift down" "key Return" "mod shift up" "sleep 1500"; drain
wait_layers 0 || check "Shift+Enter on a file did not close look=see>do_"
grep -qx "dolphin --select $tmp/home/Documents/cv-final.odt" "$tmp/opened.log" 2>/dev/null \
    || check "Shift+Enter did not show the file in its folder ($(cat "$tmp/opened.log" 2>/dev/null))"
echo "opened: $(tr '\n' ';' <"$tmp/opened.log" 2>/dev/null)"

# --- 3d. maths: the calculator panel; a key clicked on the pad types it, Enter copies -----------
ipc open >/dev/null; wait_layers 1 || fail "look=see>do_ did not reopen for the calculator"
sleep 1
send "type what is 6 times" "sleep 900"; drain; still 5g-calc-pending
send "type  7" "sleep 900"; drain; still 5h-calc
# The pad's = (bottom right, under the 640-wide pill) puts the answer in the field: =42.
send "move $((lx + 584)) $((ly + 282))" "sleep 300" "button 272 down" "sleep 80" "button 272 up" "sleep 900"; drain
still 5i-calc-equals
send "key Return" "sleep 900"; drain
if command -v wl-paste >/dev/null 2>&1; then
    got=$(env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" timeout 3 wl-paste --no-newline 2>/dev/null)
    [ "$got" = 42 ] || check "Enter on the calculator did not copy 42 (clipboard: $got)"
fi
[ "$(layers)" = 1 ] || check "copying the answer closed look=see>do_"
send "key Escape" "sleep 600"; drain
wait_layers 0 || check "Escape did not close look=see>do_ after the calculator"

# --- 4. a > command drops the terminal; Enter docks it under the pill --------------------------
ipc open >/dev/null; wait_layers 1 || fail "look=see>do_ did not reopen"
sleep 1
send "type > echo hello from look=see" "sleep 900"; drain; still 6-terminal-drop
before=$(hc clients -j | jq 'length')
send "key Return" "sleep 3000"; drain
after=$(hc clients -j | jq 'length')
[ "$after" -gt "$before" ] || check "Enter opened no terminal window ($before -> $after clients)"
kitty_json() { hc clients -j | jq -c '[.[] | select(.class == "kitty")][0] // empty'; }
term=$(kitty_json)
echo "terminal: $term"
[ -n "$term" ] || fail "no kitty window"
taddr=$(echo "$term" | jq -r .address)
[ "$(echo "$term" | jq -r '.floating')" = true ] || check "the terminal is not floating"
[ "$(echo "$term" | jq -r '.size[0]')" -ge 600 ] || check "the terminal is not as wide as the pill ($(echo "$term" | jq -c .size))"
[ "$(echo "$term" | jq -r '.size[1]')" -le 260 ] || check "the terminal is not the drop-down's height ($(echo "$term" | jq -c .size))"
[ "$(echo "$term" | jq -r '.at[1]')" -gt $((ly + 44)) ] || check "the terminal is not under the pill ($(echo "$term" | jq -c .at), pill at $ly)"
[ "$(layers)" = 1 ] || check "look=see>do_ closed when the terminal opened"
[ "$(active)" != kitty ] || check "the terminal took focus from look=see>do_"
docked_at=$(echo "$term" | jq -c '{at, size}')
still 7-terminal-open

# --- 5. clicking the terminal keeps look=see>do_ open, the terminal where it was ---------------
read -r tx ty < <(echo "$term" | jq -r '"\(.at[0] + 100) \(.at[1] + 100)"')
send "move $tx $ty" "sleep 300" "button 272 down" "sleep 80" "button 272 up" "sleep 1500"; drain
[ "$(layers)" = 1 ] || check "look=see>do_ closed when the terminal was clicked"
[ "$(active)" = kitty ] || check "the terminal is not focused after the click (active: $(active))"
[ "$(kitty_json | jq -c '{at, size}')" = "$docked_at" ] || check "the terminal moved or changed size when clicked ($(kitty_json | jq -c '{at, size}'), was $docked_at)"
[ "$(kitty_json | jq -r .floating)" = true ] || check "the terminal stopped floating when clicked"
still 8-terminal-focused

# --- 6. back in the pill, the next > command is a new tab in the same terminal -----------------
send "move $((lx + 200)) $((ly + 22))" "sleep 300" "button 272 down" "sleep 80" "button 272 up" "sleep 600"
send "mod ctrl down" "key a" "mod ctrl up" "type > echo second command" "sleep 900"; drain; still 9-second-command
before=$(hc clients -j | jq 'length')
send "key Return" "sleep 2500"; drain
after=$(hc clients -j | jq 'length')
[ "$after" = "$before" ] || check "the second command opened a window instead of a tab ($before -> $after clients)"
sockf=$(find "$rt" -maxdepth 1 -name 'uq-lookseedo-kitty-*.sock' | head -n1)
if [ -n "$sockf" ]; then
    tabs=$(env XDG_RUNTIME_DIR="$rt" kitty @ --to "unix:$sockf" ls 2>/dev/null | jq '[.[].tabs[]] | length')
    echo "kitty tabs: $tabs"
    [ "${tabs:-0}" = 2 ] || check "the docked kitty has ${tabs:-no} tabs, not 2"
else
    check "the docked kitty has no remote-control socket in $rt"
fi
[ "$(layers)" = 1 ] || check "look=see>do_ closed after the second command"
still 10-second-tab

# --- 7. Esc closes look=see>do_ and tucks the terminal away -------------------------------------
send "key Escape" "sleep 1200"; drain
wait_layers 0 || check "Escape did not close look=see>do_ with the terminal docked"
ws=$(hc clients -j | jq -r --arg a "$taddr" '.[] | select(.address == $a) | .workspace.name')
[ "$ws" = special:uq-lookseedo ] || check "the terminal was not tucked away when look=see>do_ closed (workspace $ws)"
still 11-tucked-away

# --- 8. opening look=see>do_ brings it back, docked as before ------------------------------------
# Another window first, for step 9 to click on.
hc dispatch 'hl.dsp.exec_cmd("foot")' >/dev/null
for _ in $(seq 1 30); do hc clients -j | jq -e '.[] | select(.class == "foot")' >/dev/null && break; sleep 0.2; done
sleep 1
ipc open >/dev/null; wait_layers 1 || fail "look=see>do_ did not reopen with a tucked-away terminal"
for f in 0 1 2 3 4 5; do sleep 0.08; still "12-back-$f"; done
sleep 1.2
back=$(kitty_json)
[ "$(echo "$back" | jq -r .workspace.name)" = "$(hc activeworkspace -j | jq -r .name)" ] || check "the terminal did not come back to the workspace shown ($(echo "$back" | jq -c .workspace))"
[ "$(echo "$back" | jq -c '{at, size}')" = "$docked_at" ] || check "the terminal came back somewhere else ($(echo "$back" | jq -c '{at, size}'), was $docked_at)"
[ "$(active)" != kitty ] || check "the terminal took focus when it came back"
still 13-back

# --- 9. a click on another window closes look=see>do_ and tucks the terminal away again -------
send "move 120 640" "sleep 300" "button 272 down" "sleep 80" "button 272 up" "sleep 1500"; drain
wait_layers 0 || check "a click elsewhere did not close look=see>do_"
ws=$(hc clients -j | jq -r --arg a "$taddr" '.[] | select(.address == $a) | .workspace.name')
[ "$ws" = special:uq-lookseedo ] || check "the terminal was not tucked away after a click elsewhere (workspace $ws)"
still 14-clicked-away

if [ -n "$grabber" ]; then
    sleep 0.5; kill "$grabber" 2>/dev/null
    command -v ffmpeg >/dev/null 2>&1 && ffmpeg -loglevel error -y -framerate 4 -i "$cap/frames/%04d.png" \
        -vf "scale=960:-1:flags=lanczos,split[a][b];[a]palettegen[p];[b][p]paletteuse" "$cap/lookseedo.gif" 2>&1 | tail -n 3
    rm -rf "$cap/frames"; ls -l "$cap"
fi
grep "lookseedo dock" "$tmp/qs.log"
echo "--- qs.log (tail)"; tail -n 12 "$tmp/qs.log"
[ "$bad" = 0 ] && echo "lookseedo-live: all checks held"
exit "$bad"
