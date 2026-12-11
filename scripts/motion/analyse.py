#!/usr/bin/env python3
"""How windows moved across a run of screen grabs (scripts/motion-live.sh).

    analyse.py FRAMES_DIR NAME COLOURS_JSON

FRAMES_DIR holds P6 PPM grabs named <ms>.ppm (ms since the epoch). Each test window is filled
with one flat colour (COLOURS_JSON: {"title": "rrggbb"}), so a window is found on every frame as
the columns where its colour fills most of the window band. From that, per window:

  legs       separate stretches of movement (still for 3 grabs or more in between): one
             change on screen should be one smooth move, not several in a row
  reversals  an edge that moved one way and then back the other way by more than SLACK px: the
             "slingshot" (a window leaves and comes back, or overshoots and returns); grabs
             where another window covers part of it (it shows narrower than it is before and
             after) don't count
  blinks     shown, then gone, then shown again (shown: at least MIN_W columns its colour)
  travel     how far its left edge moved in all (px at the grab's scale), against how far it
             ended from where it began: travel much larger than the net move is a detour

Prints one JSON object (name, frames, span_ms, windows: {title: {...}}) on stdout.
"""
import glob
import json
import os
import sys

import numpy as np

SLACK = 6        # px (at grab scale) an edge may wobble without counting as a move back
STILL = 3        # grabs in a row with no movement that end a leg
TOL = 60         # summed RGB distance that still counts as the window's colour
FILL = 0.45      # share of the band's rows a column needs to count as the window
MIN_W = 5        # px (at grab scale): narrower counts as not shown
COVERED = 0.9    # narrower than this share of its width before and after: partly covered


def read_ppm(path):
    data = open(path, "rb").read()
    parts = data.split(b"\n", 3)
    w, h = map(int, parts[1].split())
    return np.frombuffer(parts[3], dtype=np.uint8, count=w * h * 3).reshape(h, w, 3).astype(np.int16)


def boxes(path, colours):
    img = read_ppm(path)
    h, w, _ = img.shape
    # The band below the bar and above the bottom edge.
    band = img[int(h * 0.15):int(h * 0.92)]
    out = {}
    for title, c in colours.items():
        hit = np.abs(band - np.array(c, dtype=np.int16)).sum(axis=2) <= TOL
        cols = np.nonzero(hit.mean(axis=0) >= FILL)[0]
        # A sliver at a screen edge or under another window isn't the window showing.
        out[title] = None if cols.size < MIN_W else (int(cols[0]), int(cols[-1]))
    return w, out


def track(series):
    """series: [(ms, (l, r) or None)] -> stats for one window."""
    seen = [(t, b) for t, b in series if b is not None]
    blinks, shown, was_gone = 0, False, False
    for _, b in series:
        if b is None:
            was_gone = shown or was_gone
        else:
            if shown and was_gone:
                blinks += 1
            shown, was_gone = True, False
    if not seen:
        return {"visible": False}
    legs, still, moving = 0, STILL, False
    travel = 0
    rev = 0
    dirs = {0: 0, 1: 0}          # per edge: last direction (-1, 0, 1)
    anchor = {0: seen[0][1][0], 1: seen[0][1][1]}
    # Narrower than it mostly is and ends up: another window is passing over it (two columns
    # swapping places cross), and its edges there are the other window's. (Not its width on the
    # first grab, which may be covered already.)
    widths = sorted(b[1] - b[0] for _, b in seen)
    narrowest = min(widths[len(widths) // 2], seen[-1][1][1] - seen[-1][1][0])
    for k in range(1, len(seen)):
        a, b = seen[k - 1][1], seen[k][1]
        moved = abs(a[0] - b[0]) > 1 or abs(a[1] - b[1]) > 1
        travel += abs(b[0] - a[0])
        if moved:
            if still >= STILL:
                legs += 1
            still = 0
        else:
            still += 1
        if b[1] - b[0] < COVERED * narrowest:
            continue
        for e in (0, 1):
            d = b[e] - anchor[e]
            if abs(d) > SLACK:
                s = 1 if d > 0 else -1
                if dirs[e] and s != dirs[e]:
                    rev += 1
                dirs[e] = s
                anchor[e] = b[e]
    first, last = seen[0][1], seen[-1][1]
    return {
        "visible": True,
        "from": list(first), "to": list(last),
        "legs": legs, "reversals": rev, "blinks": blinks,
        "travel": travel, "net": abs(last[0] - first[0]),
        "min_left": min(b[0] for _, b in seen), "max_right": max(b[1] for _, b in seen),
    }


def main():
    d, name, colours = sys.argv[1], sys.argv[2], json.loads(sys.argv[3])
    rgb = {t: (int(c[0:2], 16), int(c[2:4], 16), int(c[4:6], 16)) for t, c in colours.items()}
    files = sorted(glob.glob(os.path.join(d, "*.ppm")), key=lambda p: int(os.path.basename(p)[:-4]))
    per = {t: [] for t in rgb}
    width = 0
    for f in files:
        try:
            width, bx = boxes(f, rgb)
        except (ValueError, IndexError, OSError):
            continue
        t = int(os.path.basename(f)[:-4])
        for title, b in bx.items():
            per[title].append((t, b))
    span = (int(os.path.basename(files[-1])[:-4]) - int(os.path.basename(files[0])[:-4])) if files else 0
    wins = {t: track(s) for t, s in per.items()}
    wins = {t: s for t, s in wins.items() if s.get("visible")}
    print(json.dumps({"name": name, "frames": len(files), "span_ms": span, "width": width, "windows": wins}))


if __name__ == "__main__":
    main()
