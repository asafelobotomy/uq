#!/usr/bin/env bash
# The app menu's right-click menu on a real (headless) Hyprland with the real shell and uqd, driven
# by a virtual keyboard and pointer (tests/live/tools/uqinput): a right-click on an app opens it,
# one of the app's own actions runs that action's command, Add to favourites saves the pin, a
# Flatpak's Uninstall… asks first and then removes it, and a package's Uninstall… hands it to
# bindaru. Shift+F10 opens the same menu from the keyboard.
#
#   scripts/appmenu-live.sh
#
# With UQ_CAPTURE_DIR set (CI does) it keeps a screenshot of each step and a GIF of the whole run.
# Needs the same as scripts/drag-live.sh. pacman, flatpak, bindaru-gui and the apps are stubs
# that note what they were asked in opened.log; systemd-run (the launch scope) is a stub that just
# runs the command. Exit 0 when it ran and the checks held; 77 when this environment can't run it;
# 1 when a check failed.
set -u
root=$(cd "$(dirname "$0")/.." && pwd)
# shellcheck source=scripts/lib-live.sh
. "$root/scripts/lib-live.sh"
live_logs=(hypr qs uqd)

for bin in Hyprland hyprctl qs dbus-daemon jq busctl socat gcc wayland-scanner; do
    command -v "$bin" >/dev/null 2>&1 || skip "$bin is not installed"
done
ls /dev/dri/card* >/dev/null 2>&1 || skip "no DRM device"
uqctl=${UQCTL:-$root/target/debug/uqctl}
[ -x "$uqctl" ] || skip "no uqctl binary"
uqd=${UQD:-$root/target/debug/uqd}
[ -x "$uqd" ] || skip "no uqd binary"

tmp=$(mktemp -d /tmp/uqam.XXXXXX)
rt="$tmp/rt"; mkdir -m 700 "$rt"
pids=()
trap cleanup EXIT

"$root/tests/live/tools/build-uqinput.sh" "$tmp/uqinput" || skip "uqinput didn't build"

# --- stubs and apps ---------------------------------------------------------------------------
apps="$tmp/sys/applications"
mkdir -p "$tmp/bin" "$apps" "$tmp/data/applications" "$tmp/state/uq" "$tmp/home"
cat >"$tmp/bin/systemd-run" <<'SH'
#!/bin/sh
while [ $# -gt 0 ] && [ "$1" != -- ]; do shift; done
shift
exec "$@"
SH
for stub in fox paint bindaru-gui; do
    printf '#!/bin/sh\necho "%s $*" >>"%s/opened.log"\n' "$stub" "$tmp" >"$tmp/bin/$stub"
done
# pacman owns Fox's entry; flatpak "removes" Paint by deleting its entry, as the real export goes.
printf '#!/bin/sh\ncase "$*" in *fox.desktop*) echo fox ;; *) exit 1 ;; esac\n' >"$tmp/bin/pacman"
printf '#!/bin/sh\necho "flatpak $*" >>"%s/opened.log"\nrm -f "%s/com.example.Paint.desktop"\n' "$tmp" "$apps" >"$tmp/bin/flatpak"
chmod +x "$tmp/bin/"*
cat >"$apps/fox.desktop" <<'D'
[Desktop Entry]
Type=Application
Name=Fox Browser
Exec=fox %u
Icon=web-browser
Actions=new-window;private;
[Desktop Action new-window]
Name=New Window
Exec=fox --new-window
[Desktop Action private]
Name=New Private Window
Exec=fox --private-window
D
printf '[Desktop Entry]\nType=Application\nName=Paint Studio\nExec=paint\nIcon=applications-graphics\nX-Flatpak=com.example.Paint\n' >"$apps/com.example.Paint.desktop"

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

# A real uqd on the private bus, so favourites are saved and the shell reads them back.
mkdir -p "$tmp/config/hypr/uq" "$tmp/share"
ln -s "$root/config/hypr" "$tmp/share/hypr"; ln -s "$root/themes" "$tmp/share/themes"; ln -s "$root/templates" "$tmp/share/templates"
touch "$tmp/config/hypr/uq/generated.lua" "$tmp/config/hypr/uq/user.lua"
shell_env=(env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" HYPRLAND_INSTANCE_SIGNATURE="$sig"
    DBUS_SESSION_BUS_ADDRESS="unix:path=$tmp/bus" PATH="$tmp/bin:$(dirname "$uqctl"):$PATH"
    HOME="$tmp/home" XDG_CONFIG_HOME="$tmp/config" UQ_DATA_DIR="$tmp/share"
    XDG_DATA_DIRS="$tmp/sys:/usr/share" XDG_STATE_HOME="$tmp/state" XDG_DATA_HOME="$tmp/data"
    QT_QPA_PLATFORM=wayland LC_ALL=C.UTF-8 UQ_DEV_SESSION=1)
"${shell_env[@]}" "$uqd" >"$tmp/uqd.log" 2>&1 &
pids+=($!)
for _ in $(seq 1 100); do
    env DBUS_SESSION_BUS_ADDRESS="unix:path=$tmp/bus" busctl --user status org.uq.Desktop1 >/dev/null 2>&1 && break; sleep 0.1
done
env DBUS_SESSION_BUS_ADDRESS="unix:path=$tmp/bus" busctl --user status org.uq.Desktop1 >/dev/null 2>&1 || fail "uqd never came up: $(tail -n 5 "$tmp/uqd.log")"
"${shell_env[@]}" qs -p "$root/shell" --no-duplicate >"$tmp/qs.log" 2>&1 &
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
still() { [ -n "$cap" ] && shot "$cap/appmenu-$1.png"; }

live_start_input 1280 720
ipc() { "${shell_env[@]}" timeout 10 qs ipc -p "$root/shell" call uq "$1" appmenu 2>/dev/null; }
opened() { cat "$tmp/opened.log" 2>/dev/null; }
wait_opened() { for _ in $(seq 1 30); do grep -qF -- "$1" "$tmp/opened.log" 2>/dev/null && return 0; sleep 0.2; done; return 1; }
bad=0

read -r lx ly < <(hc layers -j | jq -r '.. | objects | select(has("levels")) | .levels[]?[]? | select(.namespace == "uq-appmenu") | "\(.x) \(.y)"' | head -n1)
[ -n "${lx:-}" ] || fail "no uq-appmenu layer"
# The first app of the grid: the card's margin, the categories (112), the rule and the cell's middle.
cx=$((lx + 179)); cy=$((ly + 86))
echo "app menu at $lx,$ly; first app at $cx,$cy"
# open_with TEXT: the app menu, searched for TEXT, so that app is the first of the grid.
open_with() {
    ipc open >/dev/null; sleep 1.2
    send "type $1" "sleep 700"; drain
}
right_click() { send "move $cx $cy" "sleep 250" "button 273 down" "sleep 80" "button 273 up" "sleep 900"; drain; }

# --- 1. a right-click on an app: Open, its own actions, favourites, Uninstall… ------------------
open_with fox; right_click; still 1-menu
# --- 2. one of its own actions runs that action's command ----------------------------------------
send "key Down" "key Down" "sleep 200" "key Return" "sleep 1500"; drain
wait_opened "fox --private-window" || check "New Private Window did not run fox --private-window ($(opened))"
# --- 3. Add to favourites, from the keyboard (Shift+F10), is saved -------------------------------
open_with fox
send "mod shift down" "key F10" "mod shift up" "sleep 900"; drain; still 3-keyboard-menu
# Open, New Window, New Private Window, (rule), Add to favourites.
send "key Down" "key Down" "key Down" "sleep 200" "key Return" "sleep 1500"; drain
# uqd's own state file: the restore point it keeps for a new version holds an older pinned line.
pins=$(grep -h '^pinned' "$tmp/state/uq/state.toml" 2>/dev/null | head -n1)
echo "saved: $pins"
echo "$pins" | grep -q '"fox"' || check "Add to favourites did not save fox ($pins)"
ipc close >/dev/null; sleep 0.5
# --- 4. a Flatpak asks first, then goes ----------------------------------------------------------
open_with paint; right_click; still 4-flatpak-menu
# Open, (rule), Add to favourites, Uninstall….
send "key Up" "sleep 200" "key Return" "sleep 800"; drain; still 5-flatpak-confirm
grep -q flatpak "$tmp/opened.log" 2>/dev/null && check "the Flatpak was removed before it was confirmed"
send "key Return" "sleep 2000"; drain; still 6-flatpak-gone
wait_opened "flatpak uninstall --noninteractive --system -- com.example.Paint" \
    || check "confirming did not run flatpak uninstall ($(opened))"
ipc close >/dev/null; sleep 0.5
# --- 5. a package goes to bindaru -----------------------------------------------------------------
open_with fox; right_click
# The last row, Uninstall…, by the pointer: the menu opened at the click.
send "move $((cx + 60)) $((cy + 142))" "sleep 400"; drain; still 7-package-uninstall
send "button 272 down" "sleep 80" "button 272 up" "sleep 1500"; drain
wait_opened "bindaru-gui --remove fox" || check "Uninstall… did not hand fox to bindaru ($(opened))"
echo "opened: $(tr '\n' ';' <"$tmp/opened.log" 2>/dev/null)"

if [ -n "$grabber" ]; then
    sleep 0.5; kill "$grabber" 2>/dev/null
    command -v ffmpeg >/dev/null 2>&1 && ffmpeg -loglevel error -y -framerate 4 -i "$cap/frames/%04d.png" \
        -vf "scale=960:-1:flags=lanczos,split[a][b];[a]palettegen[p];[b][p]paletteuse" "$cap/appmenu.gif" 2>&1 | tail -n 3
    rm -rf "$cap/frames"
fi
grep -a "uq\[LAUNCH" "$tmp/qs.log"
echo "--- qs.log (tail)"; tail -n 12 "$tmp/qs.log"
[ "$bad" = 0 ] && echo "appmenu-live: all checks held"
exit "$bad"
