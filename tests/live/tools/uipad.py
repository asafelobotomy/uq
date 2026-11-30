#!/usr/bin/env python3
"""A real kernel gamepad (uinput) for scripts/pad-live.sh, where /dev/uinput can be written.

Reads the same script as `uqpad feed` from stdin, one command a line:
  press NAME | down NAME | up NAME    south east west north l1 r1 l2 r2 select start guide l3 r3
                                      up down left right
  stick left|right X Y                -1..1 each
  sleep MS
  unplug                              the device goes away (as does the end of the script)
Prints "ready" once the device exists. The d-pad is a hat and the triggers are axes, as on an
Xbox pad, so uqpad's handling of both is what gets tested. Needs python-evdev.
"""
import sys
import time

from evdev import AbsInfo, UInput, ecodes as e

BUTTONS = {
    "south": e.BTN_SOUTH, "east": e.BTN_EAST, "west": e.BTN_WEST, "north": e.BTN_NORTH,
    "l1": e.BTN_TL, "r1": e.BTN_TR, "select": e.BTN_SELECT, "start": e.BTN_START,
    "guide": e.BTN_MODE, "l3": e.BTN_THUMBL, "r3": e.BTN_THUMBR,
}
HAT = {"up": (e.ABS_HAT0Y, -1), "down": (e.ABS_HAT0Y, 1), "left": (e.ABS_HAT0X, -1), "right": (e.ABS_HAT0X, 1)}
TRIGGER = {"l2": e.ABS_Z, "r2": e.ABS_RZ}
STICK = AbsInfo(value=0, min=-32768, max=32767, fuzz=0, flat=0, resolution=0)
PULL = AbsInfo(value=0, min=0, max=1023, fuzz=0, flat=0, resolution=0)
HAT_INFO = AbsInfo(value=0, min=-1, max=1, fuzz=0, flat=0, resolution=0)


def main():
    caps = {
        e.EV_KEY: list(BUTTONS.values()),
        e.EV_ABS: [(e.ABS_X, STICK), (e.ABS_Y, STICK), (e.ABS_RX, STICK), (e.ABS_RY, STICK),
                   (e.ABS_Z, PULL), (e.ABS_RZ, PULL), (e.ABS_HAT0X, HAT_INFO), (e.ABS_HAT0Y, HAT_INFO)],
    }
    # A made-up vendor, so no brand quirk applies: buttons are where the kernel says.
    pad = UInput(caps, name="uQ live-check pad", vendor=0x1209, product=0x7551, version=1)
    print("ready", pad.device.path, flush=True)

    def button(name, down):
        if name in BUTTONS:
            pad.write(e.EV_KEY, BUTTONS[name], 1 if down else 0)
        elif name in HAT:
            axis, way = HAT[name]
            pad.write(e.EV_ABS, axis, way if down else 0)
        elif name in TRIGGER:
            pad.write(e.EV_ABS, TRIGGER[name], 1023 if down else 0)
        else:
            raise SystemExit(f"uipad: no such button: {name}")
        pad.syn()

    for line in sys.stdin:
        w = line.split()
        if not w or w[0].startswith("#"):
            continue
        if w[0] == "press":
            button(w[1], True)
            time.sleep(0.04)
            button(w[1], False)
        elif w[0] in ("down", "up"):
            button(w[1], w[0] == "down")
        elif w[0] == "stick":
            ax, ay = (e.ABS_X, e.ABS_Y) if w[1] == "left" else (e.ABS_RX, e.ABS_RY)
            pad.write(e.EV_ABS, ax, int(max(-1.0, min(1.0, float(w[2]))) * 32767))
            pad.write(e.EV_ABS, ay, int(max(-1.0, min(1.0, float(w[3]))) * 32767))
            pad.syn()
        elif w[0] == "sleep":
            time.sleep(int(w[1]) / 1000)
        elif w[0] == "unplug":
            break
        else:
            raise SystemExit(f"uipad: unknown command: {w[0]}")
    pad.close()


if __name__ == "__main__":
    main()
