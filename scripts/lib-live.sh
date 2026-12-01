# shellcheck shell=bash
# shellcheck disable=SC2034,SC2154 # the script that sources this sets and reads these variables
# What the scripts/*-live.sh checks share: the exit helpers, hyprctl on the test's own Hyprland,
# waiting for its sockets, and the virtual keyboard and pointer (tests/live/tools/uqinput).
# Sourced, right after `root=`:
#
#   . "$root/scripts/lib-live.sh"
#
# A script sets these itself: `tmp` (its temp dir), `rt` (the XDG_RUNTIME_DIR in it), `pids=()`
# and `trap cleanup EXIT`. A script that needs a helper to differ defines its own after the
# source line; the later definition wins.

# skip TEXT: this environment can't run the check (exit 77).
skip() { echo "SKIP: $*"; exit 77; }
# check TEXT: a failed expectation; the script goes on and exits non-zero at its end (`bad`).
check() { echo "FAIL: $*"; bad=1; }
cleanup() { for p in "${pids[@]}"; do kill "$p" 2>/dev/null; done; wait 2>/dev/null; rm -rf "$tmp"; }

# fail TEXT: stop now, with the end of each log named in `live_logs` ($tmp/NAME.log). Lines that
# match `live_log_filter` (a grep pattern) are left out.
live_logs=(hypr qs)
live_log_filter=
fail() {
    echo "FAIL: $*"
    local f
    for f in "${live_logs[@]}"; do
        [ -f "$tmp/$f.log" ] || continue
        echo "--- $f.log"
        if [ -n "$live_log_filter" ]; then grep -v "$live_log_filter" "$tmp/$f.log" | tail -n 40
        else tail -n 40 "$tmp/$f.log"; fi
    done
    exit 1
}

# hyprctl on the test's Hyprland (`sig` from live_wait_hypr).
hc() { env XDG_RUNTIME_DIR="$rt" HYPRLAND_INSTANCE_SIGNATURE="$sig" hyprctl "$@"; }
clients() { hc clients -j; }
# addr_of TITLE: the address of the window with that title.
addr_of() { clients | jq -r --arg t "$1" '.[] | select(.title == $t) | .address'; }

# live_wait_hypr: wait (10 s) for Hyprland's socket under $rt; sets `sig`, empty when it never came.
live_wait_hypr() {
    sig=""
    for _ in $(seq 1 50); do
        sig=$(find "$rt/hypr" -mindepth 1 -maxdepth 1 -printf '%f\n' 2>/dev/null | head -n1)
        [ -n "$sig" ] && [ -S "$rt/hypr/$sig/.socket.sock" ] && break
        sleep 0.2
    done
}
# live_wait_wayland: wait (5 s) for the Wayland socket under $rt; sets `wl`, empty when it never came.
live_wait_wayland() {
    wl=""
    for _ in $(seq 1 25); do
        wl=$(find "$rt" -maxdepth 1 -name 'wayland-*' ! -name '*.lock' -printf '%f\n' | head -n1)
        [ -n "$wl" ] && break; sleep 0.2
    done
}

# live_start_input WIDTH HEIGHT: start uqinput ($tmp/uqinput, built by the script) for a screen of
# that size, with its commands on fd 7. `send CMD...` queues commands; `drain` waits until uqinput
# has done them all, polling every `live_drain_poll` seconds.
live_drain_poll=0.1
live_start_input() {
    mkfifo "$tmp/in"
    env XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$wl" "$tmp/uqinput" "$1" "$2" <"$tmp/in" >"$tmp/uqinput.out" 2>&1 &
    pids+=($!)
    exec 7>"$tmp/in"
    for _ in $(seq 1 50); do grep -q ready "$tmp/uqinput.out" && break; sleep 0.1; done
    grep -q ready "$tmp/uqinput.out" || fail "uqinput: $(cat "$tmp/uqinput.out")"
    sent=0
}
send() { sent=$((sent + $#)); printf '%s\n' "$@" >&7; }
drain() {
    for _ in $(seq 1 300); do
        [ "$(grep -c '^ok' "$tmp/uqinput.out")" -ge "$sent" ] && return 0
        sleep "$live_drain_poll"
    done
    fail "uqinput didn't finish its commands ($(tail -n 3 "$tmp/uqinput.out"))"
}

# bridge_call JSON: one request to `uqctl bridge` (`uqctl` set by the script), which gets
# `live_bridge_wait` seconds to answer.
live_bridge_wait=1
bridge_call() {
    { printf '%s\n' "$1"; sleep "$live_bridge_wait"; } |
        env XDG_RUNTIME_DIR="$rt" HYPRLAND_INSTANCE_SIGNATURE="$sig" DBUS_SESSION_BUS_ADDRESS="unix:path=$tmp/bus" "$uqctl" bridge 2>/dev/null
}
