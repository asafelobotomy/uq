#!/usr/bin/env bash
# CI entry point for scripts/smoke-shell.sh, run as root inside a throwaway archlinux container that
# was given one DRM card (vkms, loaded on the runner) with --device:
#   docker run --rm --device "$card" -e SMOKE_CARD="$card" -e SMOKE_UID="$(id -u)" \
#       -v "$PWD:/src" archlinux:latest bash /src/scripts/smoke-in-container.sh
# Hyprland cannot start without a DRM device, even with only headless outputs (see smoke-shell.sh),
# and its DRM backend needs a seat, so this runs seatd for an unprivileged user (Hyprland refuses
# root), builds uqctl as that user and runs the smoke test. Exit status is smoke-shell.sh's (77 =
# skipped), or 1 if the setup fails.
set -eu
card=${SMOKE_CARD:?SMOKE_CARD must name the DRM card passed to the container}
# SMOKE_NO_INSTALL=1: the image already has these (a local run from a prepared image).
[ -n "${SMOKE_NO_INSTALL:-}" ] ||
    pacman -Syu --noconfirm --needed rust dbus hyprland hyprsunset quickshell qt6-declarative jq foot kitty ttf-dejavu grim slurp wf-recorder wl-clipboard diffutils ffmpeg python python-numpy seatd socat gcc pkgconf wayland libxkbcommon libnotify >/dev/null
# Same uid as the checkout's owner on the runner, so the build can write /src/target.
id tester >/dev/null 2>&1 || useradd -m -u "${SMOKE_UID:-1000}" tester
# The node keeps the runner's root:video 0660, and the container's video group is another gid.
chmod 666 "$card"
# No VTs in a container: a VT-bound seat could never be opened.
SEATD_VTBOUND=0 seatd -u tester -l error &
rc=0
# SMOKE_ONLY="windows-live lookseedo-live": only these scripts/*-live.sh (the CI job "windows").
if [ -n "${SMOKE_ONLY:-}" ]; then
    su tester -c "cd /src && cargo build --locked -p uqctl" || exit 1
    # lock-live.sh unlocks for real: uQ's PAM stack and a password for tester.
    live_pass=""
    case " $SMOKE_ONLY " in *" lock-live "*)
        install -m 644 /src/packaging/pam/uq-lock /etc/pam.d/uq-lock
        live_pass="uq-live-$RANDOM$RANDOM"; echo "tester:$live_pass" | chpasswd ;;
    esac
    # surfaces-live.sh checks kyko's F12 drop-down with a released kyko (pinned; skipped if missing).
    case " $SMOKE_ONLY " in *" surfaces-live "*)
        { curl -fsSL -o /tmp/kyko.pkg.tar.zst https://github.com/asafelobotomy/kyko/releases/download/v1.5.0/kyko-1.5.0-1-x86_64.pkg.tar.zst \
            && pacman -U --noconfirm --needed /tmp/kyko.pkg.tar.zst >/dev/null; } || echo "note: kyko didn't install, its drop-down is not checked" ;;
    esac
    for s in $SMOKE_ONLY; do
        echo "=========== $s"
        su tester -c "set -e
            cd /src
            export XDG_RUNTIME_DIR=\$(mktemp -d) LIBSEAT_BACKEND=seatd UQCTL=/src/target/debug/uqctl UQ_CAPTURE_DIR=/src/captures UQ_LIVE_PASSWORD='$live_pass' MOTION_REPORT_ONLY='${MOTION_REPORT_ONLY:-}'
            timeout 480 scripts/$s.sh" || { r=$?; [ "$r" = 77 ] || rc=$r; }
    done
    kill %1 2>/dev/null || true
    exit "$rc"
fi
su tester -c "set -e
    cd /src
    cargo build --locked -p uqctl -p uqd -p uqlip
    export XDG_RUNTIME_DIR=\$(mktemp -d) LIBSEAT_BACKEND=seatd UQCTL=/src/target/debug/uqctl
    timeout 300 scripts/smoke-shell.sh" || rc=$?
# Super+drag on the real shell (scripts/drag-live.sh asserts what it leaves behind). 77 is "can't run here".
for scenario in half-pair full-edge keys drop restore tabs two-screens; do
    echo "=========== drag-live $scenario"
    su tester -c "set -e
        cd /src
        export XDG_RUNTIME_DIR=\$(mktemp -d) LIBSEAT_BACKEND=seatd UQCTL=/src/target/debug/uqctl UQ_CAPTURE_DIR=/src/captures
        timeout 240 scripts/drag-live.sh --scenario $scenario" || { r=$?; [ "$r" = 77 ] || rc=$r; }
done
echo "=========== lookseedo-live"
su tester -c "set -e
    cd /src
    export XDG_RUNTIME_DIR=\$(mktemp -d) LIBSEAT_BACKEND=seatd UQCTL=/src/target/debug/uqctl UQ_CAPTURE_DIR=/src/captures
    timeout 300 scripts/lookseedo-live.sh" || { r=$?; [ "$r" = 77 ] || rc=$r; }
echo "=========== appmenu-live"
su tester -c "set -e
    cd /src
    export XDG_RUNTIME_DIR=\$(mktemp -d) LIBSEAT_BACKEND=seatd UQCTL=/src/target/debug/uqctl UQ_CAPTURE_DIR=/src/captures
    timeout 240 scripts/appmenu-live.sh" || { r=$?; [ "$r" = 77 ] || rc=$r; }
echo "=========== islands-live"
su tester -c "set -e
    cd /src
    export XDG_RUNTIME_DIR=\$(mktemp -d) LIBSEAT_BACKEND=seatd UQCTL=/src/target/debug/uqctl UQ_CAPTURE_DIR=/src/captures
    timeout 240 scripts/islands-live.sh" || { r=$?; [ "$r" = 77 ] || rc=$r; }
echo "=========== popups-live"
su tester -c "set -e
    cd /src
    export XDG_RUNTIME_DIR=\$(mktemp -d) LIBSEAT_BACKEND=seatd UQCTL=/src/target/debug/uqctl UQ_CAPTURE_DIR=/src/captures
    timeout 300 scripts/popups-live.sh" || { r=$?; [ "$r" = 77 ] || rc=$r; }
echo "=========== status-live"
su tester -c "set -e
    cd /src
    export XDG_RUNTIME_DIR=\$(mktemp -d) LIBSEAT_BACKEND=seatd UQCTL=/src/target/debug/uqctl UQ_CAPTURE_DIR=/src/captures
    timeout 300 scripts/status-live.sh" || { r=$?; [ "$r" = 77 ] || rc=$r; }
echo "=========== usb-live"
su tester -c "set -e
    cd /src
    export XDG_RUNTIME_DIR=\$(mktemp -d) LIBSEAT_BACKEND=seatd UQ_CAPTURE_DIR=/src/captures
    timeout 180 scripts/usb-live.sh" || { r=$?; [ "$r" = 77 ] || rc=$r; }
echo "=========== barinfo-live"
su tester -c "set -e
    cd /src
    export XDG_RUNTIME_DIR=\$(mktemp -d) LIBSEAT_BACKEND=seatd UQCTL=/src/target/debug/uqctl UQ_CAPTURE_DIR=/src/captures
    timeout 240 scripts/barinfo-live.sh" || { r=$?; [ "$r" = 77 ] || rc=$r; }
echo "=========== security-live"
su tester -c "set -e
    cd /src
    export XDG_RUNTIME_DIR=\$(mktemp -d) LIBSEAT_BACKEND=seatd UQCTL=/src/target/debug/uqctl UQ_CAPTURE_DIR=/src/captures
    timeout 300 scripts/security-live.sh" || { r=$?; [ "$r" = 77 ] || rc=$r; }

echo "=========== clip-live"
su tester -c "set -e
    cd /src
    export XDG_RUNTIME_DIR=\$(mktemp -d) LIBSEAT_BACKEND=seatd UQCTL=/src/target/debug/uqctl UQ_CAPTURE_DIR=/src/captures
    timeout 240 scripts/clip-live.sh" || { r=$?; [ "$r" = 77 ] || rc=$r; }

echo "=========== access-live"
su tester -c "set -e
    cd /src
    export XDG_RUNTIME_DIR=\$(mktemp -d) LIBSEAT_BACKEND=seatd UQCTL=/src/target/debug/uqctl
    timeout 240 scripts/access-live.sh" || { r=$?; [ "$r" = 77 ] || rc=$r; }
echo "=========== baredit-live"
su tester -c "set -e
    cd /src
    export XDG_RUNTIME_DIR=\$(mktemp -d) LIBSEAT_BACKEND=seatd UQCTL=/src/target/debug/uqctl UQ_CAPTURE_DIR=/src/captures
    timeout 240 scripts/baredit-live.sh" || { r=$?; [ "$r" = 77 ] || rc=$r; }
echo "=========== screenshot-live"
su tester -c "set -e
    cd /src
    export XDG_RUNTIME_DIR=\$(mktemp -d) LIBSEAT_BACKEND=seatd UQCTL=/src/target/debug/uqctl UQ_CAPTURE_DIR=/src/captures
    timeout 240 scripts/screenshot-live.sh" || { r=$?; [ "$r" = 77 ] || rc=$r; }
echo "=========== dialog-focus-live"
su tester -c "set -e
    cd /src
    export XDG_RUNTIME_DIR=\$(mktemp -d) LIBSEAT_BACKEND=seatd UQCTL=/src/target/debug/uqctl UQ_CAPTURE_DIR=/src/captures
    timeout 240 scripts/dialog-focus-live.sh" || { r=$?; [ "$r" = 77 ] || rc=$r; }
echo "=========== workspace-solid-live"
su tester -c "set -e
    cd /src
    export XDG_RUNTIME_DIR=\$(mktemp -d) LIBSEAT_BACKEND=seatd UQCTL=/src/target/debug/uqctl UQ_CAPTURE_DIR=/src/captures
    timeout 240 scripts/workspace-solid-live.sh" || { r=$?; [ "$r" = 77 ] || rc=$r; }
echo "=========== shutdown-live"
su tester -c "set -e
    cd /src
    export XDG_RUNTIME_DIR=\$(mktemp -d) LIBSEAT_BACKEND=seatd
    timeout 120 scripts/shutdown-live.sh" || { r=$?; [ "$r" = 77 ] || rc=$r; }
kill %1 2>/dev/null || true
exit "$rc"
