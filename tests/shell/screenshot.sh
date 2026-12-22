#!/usr/bin/env bash
# packaging/uq-screenshot with stub grim, slurp, wl-copy, notify-send, hyprctl and qs
# (UQ_SHOT_* overrides, test-only):
#   - region with the shell running: the shell's area picker opens (`areapick open shot`) and the
#     script leaves the rest to it: no slurp, no capture here. The picker then runs `area X,Y WxH`
#     (grim -g that area) or `screen OUTPUT` (grim -o that output). Bad arguments: usage, exit 2
#   - region: slurp picks the area first, grim captures just that (no full-screen capture, no
#     editor window); Esc in slurp captures nothing and is not an error; a slurp that fails for
#     another reason is reported
#   - every capture is saved to the dated file, copied, and handed to the shell's preview over
#     `qs ipc call screenshot present <file> copied`; no notification when the preview showed it
#   - without a shell (qs fails) a notification names the file, with no "Open" action
#   - print: follows [ui] print_action in state.toml (region when unset or unknown)
#   - a second run while one is being taken does nothing, but a wl-copy still serving the
#     clipboard does not block the next capture (it must not inherit the lock)
#   - window: grim -g with the focused window's geometry; with no focused window, exit 1
#   - screen: grim -o the focused output
#   - anything else: usage, exit 2
set -u
root=$(cd "$(dirname "$0")/../.." && pwd)
script="$root/packaging/uq-screenshot"
[ -x "$script" ] || { echo "FAIL: packaging/uq-screenshot missing or not executable"; exit 1; }
command -v jq >/dev/null || { echo "screenshot skipped (no jq)"; exit 0; }
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fail=0
bad() { echo "FAIL: $*"; fail=1; }
mkdir -p "$tmp/bin" "$tmp/out"
calls="$tmp/calls"

cat > "$tmp/bin/grim" <<SH
#!/bin/bash
echo "grim \$*" >> "$calls"
printf 'png' > "\${@: -1}"
SH
printf '#!/bin/bash\necho "slurp" >> "%s"\necho "10,20 30x40"\n' "$calls" > "$tmp/bin/slurp"
# wl-copy forks to serve the clipboard: a background process that outlives it and keeps whatever
# file descriptors it inherited.
cat > "$tmp/bin/wl-copy" <<SH
#!/bin/bash
echo "wl-copy \$*" >> "$calls"
cat >/dev/null
[ "\${NOCOPY:-}" = 1 ] && exit 1
sleep 5 &
SH
printf '#!/bin/bash\necho "notify $*" >> "%s"\n' "$calls" > "$tmp/bin/notify-send"
printf '#!/bin/bash\necho "uqctl $*" >> "%s"\n' "$calls" > "$tmp/bin/uqctl"
# PICKER=1: a shell with the area picker; otherwise the picker call fails (no shell, or an older
# one) and region falls back to slurp.
cat > "$tmp/bin/qs" <<SH
#!/bin/bash
echo "qs \$*" >> "$calls"
[ "\${NOSHELL:-}" = 1 ] && exit 1
case "\$*" in *areapick*) [ "\${PICKER:-}" = 1 ] || exit 1 ;; esac
echo ok
SH
cat > "$tmp/bin/hyprctl" <<'SH'
#!/bin/bash
case "$1" in
monitors) echo '[{"name":"HDMI-A-1","focused":false},{"name":"eDP-1","focused":true}]' ;;
activewindow) [ "${NOWIN:-}" = 1 ] && echo '{}' || echo '{"at":[14,74],"size":[939,992]}' ;;
esac
SH
chmod +x "$tmp/bin/"*

run() { # mode [env...]
    local mode=$1; shift
    runa "$mode" "" "$@"
}
runa() { # mode argument [env...] (an empty argument is left out)
    local mode=$1 arg=$2; shift 2
    local args=("$mode"); [ -n "$arg" ] && args+=("$arg")
    : > "$calls"; rm -f "$tmp/out/"*
    env "$@" UQ_SHOT_DIR="$tmp/out" UQ_SHOT_GRIM="$tmp/bin/grim" \
        UQ_SHOT_SLURP="$tmp/bin/slurp" UQ_SHOT_COPY="$tmp/bin/wl-copy" UQ_SHOT_NOTIFY="$tmp/bin/notify-send" \
        UQ_SHOT_HYPRCTL="$tmp/bin/hyprctl" UQ_SHOT_QS="$tmp/bin/qs" UQ_SHOT_SHELL=/shell \
        UQ_SHOT_UQCTL="$tmp/bin/uqctl" UQ_SHOT_STATE="$tmp/state.toml" XDG_RUNTIME_DIR="$tmp" \
        "$script" "${args[@]}" 2>"$tmp/stderr" >/dev/null
}
saved() { compgen -G "$tmp/out/Screenshot_[0-9][0-9][0-9][0-9][0-9][0-9][0-9][0-9]_[0-9][0-9][0-9][0-9][0-9][0-9].png" >/dev/null; }

# --- region in the shell's picker -----------------------------------------------------------------
run region PICKER=1; rc=$?
[ "$rc" = 0 ] || bad "picker region exited $rc: $(cat "$tmp/stderr")"
grep -q '^qs ipc -p /shell call areapick open shot$' "$calls" || bad "picker region: the picker wasn't opened: $(cat "$calls")"
grep -q '^slurp\|^grim' "$calls" && bad "picker region: captured or ran slurp itself: $(cat "$calls")"
saved && bad "picker region: saved something before a pick"
run print PICKER=1; rc=$?
grep -q 'areapick open shot' "$calls" || bad "print (region) didn't open the picker"

# What the picker runs once an area, a window or a screen is picked.
runa area "10,-20 30x40"; rc=$?
[ "$rc" = 0 ] || bad "area exited $rc: $(cat "$tmp/stderr")"
grep -q '^grim -g 10,-20 30x40 ' "$calls" || bad "area: $(cat "$calls")"
grep -q '^slurp\|areapick' "$calls" && bad "area: opened a picker"
grep -q '^qs ipc -p /shell call screenshot present .*\.png copied$' "$calls" || bad "area: no preview"
saved || bad "area: nothing saved"
for _ in 1 2 3 4 5 6 7 8 9 10; do grep -q '^uqctl sound play screen-capture$' "$calls" && break; sleep 0.1; done
grep -q '^uqctl sound play screen-capture$' "$calls" || bad "area: no shutter sound: $(cat "$calls")"
runa screen HDMI-A-1; rc=$?
grep -q '^grim -o HDMI-A-1 ' "$calls" || bad "screen OUTPUT: $(cat "$calls")"
for a in "" "10,20" "1,2 0x5" "1,2 3x4; rm" "a,b 1x1"; do
    runa area "$a"; rc=$?
    [ "$rc" = 2 ] || bad "area '$a' exited $rc"
    grep -q '^grim' "$calls" && bad "area '$a' captured"
done
runa screen "../x"; rc=$?
[ "$rc" = 2 ] || bad "screen with a bad output exited $rc"

# --- region without the picker (no shell, or an older one): slurp --------------------------------
run region; rc=$?
[ "$rc" = 0 ] || bad "region exited $rc: $(cat "$tmp/stderr")"
grep -q '^slurp' "$calls" || bad "region: no slurp: $(cat "$calls")"
grep -q '^grim -g 10,20 30x40 ' "$calls" || bad "region: grim not on the picked area: $(cat "$calls")"
grep -q '^grim -o' "$calls" && bad "region: a full-screen capture was taken first"
saved || bad "region: nothing saved"
grep -q '^wl-copy --type image/png' "$calls" || bad "region: not copied"
grep -q '^qs ipc -p /shell call screenshot present .*/Screenshot_[0-9_]*\.png copied$' "$calls" || bad "region: the preview wasn't asked to show it: $(cat "$calls")"
grep -q '^notify' "$calls" && bad "region: notified although the preview showed it"
grep -q 'satty\|xdg-open' "$calls" && bad "region: opened a viewer"
compgen -G "$tmp/uq-shot.*" >/dev/null && bad "region: scratch files were left behind"

# Esc in slurp: nothing captured, no error.
printf '#!/bin/bash\necho "slurp" >> "%s"\necho "selection cancelled" >&2\nexit 1\n' "$calls" > "$tmp/bin/slurp"
run region; rc=$?
[ "$rc" = 0 ] || bad "cancelled region exited $rc"
grep -q '^grim' "$calls" && bad "cancelled region still captured"
grep -q '^notify' "$calls" && bad "cancelled region notified"
# slurp failing for another reason is reported.
printf '#!/bin/bash\necho "slurp" >> "%s"\necho "compositor doesn'"'"'t support layer shell" >&2\nexit 1\n' "$calls" > "$tmp/bin/slurp"
run region; rc=$?
[ "$rc" = 1 ] || bad "a broken slurp exited $rc"
grep -q '^notify .*Screenshot failed' "$calls" || bad "a broken slurp wasn't reported: $(cat "$calls")"
printf '#!/bin/bash\necho "slurp" >> "%s"\necho "10,20 30x40"\n' "$calls" > "$tmp/bin/slurp"

# --- print follows the setting ------------------------------------------------------------------
run print; rc=$?
grep -q '^slurp' "$calls" || bad "print with no setting isn't region: $(cat "$calls")"
printf '[settings]\nx = 1\n[ui]\nreduce_motion = false\nprint_action = "screen"\n[other]\nprint_action = "window"\n' > "$tmp/state.toml"
run print; rc=$?
grep -q '^grim -o eDP-1 ' "$calls" || bad "print_action screen: $(cat "$calls")"
printf '[ui]\nprint_action = "window"\n' > "$tmp/state.toml"
run ""; rc=$?
grep -q '^grim -g 14,74 939x992 ' "$calls" || bad "print_action window (no argument): $(cat "$calls")"
printf '[ui]\nprint_action = "bogus"\n' > "$tmp/state.toml"
run print; rc=$?
grep -q '^slurp' "$calls" || bad "unknown print_action isn't region"
rm -f "$tmp/state.toml"

# --- one capture at a time ----------------------------------------------------------------------
if command -v flock >/dev/null; then
    ( exec 9>"$tmp/uq-screenshot.lock"; flock -n 9 || exit 1
      run region; echo "rc=$?" > "$tmp/busy_rc" )
    [ "$(cat "$tmp/busy_rc")" = rc=0 ] || bad "a busy run failed"
    grep -q '^grim\|^slurp' "$calls" && bad "a busy run still captured: $(cat "$calls")"
    # The wl-copy of the last capture is still running (it sleeps 5 s): that must not count as a
    # capture in progress.
    run window; rc=$?
    [ "$rc" = 0 ] && grep -q '^grim' "$calls" || bad "a wl-copy still serving the clipboard blocked the next capture: $(cat "$calls")"
    run window; rc=$?
    grep -q '^grim' "$calls" || bad "the capture after that was blocked too"
fi

# --- no shell: a notification names the file, with no action ------------------------------------
NOSHELL=1 run window; rc=$?
[ "$rc" = 0 ] || bad "window without a shell exited $rc"
grep -q '^notify .*Screenshot saved.*Screenshot_' "$calls" || bad "no shell: no notification naming the file: $(cat "$calls")"
grep -q -- '--action' "$calls" && bad "no shell: the notification has an action"

# --- no wl-copy: still saved and shown, but not marked copied -----------------------------------
NOCOPY=1 run window; rc=$?
grep -q '^qs ipc .* call screenshot present .*\.png none$' "$calls" || bad "copy failed: the preview was told it was copied: $(cat "$calls")"
saved || bad "copy failed: nothing saved"

# --- window / screen / usage --------------------------------------------------------------------
run window; rc=$?
[ "$rc" = 0 ] || bad "window exited $rc"
grep -q '^grim -g 14,74 939x992 ' "$calls" || bad "window: $(cat "$calls")"
saved || bad "window: nothing saved"

NOWIN=1 run window; rc=$?
[ "$rc" = 1 ] || bad "window with none focused exited $rc"

run screen; rc=$?
[ "$rc" = 0 ] || bad "screen exited $rc"
grep -q '^grim -o eDP-1 ' "$calls" || bad "screen: $(cat "$calls")"
grep -q '^wl-copy --type image/png' "$calls" || bad "screen: not copied"

runa after 3; rc=$?
[ "$rc" = 0 ] || bad "after exited $rc"
grep -q '^qs ipc .* call countdown start 3$' "$calls" || bad "after: the shell didn't count down: $(cat "$calls")"
grep -q '^grim' "$calls" && bad "after: captured at once"

NOSHELL=1 runa after 1; rc=$?
[ "$rc" = 0 ] || bad "after without the shell exited $rc"
grep -q '^grim -o eDP-1 ' "$calls" || bad "after without the shell: $(cat "$calls")"

for n in 0 61 x ""; do
    runa after "$n"; rc=$?
    [ "$rc" = 2 ] || bad "after '$n' exited $rc"
done

run nonsense; rc=$?
[ "$rc" = 2 ] || bad "unknown mode exited $rc"

[ "$fail" = 0 ] && echo "screenshot ok"
exit "$fail"
