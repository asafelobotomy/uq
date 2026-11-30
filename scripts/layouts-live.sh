#!/usr/bin/env bash
# Every window layout end to end, on a real (headless) Hyprland with the real shell and the
# default shortcuts pressed on a virtual keyboard (tests/live/tools/uqinput).
#
#   scripts/layouts-live.sh
#
# On one workspace per layout (dwindle, master, scrolling, monocle, grid, columns), with four
# windows: where the layout puts them, Super+arrows (focus), with Shift (move) and with Ctrl
# (resize), the resize grips in the gaps, and Super+V (float and tile again). Screenshots go to
# UQ_CAPTURE_DIR when it is set. Exit 77 = skipped.
set -u
root=$(cd "$(dirname "$0")/.." && pwd)

skip() { echo "SKIP: $*"; exit 77; }
for bin in Hyprland hyprctl qs dbus-daemon jq foot socat gcc wayland-scanner python3; do
    command -v "$bin" >/dev/null 2>&1 || skip "$bin is not installed"
done
ls /dev/dri/card* >/dev/null 2>&1 || skip "no DRM device"
uqctl=${UQCTL:-$root/target/debug/uqctl}
[ -x "$uqctl" ] || skip "no uqctl binary"

tmp=$(mktemp -d /tmp/uqw.XXXXXX)
rt="$tmp/rt"; mkdir -m 700 "$rt"
pids=()
cleanup() { for p in "${pids[@]}"; do kill "$p" 2>/dev/null; done; wait 2>/dev/null; rm -rf "$tmp"; }
trap cleanup EXIT
fail() { echo "FAIL: $*"; for f in hypr qs; do [ -f "$tmp/$f.log" ] && { echo "--- $f.log"; grep -v 'frame rendered\|qt.scenegraph' "$tmp/$f.log" | tail -n 40; }; done; exit 1; }
bad=0
check() { echo "FAIL: $*"; bad=1; }
cap=${UQ_CAPTURE_DIR:-}
[ -n "$cap" ] && mkdir -p "$cap"

"$root/tests/live/tools/build-uqinput.sh" "$tmp/uqinput" || skip "uqinput didn't build"

cp -r "$root/shell" "$tmp/shell"

dbus-daemon --session --address="unix:path=$tmp/bus" --nofork --nopidfile >"$tmp/dbus.log" 2>&1 &
pids+=($!)

cat >"$tmp/hypr.lua" <<LUA
require([[$root/config/hypr/base.lua]])
hl.monitor({ output = "", mode = "1280x720", position = "auto", scale = 1 })
hl.config({ general = { gaps_in = 5, gaps_out = 12, border_size = 2 },
            misc = { disable_hyprland_logo = true, disable_splash_rendering = true } })
LUA
env XDG_RUNTIME_DIR="$rt" LIBGL_ALWAYS_SOFTWARE=1 UQ_DEV_SESSION=1 Hyprland -c "$tmp/hypr.lua" >"$tmp/hypr.log" 2>&1 &
hypr_pid=$!; pids+=($hypr_pid)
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

env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" HYPRLAND_INSTANCE_SIGNATURE="$sig" \
    DBUS_SESSION_BUS_ADDRESS="unix:path=$tmp/bus" PATH="$(dirname "$uqctl"):$PATH" XDG_STATE_HOME="$tmp/state" \
    QT_QPA_PLATFORM=wayland LC_ALL=C.UTF-8 QSG_RENDER_TIMING=1 \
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
        sleep 0.05
    done
    fail "uqinput didn't finish its commands ($(tail -n 3 "$tmp/uqinput.out"))"
}
send "move 640 400"; drain

# ---- helpers ----------------------------------------------------------------------------------
clients() { hc clients -j; }
addr_of() { clients | jq -r --arg t "$1" '.[] | select(.title == $t) | .address'; }
active() { hc activewindow -j | jq -r '.title // ""'; }
snap() { clients | jq -r --arg l "$1" '.[] | select(.workspace.id == '"$ws"') | "\($l) \(.title) at=\(.at|join(",")) size=\(.size|join(",")) fl=\(.floating) fs=\(.fullscreen) hid=\(.hidden)"' | sort; echo "$1 active=$(active) grips=$(hc layers -j | jq '[.. | objects | select(.namespace? == "uq-resize")] | length')"; }
open_window() {
    env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" LIBGL_ALWAYS_SOFTWARE=1 foot -T "$1" sleep 900 >"$tmp/foot-$1.log" 2>&1 &
    pids+=($!)
    for _ in $(seq 1 100); do [ -n "$(addr_of "$1")" ] && return 0; sleep 0.1; done
    fail "$1 never opened"
}
shot() { [ -n "$cap" ] && env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" grim "$cap/layouts-$1.png" 2>/dev/null; return 0; }
settle() { sleep "${1:-1.2}"; }
keys() { # "super shift" Left
    local m; for m in $1; do send "mod $m down"; done
    send "sleep 60" "key $2" "sleep 60"
    for m in $1; do send "mod $m up"; done
    drain; settle
}
lua() { hc eval "$1"; }

gap_drag() { # x y dx dy : press at x,y in a gap and drag
    send "move $(($1 - 30)) $2" "sleep 150" "move $1 $2" "sleep 400" "button 272 down" "sleep 100"
    local i; for i in $(seq 1 10); do send "move $(($1 + $3 * i / 10)) $(($2 + $4 * i / 10))" "sleep 30"; done
    send "sleep 200" "button 272 up"; drain; settle
}
win() { clients | jq -r --arg t "$1" --arg k "$2" '.[] | select(.title == $t) | {x: .at[0], y: .at[1], w: .size[0], h: .size[1], floating: .floating, geo: "\(.at[0]),\(.at[1]) \(.size[0])x\(.size[1])"} | .[$k]'; }
focus() { hc dispatch "hl.dsp.focus({ window = \"address:$(addr_of "$1")\" })" >/dev/null; settle 0.5; }
# Distinct values of at[0] (k=0) or at[1] (k=1) among the workspace's tiled windows.
distinct() { clients | jq --argjson k "$1" '[.[] | select(.workspace.id == '"$ws"' and .floating == false) | .at[$k]] | unique | length'; }
# The tiled windows on the workspace that overlap another or reach outside the screen.
untidy() {
    clients | jq -r '[.[] | select(.workspace.id == '"$ws"' and .floating == false)] as $w
        | [range(0; $w | length) as $i | $w[$i] as $a
            | (if $a.at[0] < 0 or $a.at[1] < 0 or $a.at[0] + $a.size[0] > 1280 or $a.at[1] + $a.size[1] > 720 then "\($a.title) is off the screen" else empty end),
              (range($i + 1; $w | length) as $j | $w[$j] as $b
                | if $a.at[0] < $b.at[0] + $b.size[0] and $b.at[0] < $a.at[0] + $a.size[0]
                     and $a.at[1] < $b.at[1] + $b.size[1] and $b.at[1] < $a.at[1] + $a.size[1]
                  then "\($a.title) overlaps \($b.title)" else empty end)] | join("; ")'
}
near() { [ $(( $1 - $2 )) -le 3 ] && [ $(( $2 - $1 )) -le 3 ]; }

# What Hyprland's Lua gives for a window and a screen (uq.float and uq.resize in base.lua read these).
lua 'local f = io.open("'"$tmp"'/api.txt", "w")
for name, get in pairs({ monitor = hl.get_active_monitor, workspace = hl.get_active_workspace }) do
  local o = get()
  for _, k in ipairs({ "width", "height", "scale", "x", "y", "size", "position", "id", "name", "tiled_layout" }) do
    local ok, v = pcall(function() return o[k] end)
    f:write(name, ".", k, " = ", tostring(ok and v), "\n")
  end
end
f:close()' >/dev/null
sed 's/^/  lua: /' "$tmp/api.txt" 2>/dev/null

ws=1
n=0
for layout in dwindle master scrolling monocle lua:grid lua:columns; do
    n=$((n + 1)); ws=$n; tag=${layout#lua:}
    echo "=========== $tag (workspace $ws)"
    lua "hl.workspace_rule({ workspace = \"$ws\", layout = \"$layout\" })" >/dev/null
    hc dispatch "hl.dsp.focus({ workspace = $ws })" >/dev/null; settle 0.6
    for w in a b c d; do open_window "$tag-$w"; settle 0.8; done
    snap "  open"; shot "$tag"
    a="$tag-a"; d="$tag-d"

    # Where the layout puts four windows.
    case $tag in
    dwindle|master|grid|columns)
        u=$(untidy); [ -z "$u" ] || check "$tag: $u" ;;
    esac
    case $tag in
    master)  [ "$(win "$a" h)" -gt 600 ] && [ "$(distinct 0)" = 2 ] || check "master: one tall window and a stack beside it expected" ;;
    monocle) [ "$(distinct 0)" = 1 ] && [ "$(win "$d" w)" -gt 1200 ] || check "monocle: every window should fill the screen" ;;
    grid)    [ "$(distinct 0)" = 2 ] && [ "$(distinct 1)" = 2 ] || check "grid: two rows of two expected" ;;
    columns) [ "$(distinct 0)" = 4 ] && [ "$(distinct 1)" = 1 ] || check "columns: four columns side by side expected" ;;
    scrolling) [ "$(win "$d" x)" -ge 0 ] && [ $(( $(win "$d" x) + $(win "$d" w) )) -le 1280 ] || check "scrolling: the focused window should be on screen" ;;
    esac

    # Super+arrows: focus moves in every layout (through the windows in monocle).
    [ "$(active)" = "$d" ] || check "$tag: the window opened last should be focused (it is $(active))"
    keys super Left
    [ "$(active)" != "$d" ] || check "$tag: Super+Left didn't move focus"
    if [ "$tag" = monocle ]; then
        keys super Right
        [ "$(active)" = "$d" ] || check "monocle: Super+Right should come back to $d (it is $(active))"
        shot "$tag-cycled"
    fi

    # Super+Shift+arrows: the window moves, and comes back.
    focus "$d"; g0=$(win "$d" geo)
    if [ "$tag" != monocle ]; then
        keys "super shift" Left
        [ "$(win "$d" x)" -lt "${g0%%,*}" ] || check "$tag: Super+Shift+Left didn't move $d left ($g0, now $(win "$d" geo))"
        [ "$(active)" = "$d" ] || check "$tag: the moved window should keep focus"
        keys "super shift" Right
        [ "$(win "$d" geo)" = "$g0" ] || check "$tag: Super+Shift+Right didn't bring $d back ($g0, now $(win "$d" geo))"
    fi
    case $tag in
    dwindle|master|grid)
        y0=$(win "$d" y)
        keys "super shift" Up
        [ "$(win "$d" y)" -lt "$y0" ] || check "$tag: Super+Shift+Up didn't move $d up"
        y1=$(win "$d" y)
        keys "super shift" Down
        # Back down; dwindle swaps with whichever window is below, so not always the same place.
        [ "$(win "$d" y)" -gt "$y1" ] || check "$tag: Super+Shift+Down didn't move $d down" ;;
    esac

    # Super+Ctrl+arrows: wider and narrower mean the focused window, whichever side it is on.
    case $tag in
    dwindle|master|scrolling)
        for t in "$d" "$a" "$tag-c"; do
            # The first scrolling window is Full (maximized), which has no wider.
            [ "$tag" = scrolling ] && [ "$t" = "$a" ] && continue
            focus "$t"; w0=$(win "$t" w)
            keys "super ctrl" Right
            [ "$(win "$t" w)" -gt $((w0 + 20)) ] || check "$tag: Super+Ctrl+Right didn't make $t wider ($w0, now $(win "$t" w))"
            keys "super ctrl" Left
            near "$(win "$t" w)" "$w0" || check "$tag: Super+Ctrl+Left didn't bring $t back to $w0 (now $(win "$t" w))"
        done ;;
    grid|columns|monocle)
        # No grips where the layout sizes the windows itself.
        [ "$(hc layers -j | jq '[.. | objects | select(.namespace? == "uq-resize")] | length')" = 0 ] \
            || check "$tag: resize grips are shown, and would move nothing"
        focus "$d"; keys "super ctrl" Right
        [ "$(win "$d" geo)" = "$g0" ] || check "$tag: Super+Ctrl+Right should leave the layout's own sizes alone" ;;
    esac

    # The grips in the gaps: between columns and between rows.
    case $tag in
    dwindle|master)
        focus "$a"; w0=$(win "$a" w)
        gap_drag $(( $(win "$a" x) + w0 + 7 )) 360 100 0
        [ "$(win "$a" w)" -gt $((w0 + 60)) ] || check "$tag: dragging the gap beside $a didn't make it wider ($w0, now $(win "$a" w))"
        shot "$tag-grip"
        # Rows have a grip where windows are stacked at one width (master's stack).
        if [ "$tag" = master ]; then
            b="$tag-b"; h0=$(win "$b" h)
            gap_drag $(( $(win "$b" x) + 100 )) $(( $(win "$b" y) + h0 + 7 )) 0 60
            [ "$(win "$b" h)" -gt $((h0 + 30)) ] || check "$tag: dragging the gap under $b didn't make it taller ($h0, now $(win "$b" h))"
        fi ;;
    esac

    # Super+V: the window floats in the middle of the screen at a size that shows it floats,
    # keeps the keyboard, and tiles again.
    focus "$d"; ev0=$(wc -l <"$tmp/events.log")
    # Who moves focus, should it move: every focus change with the Lua that was running.
    lua 'uq_trace = io.open("'"$tmp"'/trace-'"$tag"'.txt", "w")
uq_trace_sub = hl.on("window.active", function(w)
  uq_trace:write(os.clock(), " active ", tostring(w and w.title), "\n", debug.traceback(), "\n"); uq_trace:flush()
end)' >/dev/null
    keys super v; shot "$tag-float"
    lua 'if uq_trace_sub then pcall(function() uq_trace_sub:remove() end) end' >/dev/null
    f="$tag: Super+V"
    [ "$(win "$d" floating)" = true ] || check "$f didn't float $d"
    if [ "$(active)" != "$d" ]; then
        check "$f: the floated window lost the keyboard (to $(active))"
        snap "  float"
        sed 's/^/    trace: /' "$tmp/trace-$tag.txt" 2>/dev/null | head -n 60
        tail -n +$((ev0 + 1)) "$tmp/events.log" | cut -d' ' -f2- | grep -v "^activelayout\|^windowtitle" | head -n 20 | sed 's/^/    ev: /'
    fi
    fx=$(win "$d" x); fy=$(win "$d" y); fw=$(win "$d" w); fh=$(win "$d" h)
    [ "$fx" -ge 0 ] && [ "$fy" -ge 0 ] && [ $((fx + fw)) -le 1280 ] && [ $((fy + fh)) -le 720 ] \
        || check "$f left $d partly off the screen ($(win "$d" geo))"
    [ "$fw" -le 1024 ] || check "$f left $d as wide as the screen ($(win "$d" geo))"
    focus "$d"
    keys "super shift" Right
    [ "$(win "$d" x)" -gt "$fx" ] || check "$tag: Super+Shift+Right didn't move the floating window"
    keys "super ctrl" Right
    [ "$(win "$d" w)" -gt "$fw" ] || check "$tag: Super+Ctrl+Right didn't widen the floating window"
    keys super v
    [ "$(win "$d" floating)" = false ] || check "$f again didn't tile $d"
    [ "$(clients | jq '[.[] | select(.workspace.id == '"$ws"' and .floating)] | length')" = 0 ] \
        || check "$f again floated another window"
done

warned=$(grep -c 'uq\[WIN-001\]' "$tmp/qs.log")
[ "$warned" = 0 ] || { check "the shell logged $warned window errors"; grep 'uq\[WIN-001\]' "$tmp/qs.log" | head -n 10; }
errs=$(hc configerrors | grep -v '^\s*$')
[ -z "$errs" ] || check "Hyprland reports config errors: $errs"
[ "$bad" = 0 ] || fail "layouts"
echo "PASS: layouts"
