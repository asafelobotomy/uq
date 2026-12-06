#!/usr/bin/env python3
"""Build uQ's six sound packs into sounds/ from their CC0 sources (sources.py, packs.py).

    python3 scripts/sounds/render.py [--cache DIR] [--out DIR]

Downloads each source once into the cache, cuts, pitches and levels every sound with ffmpeg,
and writes one freedesktop sound theme per pack: index.theme and stereo/<name>.oga, with a
relative link for each further name that plays the same sound. Also writes sounds/CREDITS.md.
Needs curl, unzip, ffmpeg (with libvorbis) and ffprobe."""

import argparse
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from packs import PACKS  # noqa: E402
from roles import NAMES, QUIET, role_of  # noqa: E402
from sources import FREESOUND, ZIPS, freesound_page  # noqa: E402
import synth  # noqa: E402

LONG = {"login", "logout", "threat", "urgent", "alarm", "call"}
SPEC = re.compile(r"^(?P<src>[a-z]+):(?P<file>[^@+~^<]+)(?P<ops>.*)$")


def run(*cmd, **kw):
    return subprocess.run(cmd, check=True, capture_output=True, text=True, **kw)


def fetch_zip(cache: Path, key: str) -> Path:
    d = cache / key
    if not d.is_dir():
        z = cache / f"{key}.zip"
        run("curl", "-sSLf", "--max-time", "300", "-o", str(z), ZIPS[key][0])
        d.mkdir(parents=True)
        run("unzip", "-qo", "-j", str(z), "-d", str(d))
    return d


def fetch_freesound(cache: Path, sid: int) -> Path:
    f = cache / "fs" / f"{sid}.mp3"
    if not f.is_file():
        f.parent.mkdir(parents=True, exist_ok=True)
        page = run("curl", "-sSLf", "--max-time", "60", freesound_page(sid)).stdout
        m = re.search(r"https://cdn\.freesound\.org/previews/[0-9]+/[0-9]+_[0-9]+-hq\.mp3", page)
        if not m:
            sys.exit(f"no preview found for Freesound {sid}")
        run("curl", "-sSLf", "--max-time", "120", "-o", str(f), m.group(0))
    return f


def parse_ops(ops: str) -> dict:
    out = {"start": 0.0, "dur": None, "fade": None, "pitch": 0.0, "reverse": False}
    for op, val in re.findall(r"([@+~^<])(-?[0-9.]*)", ops):
        if op == "<":
            out["reverse"] = True
        else:
            out[{"@": "start", "+": "dur", "~": "fade", "^": "pitch"}[op]] = float(val)
    return out


def source_file(cache: Path, spec: str, tmp: Path) -> tuple:
    """(input file, edits, credit key) for a spec."""
    if spec.startswith("syn:"):
        _, inst, notes, gap = spec.split(":")
        out = tmp / f"syn-{abs(hash(spec))}.wav"
        synth.render(inst, notes.split(","), float(gap), str(out))
        return out, parse_ops(""), "synth"
    m = SPEC.match(spec)
    if not m:
        sys.exit(f"bad spec {spec!r}")
    src, name, ops = m["src"], m["file"], parse_ops(m["ops"])
    if src == "fs":
        return fetch_freesound(cache, int(name)), ops, f"fs:{name}"
    f = fetch_zip(cache, src) / name
    if not f.is_file():
        sys.exit(f"{spec}: {name} isn't in {src}")
    return f, ops, src


def duration(f: Path) -> float:
    return float(run("ffprobe", "-v", "error", "-show_entries", "format=duration",
                     "-of", "csv=p=0", str(f)).stdout.strip())


def mean_db(f: Path, length: float) -> float:
    err = subprocess.run(["ffmpeg", "-hide_banner", "-i", str(f), "-af",
                          f"atrim=duration={length},volumedetect", "-f", "null", "-"],
                         capture_output=True, text=True).stderr
    return float(re.search(r"mean_volume: (-?[0-9.]+) dB", err).group(1))


def render_one(cache: Path, spec: str, role: str, out: Path, tmp: Path) -> str:
    src, ops, credit = source_file(cache, spec, tmp)
    chain = []
    if ops["reverse"]:
        chain.append("areverse")
    chain.append("silenceremove=start_periods=1:start_threshold=-50dB")
    if ops["start"] or ops["dur"]:
        trim = f"atrim=start={ops['start']}"
        if ops["dur"]:
            trim += f":duration={ops['dur']}"
        chain += [trim, "asetpts=PTS-STARTPTS"]
    if ops["pitch"]:
        chain += [f"asetrate=48000*{2 ** (ops['pitch'] / 12):.5f}", "aresample=48000"]
    stage = tmp / "stage.wav"
    run("ffmpeg", "-y", "-hide_banner", "-i", str(src), "-af", ",".join(chain),
        "-ar", "48000", "-ac", "2", str(stage))
    cap = 3.2 if role in LONG else 1.6
    length = duration(stage)
    fade = ops["fade"] or (0.15 if length > cap else 0.02)
    length = min(length, cap)
    # Level by loudness, not peaks, so packs sound equally loud; a limiter keeps peaks under
    # -1 dBFS. Quiet roles (clicks, ticks) sit lower.
    target = -30.0 if role in QUIET else -20.0
    gain = min(30.0, target - mean_db(stage, length))
    af = (f"atrim=duration={length},afade=t=out:st={max(0.0, length - fade):.3f}:d={fade},"
          f"volume={gain:.2f}dB,alimiter=limit=0.89:attack=2:release=30:level=disabled")
    run("ffmpeg", "-y", "-hide_banner", "-i", str(stage), "-af", af, "-ar", "48000", "-ac", "2",
        "-c:a", "libvorbis", "-q:a", "4", "-map_metadata", "-1", str(out))
    return credit


def index_theme(theme: str, label: str, blurb: str) -> str:
    return (f"[Sound Theme]\nName=uQ {label}\nComment={blurb}\nInherits=freedesktop\n"
            "Directories=stereo\n\n[stereo]\nOutputProfile=stereo\n")


def build_pack(cache: Path, out: Path, theme: str, tmp: Path) -> set:
    label, blurb, roles = PACKS[theme]
    d = out / theme
    if d.exists():
        shutil.rmtree(d)
    (d / "stereo").mkdir(parents=True)
    (d / "index.theme").write_text(index_theme(theme, label, blurb))
    made, credits = {}, set()
    for name, role in sorted(NAMES.items()):
        have = role_of(roles, role)
        if not have:
            continue
        f = d / "stereo" / f"{name}.oga"
        if have in made:
            os.symlink(made[have].name, f)
        else:
            credits.add(render_one(cache, roles[have], have, f, tmp))
            made[have] = f
    if theme == "uq":
        run("ffmpeg", "-y", "-hide_banner", "-f", "lavfi", "-i", "anullsrc=r=48000:cl=stereo",
            "-t", "0.05", "-c:a", "libvorbis", "-q:a", "1", str(d / "stereo" / "uq-silence.oga"))
    print(f"{theme}: {len(made)} sounds, {len(NAMES)} names", file=sys.stderr)
    return credits


def credits_md(used: dict) -> str:
    lines = ["# Where uQ's sounds come from", "",
             "Every sound in these packs is CC0 1.0 (public domain): no credit is required, but "
             "here it is. Built by `scripts/sounds/render.py`; sounds marked *synth* are "
             "generated by `scripts/sounds/synth.py` and are uQ's own, also CC0.", ""]
    for theme, credits in used.items():
        lines += [f"## {PACKS[theme][0]} (`{theme}`)", ""]
        for c in sorted(credits):
            if c == "synth":
                lines.append("- *synth*: tuned notes made by synth.py")
            elif c.startswith("fs:"):
                sid = int(c[3:])
                author, title = FREESOUND[sid]
                lines.append(f"- [{title}]({freesound_page(sid)}) by {author} (Freesound)")
            else:
                url, who, page = ZIPS[c]
                lines.append(f"- [{who}]({page})")
        lines.append("")
    return "\n".join(lines)


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--cache", type=Path, default=Path.home() / ".cache/uq-sounds")
    ap.add_argument("--out", type=Path, default=HERE.parent.parent / "sounds")
    ap.add_argument("packs", nargs="*", default=list(PACKS))
    a = ap.parse_args()
    a.cache.mkdir(parents=True, exist_ok=True)
    used = {}
    with tempfile.TemporaryDirectory() as tmp:
        for theme in a.packs:
            used[theme] = build_pack(a.cache, a.out, theme, Path(tmp))
    if set(a.packs) == set(PACKS):
        (a.out / "CREDITS.md").write_text(credits_md(used))


if __name__ == "__main__":
    main()
