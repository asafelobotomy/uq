#!/usr/bin/env bash
# CI entry point for scripts/pad-live.sh (the job "controller"), as root in an archlinux container
# given the vkms card and /dev/uinput, sharing the runner's /dev/input (see the job "numlock"):
#   docker run --rm --network host --device "$card" --device /dev/uinput --device-cgroup-rule 'c 13:* rmw' \
#       -v /dev/input:/dev/input -v /run/udev:/run/udev:ro -e SMOKE_CARD="$card" -e SMOKE_UID="$(id -u)" \
#       -v "$PWD:/src" archlinux:latest bash /src/scripts/pad-in-container.sh
# Runs the check twice: with the stand-in pad, then with a real kernel gamepad. Exit status is the
# worse of the two (77, skipped, counts as a failure here: this job exists to run it).
set -eu
card=${SMOKE_CARD:?SMOKE_CARD must name the DRM card passed to the container}
pacman -Syu --noconfirm --needed rust dbus hyprland quickshell qt6-declarative jq foot ttf-dejavu grim \
    python python-evdev seatd gcc pkgconf wayland libxkbcommon xkeyboard-config diffutils >/dev/null
# Same uid as the checkout's owner on the runner, so the build can write /src/target.
id tester >/dev/null 2>&1 || useradd -m -u "${SMOKE_UID:-1000}" tester
chmod 666 "$card"
# The tester makes the kernel gamepad and uqpad (also the tester) reads it. In a session logind
# gives the seat's user access to joysticks; here each new event node is opened up as it appears.
chmod 666 /dev/uinput
(while sleep 0.2; do chmod a+r /dev/input/event* 2>/dev/null || true; done) &
SEATD_VTBOUND=0 seatd -u tester -l error &
su tester -c "cd /src && cargo build --locked -p uqctl -p uqpad"
rc=0
for real in "" 1; do
    echo "=========== pad-live ${real:+with a kernel gamepad}"
    su tester -c "set -e
        cd /src
        export XDG_RUNTIME_DIR=\$(mktemp -d) LIBSEAT_BACKEND=seatd UQ_CAPTURE_DIR=/src/captures${real:+/uinput}
        ${real:+export UQ_PAD_UINPUT=1}
        timeout 300 scripts/pad-live.sh" || rc=$?
done
kill %1 %2 2>/dev/null || true
exit "$rc"
