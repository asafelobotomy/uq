#!/usr/bin/env bash
# CI entry point for scripts/lock/driver.py (the job "lock"): uQ's real lock screen (lock/, the
# uq-lock PAM stack) on a real Hyprland, typed at with a uinput keyboard. Run as root in an
# archlinux container set up like the numlock job's:
#   docker run --rm --network host --device "$card" --device /dev/uinput --device-cgroup-rule 'c 13:* rmw' \
#       -v /dev/input:/dev/input -v /run/udev:/run/udev:ro \
#       -e SMOKE_CARD="$card" -v "$PWD:/src" archlinux:latest bash /src/scripts/lock-in-container.sh
set -eu
card=${SMOKE_CARD:?SMOKE_CARD must name the DRM card}
pacman -Syu --noconfirm --needed hyprland quickshell qt6-declarative qt6-svg pambase python python-evdev \
    seatd ttf-dejavu rust gcc pkgconf libxkbcommon procps-ng >/dev/null
# uqctl for the guard check (uqctl lock-guard).
(cd /src && cargo build -q --locked -p uqctl)
id tester >/dev/null 2>&1 || useradd -m tester
# The password the test types; pam_unix checks it through unix_chkpwd like on a real system.
echo 'tester:rightpass1' | chpasswd
install -Dm644 /src/packaging/pam/uq-lock /etc/pam.d/uq-lock
chmod 666 "$card"
SEATD_VTBOUND=0 seatd -u tester -l error &
sleep 1
rc=0
timeout 420 python3 /src/scripts/lock/driver.py /src || rc=$?
kill %1 2>/dev/null || true
exit "$rc"
