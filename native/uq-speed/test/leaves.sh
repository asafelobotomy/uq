#!/bin/sh
# leaves.sh COMMAND...: an app that leaves things behind in its home folder: a program that ignores
# SIGTERM and, where there is one, the FUSE folder of a document portal that died at run/doc.
(trap '' TERM; exec sleep 300) >/dev/null 2>&1 &
portal=/usr/lib/xdg-document-portal
if [ -x "$portal" ] && [ -w /dev/fuse ]; then
    "$portal" >/dev/null 2>&1 &
    n=0
    until grep -q " $XDG_RUNTIME_DIR/doc " /proc/mounts; do
        n=$((n + 1)); [ "$n" -le 50 ] || { echo "leaves.sh: no mount at run/doc"; exit 1; }
        sleep 0.1
    done
    kill -KILL $!
else
    echo "note: no document portal or /dev/fuse here, so nothing is mounted" >>"$TMPDIR.notes"
fi
exec "$@"
