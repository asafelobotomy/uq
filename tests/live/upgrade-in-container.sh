#!/usr/bin/env bash
# A uq package update under a running uQ session, on a real (headless) Hyprland with this
# checkout's uqd: Hyprland must never be left without uQ's shortcuts (emergency mode).
#
# Run as root in a throwaway archlinux container given one DRM card (vkms), like
# tests/live/ci-in-container.sh:
#   docker run --rm --device "$card" -e SMOKE_CARD="$card" -e SMOKE_UID="$(id -u)" \
#       -v "$PWD:/src" archlinux:latest bash /src/tests/live/upgrade-in-container.sh
#
# Two small packages (`uq-upgrade-test`, versions 1 and 2) own /usr/share/uq/hypr/base.lua (this
# checkout's) and a large file, so pacman removes and rewrites base.lua like a real uq update.
# Hyprland and uqd run as user `tester`; pacman runs as root. A watcher records uQ's shortcut
# count and Hyprland's first config error every 0.1 s.
#
#  1. The old three-require hyprland.lua: uqd swaps it for the current stub at start.
#  2. Upgrade, downgrade and reinstall with the current stub: the shortcuts never drop.
#  3. base.lua missing while Hyprland reloads (a reload that lands mid-update): the shortcuts stay
#     (no emergency mode), the error names base.lua, and uqd reloads once it is back.
#  4. The old stub again (a session that hasn't been updated): each update still drops the
#     shortcuts, and uqd brings them back every time, the same version twice included.
set -u
card=${SMOKE_CARD:?SMOKE_CARD must name the DRM card passed to the container}
src=${UQ_SRC:-/src}
[ -n "${SMOKE_NO_INSTALL:-}" ] ||
    pacman -Syu --noconfirm --needed rust hyprland jq seatd dbus libarchive zstd >/dev/null || exit 1
id tester >/dev/null 2>&1 || useradd -m -u "${SMOKE_UID:-1000}" tester
chmod 666 "$card"
SEATD_VTBOUND=0 seatd -u tester -l error &
seatd_pid=$!
bad=0
check() { echo "FAIL: $*"; bad=1; }

runuser -u tester -- sh -c "cd '$src' && cargo build --locked -q -p uqd" || exit 1
uqd=$src/target/debug/uqd

# ---- the two packages --------------------------------------------------------------------------
w=$(mktemp -d /tmp/upg.XXXXXX); chmod 755 "$w"
mkpkg() { # VERSION
    local d="$w/pkg$1"
    mkdir -p "$d/usr/share/uq/hypr" "$d/usr/share/uq-upgrade-test"
    { cat "$src/config/hypr/base.lua"; echo "-- uq-upgrade-test $1"; } >"$d/usr/share/uq/hypr/base.lua"
    ln -s "$src/themes" "$d/usr/share/uq/themes"
    ln -s "$src/templates" "$d/usr/share/uq/templates"
    # Unpacked after base.lua's folder: the transaction takes a moment, as a real one does.
    head -c 64M /dev/urandom >"$d/usr/share/uq-upgrade-test/blob"
    local size; size=$(du -sb "$d/usr" | cut -f1)
    printf 'pkgname = uq-upgrade-test\npkgbase = uq-upgrade-test\npkgver = %s-1\npkgdesc = test\nbuilddate = %s\npackager = test\nsize = %s\narch = any\n' \
        "$1" "$(date +%s)" "$size" >"$d/.PKGINFO"
    (cd "$d" && bsdtar --zstd -cf "$w/uq-upgrade-test-$1-1-any.pkg.tar.zst" .PKGINFO usr)
}
mkpkg 1; mkpkg 2
pkg() { pacman -U --noconfirm "$w/uq-upgrade-test-$1-1-any.pkg.tar.zst" >"$w/pacman.log" 2>&1 || { cat "$w/pacman.log"; check "pacman -U version $1"; }; }
pkg 1

# ---- the session -------------------------------------------------------------------------------
h=/home/tester
rt=$w/rt; install -d -m 700 -o tester "$rt"
install -d -o tester "$h/.config/hypr/uq"
old_stub='require("/usr/share/uq/hypr/base.lua")
require("./uq/generated.lua")
require("./uq/user.lua")'
printf '%s\n' "$old_stub" >"$h/.config/hypr/hyprland.lua"
cat >"$h/.config/hypr/uq/user.lua" <<'LUA'
hl.monitor({ output = "", mode = "1280x720", position = "auto", scale = 1 })
hl.config({ misc = { disable_hyprland_logo = true, disable_splash_rendering = true } })
LUA
touch "$h/.config/hypr/uq/generated.lua"
chown -R tester "$h/.config"
as() { runuser -u tester -- env HOME="$h" XDG_RUNTIME_DIR="$rt" LIBSEAT_BACKEND=seatd \
    DBUS_SESSION_BUS_ADDRESS="unix:path=$rt/bus" "$@"; }
pids=()
cleanup() { for p in "${pids[@]}"; do kill "$p" 2>/dev/null; done; kill "$seatd_pid" 2>/dev/null; wait 2>/dev/null; }
trap cleanup EXIT
as dbus-daemon --session --address="unix:path=$rt/bus" --nofork --nopidfile >"$w/dbus.log" 2>&1 &
pids+=($!)
sleep 0.5
# UQ_DEV_SESSION only for Hyprland: base.lua then leaves systemd alone (there is none here).
as env UQ_DEV_SESSION=1 LIBGL_ALWAYS_SOFTWARE=1 Hyprland -c "$h/.config/hypr/hyprland.lua" >"$w/hypr.out" 2>&1 &
pids+=($!)
sig=""
for _ in $(seq 1 100); do
    sig=$(find "$rt/hypr" -mindepth 1 -maxdepth 1 -printf '%f\n' 2>/dev/null | head -n1)
    [ -n "$sig" ] && [ -S "$rt/hypr/$sig/.socket.sock" ] && break; sleep 0.2
done
[ -n "$sig" ] || { echo "Hyprland never came up"; tail -n 40 "$w/hypr.out"; exit 1; }
hc() { as env HYPRLAND_INSTANCE_SIGNATURE="$sig" hyprctl "$@"; }
echo "hyprland: $(hc version -j | jq -r '.tag // .version')"
as env HYPRLAND_INSTANCE_SIGNATURE="$sig" "$uqd" >>"$w/uqd.log" 2>&1 &
pids+=($!)

# What the session has: uQ's shortcuts (the default set has dozens) and the first config error.
binds() { hc binds -j 2>/dev/null | jq '[.[] | select((.description // "") | startswith("uq:"))] | length' 2>/dev/null || echo 0; }
error1() { hc configerrors 2>/dev/null | grep -v '^\s*$' | head -n 1 | cut -c1-200; }
( last=""; while :; do s="binds=$(binds) err=$(error1)"; [ "$s" != "$last" ] && echo "$(date +%s.%N) $s"; last=$s; sleep 0.1; done ) >>"$w/timeline.log" 2>&1 &
pids+=($!)
mark() { echo "$(date +%s.%N) --- $*" >>"$w/timeline.log"; }
# lowest FROM: the fewest shortcuts the session had from the mark FROM on (the watcher writes
# only changes, so the count standing at the mark counts too).
lowest() {
    awk -v m="--- $1" '$0 ~ / binds=/ { split($2, b, "="); cur = b[2] + 0; if (on && cur < low) low = cur }
        index($0, m) && substr($0, index($0, m)) == m { on = 1; low = cur }
        END { if (on) print low }' "$w/timeline.log"
}
# wait_for SECONDS COMMAND...: until COMMAND succeeds.
wait_for() { local n=$(($1 * 10)); shift; for _ in $(seq 1 "$n"); do "$@" && return 0; sleep 0.1; done; return 1; }
full() { [ "$(binds)" -ge "$full" ] && [ -z "$(error1)" ]; }
current_stub() { grep -q 'pcall(dofile, "/usr/share/uq/hypr/base.lua")' "$h/.config/hypr/hyprland.lua"; }

# 1. uqd replaces the old stub, and Hyprland reloads into the current one.
for _ in $(seq 1 100); do grep -q "serving org.uq.Desktop1" "$w/uqd.log" && break; sleep 0.1; done
wait_for 10 current_stub || check "uqd left the old stub in place: $(cat "$h/.config/hypr/hyprland.lua")"
sleep 3
full=$(binds)
echo "uQ shortcuts with the current stub: $full; config errors: $(error1)"
[ "$full" -ge 20 ] || check "only $full uQ shortcuts after uqd's start"
[ -z "$(error1)" ] || check "config errors with the current stub: $(error1)"

# 2. Updates with the current stub: the shortcuts never drop.
for step in "upgrade 2" "downgrade 1" "reinstall 1" "upgrade 2"; do
    set -- $step
    mark "$1-$2"
    pkg "$2"
    sleep 5
    low=$(lowest "$1-$2")
    echo "$1 to $2: fewest uQ shortcuts ${low:-?}, now $(binds), error: $(error1)"
    [ "${low:-0}" -ge "$full" ] || check "$1 to version $2 dropped the shortcuts to ${low:-?}"
    full || check "after the $1, the session isn't whole: $(binds) shortcuts, error: $(error1)"
done
grep -q -- "-- uq-upgrade-test 2" /usr/share/uq/hypr/base.lua || check "version 2's base.lua isn't installed"

# 3. A reload that lands while base.lua is missing.
mark missing
mv /usr/share/uq/hypr/base.lua "$w/base.lua.away"
hc reload >/dev/null
sleep 2
low=$(lowest missing); err=$(error1)
echo "base.lua missing at a reload: fewest uQ shortcuts ${low:-?}, error: $err"
[ "${low:-0}" -ge "$full" ] || check "a reload without base.lua dropped the shortcuts to ${low:-?} (emergency mode)"
case $err in *"base config didn't load"*base.lua*) ;; *) check "the config error doesn't name base.lua: $err" ;; esac
mv "$w/base.lua.away" /usr/share/uq/hypr/base.lua
wait_for 15 full || check "uqd didn't reload once base.lua was back: $(binds) shortcuts, error: $(error1)"

# 4. The old stub (until setup or uqd replaces it): uqd still recovers every update.
mark old-stub
printf '%s\n' "$old_stub" >"$h/.config/hypr/hyprland.lua"
sleep 2
wait_for 10 full || check "the old stub didn't load: $(error1)"
for step in "upgrade 1" "reinstall 1" "upgrade 2" "downgrade 1" "upgrade 2"; do
    set -- $step
    mark "old-$1-$2"
    pkg "$2"
    wait_for 20 full || check "old stub, $1 to version $2: uqd didn't bring the shortcuts back ($(binds), error: $(error1))"
    echo "old stub, $1 to $2: fewest uQ shortcuts $(lowest "old-$1-$2"), now $(binds)"
done

echo "--- timeline (changes only)"; cut -c1-220 "$w/timeline.log"
echo "--- uqd"; grep -v '^\s*$' "$w/uqd.log" | cut -c1-240 | tail -n 30
[ "$bad" = 0 ] && echo "upgrade-live: OK"
exit "$bad"
