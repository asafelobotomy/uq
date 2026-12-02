#!/usr/bin/env bash
# Dragging files out of an Electron app on a real (headless) Hyprland: a stand-in Electron app
# (tests/live/fixtures/electron-dnd) drags a file three ways (webContents.startDrag, an HTML drag
# with text/uri-list, DownloadURL) into Dolphin, a Qt 6 and a GTK 4 drop target, with Electron on
# Wayland and on X11 (XWayland). Then it aborts a drag (Escape, and a release over nothing) and
# checks that clicks still reach both windows afterwards. The pointer and keyboard are virtual
# (tests/live/tools/uqinput).
#
#   scripts/electron-dnd-live.sh [--modes wayland,x11] [--targets dolphin,qt,gtk] [--portal]
#
# What it showed (Hyprland 0.57.2, Electron 44, Qt 6, KF6):
# - On Wayland, every file drag reaches Dolphin, Qt and GTK apps, but only while the Documents
#   portal runs: Chromium hands files to Qt through it, and Qt doesn't fall back to the plain path
#   when it gets nothing. uqd checks the portal at login (START-005).
# - Under XWayland nothing reaches a Wayland app: Hyprland only bridges drags from Wayland to X11.
#   So forcing Electron onto X11 breaks dragging files out.
# - An aborted drag leaves input working.
#
# --portal runs the Documents portal (needs /dev/fuse and a setuid fusermount3) and then expects
# the Wayland drops above to land (ELECTRON_DND_EXPECT, CASE=dropped|nothing words, overrides).
# Prints one line per case and writes them to $UQ_CAPTURE_DIR/electron-dnd.md. Needs Hyprland,
# Xwayland, electron, dolphin, python-gobject + gtk4, python-pyqt6, jq, gcc, wayland,
# libxkbcommon and a DRM card. Exit 0 when it ran and the expectations held, 77 when this
# environment can't run it, 1 otherwise. ELECTRON_DND_SOURCES (default "file uri dl"),
# ELECTRON_DND_KEEP (keep the logs) and ELECTRON_DND_WLDEBUG (Wayland traces) help digging.
set -u
root=$(cd "$(dirname "$0")/.." && pwd)
# shellcheck source=scripts/lib-live.sh
. "$root/scripts/lib-live.sh"
modes="wayland,x11" targets="dolphin,qt,gtk"
while [ $# -gt 0 ]; do
    case "$1" in
        --modes) modes=${2:?}; shift ;;
        --targets) targets=${2:?}; shift ;;
        --portal) ELECTRON_DND_PORTAL=1 ;;
        *) echo "unknown option $1" >&2; exit 2 ;;
    esac
    shift
done
for bin in Hyprland hyprctl Xwayland electron dolphin python3 dbus-daemon jq gcc wayland-scanner; do
    command -v "$bin" >/dev/null 2>&1 || skip "$bin is not installed"
done
ls /dev/dri/card* >/dev/null 2>&1 || skip "no DRM device"
fix=$root/tests/live/fixtures/electron-dnd
tmp=$(mktemp -d /tmp/uqdnd.XXXXXX)
rt="$tmp/rt"; mkdir -m 700 "$rt"
pids=()
trap cleanup EXIT
live_logs=(hypr electron target)
bad=0
"$root/tests/live/tools/build-uqinput.sh" "$tmp/uqinput" || skip "uqinput didn't build"
dbus-daemon --session --address="unix:path=$tmp/bus" --nofork --nopidfile >"$tmp/dbus.log" 2>&1 &
pids+=($!)

cat >"$tmp/hypr.lua" <<LUA
require([[$root/config/hypr/base.lua]])
hl.monitor({ output = "", mode = "1280x720", position = "auto", scale = 1 })
hl.config({ general = { layout = "dwindle", gaps_in = 5, gaps_out = 12, border_size = 2 },
            misc = { disable_hyprland_logo = true, disable_splash_rendering = true },
            debug = { disable_logs = false } })
LUA
x_before=$(ls /tmp/.X11-unix 2>/dev/null)
env XDG_RUNTIME_DIR="$rt" LIBGL_ALWAYS_SOFTWARE=1 UQ_DEV_SESSION=1 Hyprland -c "$tmp/hypr.lua" >"$tmp/hypr.log" 2>&1 &
pids+=($!)
live_wait_hypr
[ -n "$sig" ] || skip "Hyprland never opened its socket"
live_wait_wayland
[ -n "$wl" ] || skip "no Wayland socket"
[ -n "$(hc monitors -j | jq -r '.[0].name // empty')" ] || hc output create headless >/dev/null 2>&1
sleep 1
echo "hyprland: $(hc version -j | jq -r '.tag // .version')  electron: $(electron --version 2>/dev/null)"
for _ in $(seq 1 30); do
    xd=$(comm -13 <(printf '%s\n' "$x_before" | sort) <(ls /tmp/.X11-unix 2>/dev/null | sort) | head -n1)
    [ -n "$xd" ] && break; sleep 0.2
done
display=":${xd#X}"
[ -n "$xd" ] || { echo "no Xwayland display: x11 mode skipped"; modes=${modes//x11/}; }
for _ in $(seq 1 15); do # Hyprland's first-run notice
    a=$(clients | jq -r '.[] | select(.class | test("hyprland")) | .address' | head -n1)
    [ -n "$a" ] && { hc dispatch "hl.dsp.window.close({ window = \"address:$a\" })" >/dev/null; sleep 0.5; break; }
    sleep 0.2
done
live_start_input 1280 720
# --portal (or ELECTRON_DND_PORTAL=1): run the Documents portal, as a real session has. Chromium
# hands files over through it, and Qt reads files from it when a drag offers it.
if [ -n "${ELECTRON_DND_PORTAL:-}" ]; then
    [ -x /usr/lib/xdg-document-portal ] && [ -e /dev/fuse ] || skip "no xdg-document-portal or /dev/fuse"
    env XDG_RUNTIME_DIR="$rt" DBUS_SESSION_BUS_ADDRESS="unix:path=$tmp/bus" /usr/lib/xdg-document-portal -r >"$tmp/portal.log" 2>&1 &
    pids+=($!); sleep 2
    grep -q " $rt/doc " /proc/self/mountinfo || skip "the Documents portal didn't mount: $(tail -n 2 "$tmp/portal.log")"
    : "${ELECTRON_DND_EXPECT:=wayland-dolphin-file=dropped wayland-dolphin-uri=dropped wayland-qt-file=dropped wayland-qt-uri=dropped wayland-gtk-file=dropped}"
fi

src=$tmp/src/drag-me.txt dest=$tmp/dest
mkdir -p "$tmp/src" "$dest"; echo "dragged" >"$src"
genv=(env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" DISPLAY="$display" HYPRLAND_INSTANCE_SIGNATURE="$sig"
    DBUS_SESSION_BUS_ADDRESS="unix:path=$tmp/bus" LIBGL_ALWAYS_SOFTWARE=1 XDG_CURRENT_DESKTOP=Hyprland HOME="$tmp/home")
mkdir -p "$tmp/home"

win() { # TITLE-REGEX -> "x y w h xwayland" of the first matching window
    clients | jq -r --arg t "$1" '[.[] | select(.title | test($t))][0] | select(.) | "\(.at[0]) \(.at[1]) \(.size[0]) \(.size[1]) \(.xwayland)"'
}
wait_win() { for _ in $(seq 1 75); do [ -n "$(win "$1")" ] && return 0; sleep 0.2; done; return 1; }
# point TITLE FX FY: layout coordinates at that fraction of the window.
point() { local x y w h; read -r x y w h _ <<<"$(win "$1")"; echo "$((x + w * $2 / 100)) $((y + h * $3 / 100))"; }
glide() { # X0 Y0 X1 Y1: move in 24 steps
    local i
    for i in $(seq 1 24); do send "move $(($1 + ($3 - $1) * i / 24)) $(($2 + ($4 - $2) * i / 24))" "sleep 30"; done
}
wiggle() { # X Y: small moves over the target, as a hand would (XDND wants motion after enter)
    local i
    for i in 1 2 3 4 5 6; do send "move $(($1 + (i % 2) * 12)) $(($2 + i * 3))" "sleep 120"; done
    send "move $1 $2" "sleep 400"
}
row() { printf '| %s | %s | %s | %s |\n' "$@" | tee -a "$tmp/report.md"; }
clicks() { grep -c '^DND click' "$tmp/electron.log"; }
active() { hc activewindow -j | jq -r '.title // ""'; }
expect() { # CASE RESULT: fail when ELECTRON_DND_EXPECT names CASE=other-result
    local want
    want=$(printf '%s\n' ${ELECTRON_DND_EXPECT:-} | sed -n "s/^$1=//p")
    [ -z "$want" ] || [ "$want" = "$2" ] || check "$1: wanted $want, got $2"
}

start_pair() { # MODE TARGET
    local flags=(--no-sandbox --disable-gpu)
    [ "$1" = x11 ] && flags+=(--ozone-platform=x11) || flags+=(--ozone-platform=wayland)
    "${genv[@]}" DND_FILE="$src" ${ELECTRON_DND_WLDEBUG:+WAYLAND_DEBUG=client} electron "${flags[@]}" "$fix/main.js" >"$tmp/electron.log" 2>&1 &
    epid=$!; pids+=("$epid")
    wait_win '^dnd-src$' || fail "the Electron window never opened ($1)"
    sleep 1.5
    case "$2" in
        dolphin) "${genv[@]}" QT_QPA_PLATFORM=wayland QT_LOGGING_RULES="kf.kio.*=true;qt.qpa.wayland*=true;kf.coreaddons*=true" dolphin --new-window "$dest" >"$tmp/target.log" 2>&1 &
                 ttitle='Dolphin|dest' ;;
        qt) "${genv[@]}" QT_QPA_PLATFORM=wayland ${ELECTRON_DND_WLDEBUG:+WAYLAND_DEBUG=client} python3 "$fix/qt-target.py" >"$tmp/target.log" 2>&1 &
            ttitle='^dnd-qt$' ;;
        gtk) "${genv[@]}" GDK_BACKEND=wayland GSK_RENDERER=cairo python3 "$fix/gtk-target.py" >"$tmp/target.log" 2>&1 &
             ttitle='^dnd-gtk$' ;;
    esac
    tpid=$!; pids+=("$tpid")
    wait_win "$ttitle" || fail "the $2 window never opened"
    sleep 2.5
    echo "windows: $(clients | jq -c '[.[] | {title, xwayland, at, size}]')"
}
stop_pair() { # keeps the logs in $UQ_CAPTURE_DIR when ELECTRON_DND_KEEP is set
    kill "$epid" "$tpid" 2>/dev/null; wait "$epid" "$tpid" 2>/dev/null; sleep 1
    [ -n "${ELECTRON_DND_KEEP:-}" ] && [ -n "${UQ_CAPTURE_DIR:-}" ] || return 0
    mkdir -p "$UQ_CAPTURE_DIR"; cp "$tmp/electron.log" "$UQ_CAPTURE_DIR/dnd-$m-$t-electron.log"
    cp "$tmp/target.log" "$UQ_CAPTURE_DIR/dnd-$m-$t-target.log"
}

drag_case() { # MODE TARGET SOURCE(file 25 25|uri 75 25|dl 25 75)
    local m=$1 t=$2 s=$3 sx sy tx ty before got entered=-
    case "$s" in file) set -- 25 25 ;; uri) set -- 75 25 ;; dl) set -- 25 75 ;; esac
    rm -f "$dest"/*; before=$(grep -cE 'GTKDROP|QTDROP' "$tmp/target.log")
    read -r sx sy <<<"$(point '^dnd-src$' "$1" "$2")"
    read -r tx ty <<<"$(point "$ttitle" 50 60)"
    send "move $sx $sy" "sleep 200" "button 272 down" "sleep 150"
    glide "$sx" "$sy" "$((sx + 40))" "$((sy + 40))"
    glide "$((sx + 40))" "$((sy + 40))" "$tx" "$ty"
    wiggle "$tx" "$ty"
    [ "$t" = dolphin ] && send "mod ctrl down" "sleep 300"
    send "button 272 up" "sleep 200"
    [ "$t" = dolphin ] && send "mod ctrl up"
    send "sleep 1500"; drain
    case "$t" in
        dolphin) got=$(ls "$dest" | tr '\n' ' ') ;;
        *) got=$(grep -E 'GTKDROP|QTDROP' "$tmp/target.log" | tail -n +"$((before + 1))" | grep -E ' (files|text) ' | head -n1 | cut -c8-)
           entered=$(grep -E 'GTKDROP|QTDROP' "$tmp/target.log" | tail -n +"$((before + 1))" | grep -cE ' (formats|enter) ') ;;
    esac
    local res=dropped
    [ -n "$got" ] || res=nothing
    row "$m" "$t" "$s" "$res ${got:+($got)} entered=$entered"
    expect "$m-$t-$s" "$res"
    send "move 640 700" "sleep 500"; drain
}

abort_case() { # MODE TARGET HOW(escape|nowhere)
    local m=$1 t=$2 how=$3 sx sy tx ty px py c0 res=ok
    read -r sx sy <<<"$(point '^dnd-src$' 25 25)"
    read -r tx ty <<<"$(point "$ttitle" 50 60)"
    read -r px py <<<"$(point '^dnd-src$' 75 75)"
    send "move $sx $sy" "sleep 200" "button 272 down" "sleep 150"
    glide "$sx" "$sy" "$((sx + 40))" "$((sy + 40))"
    if [ "$how" = escape ]; then
        glide "$((sx + 40))" "$((sy + 40))" "$tx" "$ty"
        send "sleep 500" "key Escape" "sleep 500" "button 272 up"
    else # let go over the click pad, which takes no drops
        glide "$((sx + 40))" "$((sy + 40))" "$px" "$py"
        send "sleep 500" "button 272 up"
    fi
    send "sleep 1000"; drain
    # Does a click still reach the target, then Electron?
    send "move $tx $ty" "sleep 200" "button 272 down" "sleep 80" "button 272 up" "sleep 700"; drain
    local errs=()
    [[ "$(active)" =~ $ttitle ]] || errs+=("click on $t didn't focus it (active: $(active))")
    c0=$(clicks)
    send "move $px $py" "sleep 200" "button 272 down" "sleep 80" "button 272 up" "sleep 700"; drain
    [ "$(clicks)" -gt "$c0" ] || errs+=("click on Electron didn't arrive")
    [ ${#errs[@]} -eq 0 ] || res=$(IFS=';'; echo "${errs[*]}")
    row "$m" "$t" "abort-$how" "input after: $res"
    [ "$res" = ok ] || check "$m-$t-abort-$how: $res"
}

printf '| Electron on | Target | Drag | Result |\n|---|---|---|---|\n' | tee "$tmp/report.md"
for m in ${modes//,/ }; do
    for t in ${targets//,/ }; do
        start_pair "$m" "$t"
        srcs=${ELECTRON_DND_SOURCES:-file uri dl}
        for s in ${srcs//,/ }; do drag_case "$m" "$t" "$s"; done
        abort_case "$m" "$t" escape
        abort_case "$m" "$t" nowhere
        echo "--- electron log ($m $t)"; grep '^DND' "$tmp/electron.log" | tr '\n' ' '; echo
        grep -E 'GTKDROP formats|QTDROP (enter|data)' "$tmp/target.log" | cut -c1-260 | sort | uniq -c
        grep -iE 'drag|dnd|offer|portal|mime' "$tmp/target.log" | grep -v GTKDROP | sort | uniq -c | tail -n 15
        stop_pair
    done
done
echo "--- Hyprland's drag lines"
grep -ihE 'drag|dnd|offer|data.?source|selection' "$tmp/hypr.log" "$rt"/hypr/*/hyprland.log 2>/dev/null | cut -c1-220 | sort | uniq -c | sort -rn | head -n 40
[ -n "${UQ_CAPTURE_DIR:-}" ] && { mkdir -p "$UQ_CAPTURE_DIR"; cp "$tmp/report.md" "$UQ_CAPTURE_DIR/electron-dnd.md"
    [ -n "${ELECTRON_DND_KEEP:-}" ] && cp "$rt"/hypr/*/hyprland.log "$UQ_CAPTURE_DIR/dnd-hyprland.log"; }
exit "$bad"
