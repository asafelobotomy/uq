#!/usr/bin/env bash
# Probe: what a real `pacman -U` of the uq package does to a running Hyprland on the uQ config.
# Run as root in a throwaway archlinux container given one DRM card (vkms), like
# tests/live/ci-in-container.sh. Installs released uq packages, starts Hyprland and the packaged
# uqd as user `tester`, then upgrades and downgrades uq while recording Hyprland's binds and
# config errors every 0.1 s.
set -u
card=${SMOKE_CARD:?SMOKE_CARD must name the DRM card passed to the container}
old=${UQ_OLD:-0.3.69} new=${UQ_NEW:-0.3.70}
pacman -Syu --noconfirm --needed hyprland jq seatd socat dbus curl >/dev/null || exit 1
id tester >/dev/null 2>&1 || useradd -m -u "${SMOKE_UID:-1000}" tester
chmod 666 "$card"
SEATD_VTBOUND=0 seatd -u tester -l error &
w=/tmp/up; mkdir -p "$w"; chmod 755 "$w"
for v in "$old" "$new"; do
    curl -sSLf -o "$w/uq-$v.pkg.tar.zst" "https://github.com/asafelobotomy/uq/releases/download/v$v/uq-$v-1-x86_64.pkg.tar.zst" || exit 1
done
pacman -U --noconfirm -dd "$w/uq-$old.pkg.tar.zst" >/dev/null || exit 1

h=/home/tester
rt=/tmp/rt; mkdir -p "$rt"; chown tester "$rt"; chmod 700 "$rt"
install -d -o tester "$h/.config/hypr/uq" "$w/log"
cat >"$h/.config/hypr/hyprland.lua" <<'LUA'
require("/usr/share/uq/hypr/base.lua")
require("./uq/generated.lua")
require("./uq/user.lua")
LUA
cat >"$h/.config/hypr/uq/user.lua" <<'LUA'
hl.monitor({ output = "", mode = "1280x720", position = "auto", scale = 1 })
hl.config({ misc = { disable_hyprland_logo = true, disable_splash_rendering = true } })
LUA
touch "$h/.config/hypr/uq/generated.lua"
chown -R tester "$h/.config" "$w/log"

as() { runuser -u tester -- env HOME="$h" XDG_RUNTIME_DIR="$rt" LIBSEAT_BACKEND=seatd \
    DBUS_SESSION_BUS_ADDRESS="unix:path=$rt/bus" "$@"; }
as dbus-daemon --session --address="unix:path=$rt/bus" --nofork --nopidfile >"$w/log/dbus.log" 2>&1 &
sleep 0.5
as env UQ_DEV_SESSION=1 LIBGL_ALWAYS_SOFTWARE=1 Hyprland -c "$h/.config/hypr/hyprland.lua" >"$w/log/hypr.out" 2>&1 &
sig=""
for _ in $(seq 1 100); do
    sig=$(find "$rt/hypr" -mindepth 1 -maxdepth 1 -printf '%f\n' 2>/dev/null | head -n1)
    [ -n "$sig" ] && [ -S "$rt/hypr/$sig/.socket.sock" ] && break; sleep 0.2
done
[ -n "$sig" ] || { echo "Hyprland never came up"; tail -n 40 "$w/log/hypr.out"; exit 1; }
hc() { as env HYPRLAND_INSTANCE_SIGNATURE="$sig" hyprctl "$@"; }
echo "hyprland: $(hc version -j | jq -r '.tag // .version')"
as env HYPRLAND_INSTANCE_SIGNATURE="$sig" RUST_LOG=uqd=debug,info /usr/bin/uqd >"$w/log/uqd.log" 2>&1 &
sleep 3
as socat -u "UNIX-CONNECT:$rt/hypr/$sig/.socket2.sock" - 2>/dev/null | while IFS= read -r l; do
    printf '%s %s\n' "$(date +%s.%N)" "$l"; done | grep -v -E 'activewindow|focusedmon|openlayer|closelayer' >"$w/log/events.log" &

state() {
    local b e
    b=$(hc binds -j 2>/dev/null | jq '[.[] | select((.description // "") | startswith("uq:"))] | length' 2>/dev/null)
    e=$(hc configerrors 2>/dev/null | grep -v '^\s*$' | head -n 1 | cut -c1-160)
    echo "uqbinds=${b:-?} err=${e:-none}"
}
echo "before: $(state)"
( last=""; while :; do s=$(state); [ "$s" != "$last" ] && echo "$(date +%s.%N) $s"; last=$s; sleep 0.1; done ) >"$w/log/timeline.log" 2>&1 &
mon=$!

run() { # LABEL PKG
    echo "=========== $1"
    local t0; t0=$(date +%s.%N)
    pacman -U --noconfirm -dd "$2" >"$w/log/pacman-$1.log" 2>&1; echo "pacman exit $? after $(awk "BEGIN{print $(date +%s.%N) - $t0}")s"
    sleep 20
    echo "20 s later: $(state)"
}
run upgrade "$w/uq-$new.pkg.tar.zst"
run downgrade "$w/uq-$old.pkg.tar.zst"
run reinstall "$w/uq-$old.pkg.tar.zst"
kill "$mon" 2>/dev/null
echo "--- timeline"; cat "$w/log/timeline.log"
echo "--- events"; cut -c1-200 "$w/log/events.log" | tail -n 40
echo "--- uqd"; grep -v -E '^\s*$' "$w/log/uqd.log" | cut -c1-300 | tail -n 60
echo "--- hyprland [lua]/config"
grep -a -i -E 'lua|config|reload|emergency' "$rt/hypr/$sig/hyprland.log" 2>/dev/null | cut -c1-300 | tail -n 60
echo "--- configerrors now"; hc configerrors
exit 0
