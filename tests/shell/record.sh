#!/usr/bin/env bash
# packaging/uq-record with stub gpu-screen-recorder, wf-recorder, ffmpeg, notify-send, hyprctl and
# qs (UQ_REC_* overrides, test-only):
#   - toggle with the shell running opens the area picker (`areapick open record`) and records
#     nothing itself; without the shell it records the focused screen
#   - start area: gpu-screen-recorder -w region -region WxH+X+Y (odd sizes made even), 60 fps, CPU
#     fallback, into Videos/Screencasts/Recording_*.mp4; --audio adds -a default_output
#   - start screen OUTPUT: -w OUTPUT
#   - while it records the state file says pid=, file=, started= and `status` says recording;
#     the shell hears `recording changed` at the start and the end
#   - stop (or toggle while recording) sends SIGINT; the file is then shown with
#     `screenshot presentVideo <file> <still>` and the state file is gone
#   - a second start while one records does nothing
#   - wf-recorder when gpu-screen-recorder isn't installed; neither: exit 1 with a notification
#   - a recorder that records nothing: reported, no preview
#   - bad arguments: usage, exit 2
set -u
root=$(cd "$(dirname "$0")/../.." && pwd)
script="$root/packaging/uq-record"
[ -x "$script" ] || { echo "FAIL: packaging/uq-record missing or not executable"; exit 1; }
command -v jq >/dev/null || { echo "record skipped (no jq)"; exit 0; }
tmp=$(mktemp -d)
cleanup() { pkill -f "$tmp/bin/" 2>/dev/null; rm -rf "$tmp"; }
trap cleanup EXIT
fail=0
bad() { echo "FAIL: $*"; fail=1; }
mkdir -p "$tmp/bin" "$tmp/out" "$tmp/rt"
calls="$tmp/calls"

# A recorder that runs until SIGINT, then writes its output file (the last argument after -o/-f).
# Its line in the calls log means it is ready for SIGINT.
cat > "$tmp/bin/gsr" <<SH
#!/bin/bash
out=""; prev=""
for a in "\$@"; do [ "\$prev" = -o ] && out=\$a; prev=\$a; done
trap '[ "\${EMPTY:-}" = 1 ] || printf video > "\$out"; exit 0' INT
echo "gsr \$*" >> "$calls"
while :; do sleep 0.05; done
SH
sed -e 's/^echo "gsr/echo "wfr/' -e 's/= -o ]/= -f ]/' "$tmp/bin/gsr" > "$tmp/bin/wfr"
cat > "$tmp/bin/ffmpeg" <<SH
#!/bin/bash
echo "ffmpeg \$*" >> "$calls"
printf png > "\${@: -1}"
SH
printf '#!/bin/bash\necho "notify $*" >> "%s"\n' "$calls" > "$tmp/bin/notify-send"
printf '#!/bin/bash\necho "uqctl $*" >> "%s"\n' "$calls" > "$tmp/bin/uqctl"
cat > "$tmp/bin/qs" <<SH
#!/bin/bash
echo "qs \$*" >> "$calls"
[ "\${NOSHELL:-}" = 1 ] && exit 1
echo ok
SH
cat > "$tmp/bin/hyprctl" <<'SH'
#!/bin/bash
[ "$1" = monitors ] && echo '[{"name":"HDMI-A-1","focused":false},{"name":"eDP-1","focused":true}]'
SH
chmod +x "$tmp/bin/"*

rec() { # args… (env from the caller's environment)
    env UQ_REC_DIR="$tmp/out" UQ_REC_GSR="${GSR:-$tmp/bin/gsr}" UQ_REC_WFR="${WFR:-$tmp/bin/wfr}" \
        UQ_REC_FFMPEG="$tmp/bin/ffmpeg" UQ_REC_NOTIFY="$tmp/bin/notify-send" \
        UQ_REC_HYPRCTL="$tmp/bin/hyprctl" UQ_REC_QS="$tmp/bin/qs" UQ_REC_SHELL=/shell UQ_REC_UQCTL="$tmp/bin/uqctl" \
        XDG_RUNTIME_DIR="$tmp/rt" "$script" "$@"
}
state="$tmp/rt/uq-record.state"
# Starts a recording in the background and waits for its state file.
begin() {
    : > "$calls"; rm -f "$tmp/out/"*
    rec start "$@" 2>"$tmp/stderr" >/dev/null &
    sup=$!
    for _ in $(seq 1 50); do [ -s "$state" ] && grep -q '^gsr\|^wfr' "$calls" && return 0; sleep 0.1; done
    bad "start $*: no state file ($(cat "$tmp/stderr"))"
    return 1
}
# Stops it and waits for the supervisor to finish.
end() {
    rec "${1:-stop}" >/dev/null 2>&1
    wait "$sup"; sup_rc=$?
}
video() { compgen -G "$tmp/out/Recording_[0-9]*_[0-9]*.mp4" | head -n 1; }

# --- toggle opens the picker ----------------------------------------------------------------------
: > "$calls"
rec; rc=$?
[ "$rc" = 0 ] || bad "toggle exited $rc"
grep -q '^qs ipc -p /shell call areapick open record$' "$calls" || bad "toggle: no picker: $(cat "$calls")"
grep -q '^gsr' "$calls" && bad "toggle: recorded before a pick"

# --- an area, with sound -----------------------------------------------------------------------------
if begin --audio area "10,-20 301x41"; then
    grep -q '^gsr -w region -region 300x40+10+-20 -f 60 -fallback-cpu-encoding yes -a default_output -o .*/Recording_[0-9_]*\.mp4$' "$calls" \
        || bad "area: recorder args: $(cat "$calls")"
    grep -q '^pid=[0-9]*$' "$state" && grep -q '^file=/.*\.mp4$' "$state" && grep -q '^started=[0-9]\{13\}$' "$state" \
        || bad "area: state file: $(cat "$state")"
    out=$(rec status); rc=$?
    [ "$rc" = 0 ] && [ "${out%% *}" = recording ] || bad "status while recording: $out ($rc)"
    grep -q 'call recording changed' "$calls" || bad "area: the shell wasn't told"
    # A second start does nothing.
    rec start screen eDP-1 >/dev/null 2>&1; rc=$?
    [ "$rc" = 0 ] && [ "$(grep -c '^gsr' "$calls")" = 1 ] || bad "a second start recorded too: $(cat "$calls")"
    end
    [ "$sup_rc" = 0 ] || bad "area: supervisor exited $sup_rc: $(cat "$tmp/stderr")"
    [ ! -e "$state" ] || bad "area: state file left behind"
    f=$(video)
    [ -s "$f" ] || bad "area: no video"
    grep -q "^qs ipc -p /shell call screenshot presentVideo $f $tmp/rt/uq-record-[0-9_]*\.png$" "$calls" \
        || bad "area: no preview: $(cat "$calls")"
    [ "$(grep -c 'call recording changed' "$calls")" = 2 ] || bad "area: the shell wasn't told it ended"
    rec status >/dev/null; [ $? = 1 ] || bad "status after the end isn't idle"
    for _ in 1 2 3 4 5 6 7 8 9 10; do grep -q '^uqctl sound play uq-recording-stop$' "$calls" && break; sleep 0.1; done
    grep -q '^uqctl sound play uq-recording-start$' "$calls" && grep -q '^uqctl sound play uq-recording-stop$' "$calls" \
        || bad "area: no start and stop sounds: $(cat "$calls")"
fi

# --- a screen, stopped with the toggle ---------------------------------------------------------------
if begin screen HDMI-A-1; then
    grep -q '^gsr -w HDMI-A-1 -f 60 -fallback-cpu-encoding yes -o ' "$calls" || bad "screen: $(cat "$calls")"
    grep -q -- '-a default_output' "$calls" && bad "screen: sound without --audio"
    end toggle
    [ -s "$(video)" ] || bad "toggle didn't stop and save it"
fi

# --- no shell: toggle records the focused screen and a notification says how to stop -------------
: > "$calls"; rm -f "$tmp/out/"*
NOSHELL=1 rec 2>/dev/null >/dev/null &
sup=$!
for _ in $(seq 1 50); do [ -s "$state" ] && grep -q '^gsr' "$calls" && break; sleep 0.1; done
grep -q '^gsr -w eDP-1 ' "$calls" || bad "no shell: not the focused screen: $(cat "$calls")"
grep -q '^notify .*Shift+Print to stop' "$calls" || bad "no shell: no notification"
NOSHELL=1 end
grep -q '^notify .*Recording saved' "$calls" || bad "no shell: no saved notification: $(cat "$calls")"

# --- wf-recorder when gpu-screen-recorder is missing --------------------------------------------------
if GSR=/nonexistent begin area "0,0 100x100"; then
    grep -q '^wfr -g 0,0 100x100 -f .*\.mp4$' "$calls" || bad "wf-recorder: $(cat "$calls")"
    GSR=/nonexistent end
    [ -s "$(video)" ] || bad "wf-recorder: no video"
fi
: > "$calls"
GSR=/nonexistent WFR=/nonexistent rec start screen eDP-1 >/dev/null 2>&1; rc=$?
[ "$rc" = 1 ] && grep -q '^notify .*Recording failed.*gpu-screen-recorder' "$calls" || bad "no recorder: $rc $(cat "$calls")"

# --- nothing recorded ------------------------------------------------------------------------------
if EMPTY=1 begin screen eDP-1; then
    end
    [ "$sup_rc" = 1 ] || bad "an empty recording exited $sup_rc"
    grep -q '^notify .*Recording failed' "$calls" || bad "an empty recording wasn't reported"
    grep -q 'presentVideo' "$calls" && bad "an empty recording was previewed"
    [ -z "$(video)" ] || bad "an empty file was kept"
fi

# --- a recorder that fails (exit 1) after writing something: not kept, reported -----------------
cat > "$tmp/bin/broken" <<SH
#!/bin/bash
echo "broken" >> "$calls"
printf junk > "\${@: -1}"
echo "no audio server" >&2
exit 1
SH
chmod +x "$tmp/bin/broken"
: > "$calls"; rm -f "$tmp/out/"*
GSR="$tmp/bin/broken" rec start screen eDP-1 >/dev/null 2>&1; rc=$?
[ "$rc" = 1 ] || bad "a failed recorder exited $rc"
grep -q '^notify .*Recording failed.*no audio server' "$calls" || bad "a failed recorder wasn't reported: $(cat "$calls")"
[ -z "$(video)" ] || bad "a failed recorder's file was kept"
grep -q 'presentVideo' "$calls" && bad "a failed recording was previewed"

# --- usage -----------------------------------------------------------------------------------------
for a in "start" "start area" "start area 1,2" "start area 1,2 3x4;x" "start screen ../x" "start window" "bogus" "toggle x"; do
    # shellcheck disable=SC2086
    rec $a >/dev/null 2>&1; rc=$?
    [ "$rc" = 2 ] || bad "'$a' exited $rc"
done
rec stop; rc=$?
[ "$rc" = 0 ] || bad "stop while idle exited $rc"

[ "$fail" = 0 ] && echo "record ok"
exit "$fail"
