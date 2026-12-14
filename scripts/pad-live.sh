#!/usr/bin/env bash
# A game controller on the real shell and a real (headless) Hyprland: uqpad reads a pad and the
# desktop follows. Checks that A types Enter into a terminal; X opens the on-screen keyboard and
# the d-pad, A, the shift trigger, the signs layer and a character outside the US layout all type
# what they show; Select walks the bar and A opens the island under the ring, B closes it; the
# right stick moves the pointer; Select + d-pad moves focus and Select + B closes a window; Start
# opens the app menu; the left stick's click opens uqRadial (hold, point, let go runs an item; a
# tap leaves it open for the d-pad, the bumpers and A); and a game taking focus pauses it all until focus leaves.
#
#   scripts/pad-live.sh
#
# The pad is a stand-in by default: a FIFO of raw input events that `uqpad feed` writes (a CI
# container has no /dev/uinput). With UQ_PAD_UINPUT=1, /dev/uinput writable and python-evdev
# installed it is a real kernel gamepad (tests/live/tools/uipad.py), which also covers finding
# the device, its hat d-pad and axis triggers, and unplugging it.
#
# UQ_PAD_LIVE_SWAY=1 runs what it can on headless sway instead (no DRM card needed, for
# iterating): no window commands, pointer or game checks. With UQ_CAPTURE_DIR set it
# keeps a screenshot of each step. Exit 0 when it ran and the checks held; 77 when this
# environment can't run it; 1 when a check failed.
set -u
root=$(cd "$(dirname "$0")/.." && pwd)
# shellcheck source=scripts/pad-live/lib.sh
. "$root/scripts/pad-live/lib.sh"

pad_live_setup
[ -n "$real" ] && {
    "$uqctl" pad status --json | jq -e '.pads == ["uQ live-check pad"]' >/dev/null \
        && echo "ok: the kernel gamepad was found by name" || check "pads: $("$uqctl" pad status --json)"
}
"$uqctl" pad status --json | jq -e '(.pads | length) == 1 and .paused == false' >/dev/null \
    && echo "ok: one controller, driving the desktop" || check "status: $("$uqctl" pad status --json 2>&1)"

# --- A is Enter ------------------------------------------------------------------------------
pad "press south"
typed_is "A types Enter into the terminal" $'\n'

# --- the on-screen keyboard --------------------------------------------------------------------
pad "press west"
expect "X opens the keyboard" osk true
layer_mapped uq-osk || check "the keyboard's window is not mapped"
still 1-keyboard
# The first move shows the highlight where it rests (g), the second steps to h.
pad "press right" "sleep 120" "press right"
expect "the d-pad moves the highlight" key h
pad "press south" "sleep 120" "down l2" "sleep 120"
pad "press south" "sleep 120" "up l2" "press north"
# The terminal hands a line over at Enter, so what was typed is checked once, below.
pad "press r3"
expect "the right stick click shows the signs" key ";"
# A sign, X rubs it out, and again; then two keys along to the pound sign.
pad "press south" "sleep 120" "press west" "sleep 120" "press south" "sleep 120" "press right" "sleep 120" "press right"
expect "two more to the right is the pound sign" key "£"
still 2-keyboard-signs
pad "press south" "sleep 200" "press start"
typed_is "A types the key, the left trigger is Shift, Y is Space, X is Backspace, and a sign outside the US layout types too" $'\nhH ;£\n'
pad "press east"
expect "B closes the keyboard" osk false

# --- the bar walk ------------------------------------------------------------------------------
pad "press select"
expect "a tap of Select puts the ring on the bar" ring 0
still 3-bar-walk
pad "press right"
expect "right steps to the next thing on the bar" ring 1
pad "press left" "sleep 200" "press south"
expect "A clicks what the ring is on: the clock's calendar opens" popup y
expect "and the walk is over" ring -
still 4-bar-popup
# --- inside a popup ----------------------------------------------------------------------------
expect "the open popup can be walked" walk idle
pad "press down"
expect "the d-pad steps into the popup and the pointer lands on the ring" walk on
pad "press right"
expect "and on the next thing along" walk on
still 5-popup-walk
pad "press east"
expect "B closes the calendar" popup n
expect "and the walk is over with it" walk -
pad "press select" "sleep 300" "press east"
expect "B leaves the bar" ring -

# --- the app menu ------------------------------------------------------------------------------
pad "press start"
expect "Start opens the app menu" surf appmenu
still 6-app-menu
# Sway gives a layer no keyboard focus the way Hyprland's focus grab does, so B can't reach it there.
if [ -z "$sway" ]; then
    pad "press east"
    expect "B closes it" surf closed
else
    pad "press start"
    expect "Start closes it again" surf closed
fi

# --- uqRadial ----------------------------------------------------------------------------------
# Hold the left stick's click, point the right stick, let go: the item runs. The default ring
# from the top round clockwise: app menu, look=see>do_, keyboard, screenshot, ...
pad "down l3"
expect "the left stick's click opens uqRadial" radial true
pad "stick right 1 0"
expect "the right stick aims at the slot on the right" slot 2
still 8-radial-aimed
pad "stick right 0 0" "sleep 80" "up l3"
expect "letting go closes the ring" radial false
expect "and runs the item: the on-screen keyboard" osk true
pad "press east"
expect "B closes the keyboard again" osk false
# A tap leaves it open: the d-pad and bumpers aim, A runs.
pad "press l3"
expect "a tap leaves uqRadial open" radial true
pad "press up"
expect "up on the d-pad aims at the top" slot 0
pad "press r1"
expect "R1 steps round" slot 1
pad "press l1"
expect "L1 steps back" slot 0
still 9-radial-tapped
pad "press south"
expect "A runs the item: the app menu" surf appmenu
if [ -z "$sway" ]; then pad "press east"; else pad "press start"; fi
expect "the app menu closes" surf closed
pad "press l3" "sleep 150" "press east"
expect "B closes uqRadial without running anything" radial false
expect "nothing opened" surf closed

if [ -z "$sway" ]; then
    # --- the pointer ---------------------------------------------------------------------------
    before=$(hc cursorpos | cut -d, -f1)
    pad "stick right 1 0" "sleep 300" "stick right 0 0"
    sleep 0.8
    after=$(hc cursorpos | cut -d, -f1)
    [ "$after" -gt "$((before + 50))" ] && echo "ok: the right stick moves the pointer ($before -> $after)" \
        || check "the pointer didn't move right: $before -> $after"

    # --- windows -------------------------------------------------------------------------------
    open_window second
    second=$(active)
    pad "down select" "sleep 80" "press left" "sleep 80" "up select"
    for _ in $(seq 1 20); do [ "$(active)" != "$second" ] && break; sleep 0.1; done
    [ "$(active)" != "$second" ] && echo "ok: Select + left focuses the window on the left" \
        || check "Select + left: focus stayed on $second"
    expect "Select as a modifier doesn't start the bar walk" ring -
    n=$(windows)
    pad "down select" "sleep 80" "press right" "sleep 200" "press east" "sleep 80" "up select"
    for _ in $(seq 1 30); do [ "$(windows)" -lt "$n" ] && break; sleep 0.1; done
    [ "$(windows)" -lt "$n" ] && echo "ok: Select + B closes the focused window" || check "Select + B: still $n windows"

    # --- a game takes the controller -----------------------------------------------------------
    open_window steam_app_620
    for _ in $(seq 1 40); do "$uqctl" pad status --json | jq -e '.why == "game"' >/dev/null && break; sleep 0.1; done
    "$uqctl" pad status --json | jq -e '.paused and .why == "game" and .game == "steam_app_620"' >/dev/null \
        && echo "ok: a game with focus has the controller to itself" || check "game: $("$uqctl" pad status --json)"
    expect "the shell was told" paused true
    still 7-left-to-the-game
    pad "press west"
    sleep 0.6
    expect "X does nothing meanwhile" osk false
    hc dispatch 'hl.dsp.window.close()' >/dev/null
    expect "leaving the game gives the desktop the controller back" paused false
fi

if [ -n "$real" ]; then
    # --- unplugged -----------------------------------------------------------------------------
    # Said, not only by closing the pipe: the shell and terminal started after it hold it open too.
    pad "unplug"
    exec 8>&-
    for _ in $(seq 1 40); do "$uqctl" pad status --json | jq -e '.pads == []' >/dev/null && break; sleep 0.1; done
    "$uqctl" pad status --json | jq -e '.pads == []' >/dev/null && echo "ok: unplugged, it is gone" \
        || check "unplug: $("$uqctl" pad status --json)"
fi

grep -n '\[PAD-' "$tmp/pad.log" && check "uqpad logged a problem"
[ "$bad" = 0 ] || { echo "--- qs.log"; grep -v STATE "$tmp/qs.log" | tail -n 30; echo "--- pad.log"; tail -n 20 "$tmp/pad.log"; exit 1; }
echo "pad-live ok"
