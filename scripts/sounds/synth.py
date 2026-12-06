"""Tuned mallet notes made from sine partials, for the Chime pack (and a few Calm sounds).
Everything here is generated, so it is uQ's own work and CC0 like the rest."""

import math
import random
import struct
import wave

RATE = 48000
NOTES = {"C": -9, "D": -7, "E": -5, "F": -4, "G": -2, "A": 0, "B": 2}

# instrument: (partials as (ratio, level, decay per second), attack s, ring s, tremolo Hz)
INSTRUMENTS = {
    "marimba": ([(1, 1.0, 6), (4.0, 0.22, 20), (9.9, 0.05, 45)], 0.002, 0.7, 0),
    "glock": ([(1, 1.0, 2.6), (2.76, 0.32, 6), (5.4, 0.14, 12), (8.93, 0.05, 22)], 0.001, 1.1, 0),
    "kalimba": ([(1, 1.0, 4.5), (3.0, 0.10, 14), (6.1, 0.05, 24)], 0.003, 0.9, 0),
    "vibes": ([(1, 1.0, 1.8), (4.0, 0.18, 9)], 0.002, 1.2, 5.5),
    "bell": ([(0.5, 0.25, 0.9), (1, 1.0, 1.1), (2.0, 0.45, 1.6), (2.76, 0.35, 2.2),
              (5.4, 0.2, 4)], 0.001, 2.2, 0),
    "wood": ([(1, 1.0, 45), (2.3, 0.45, 70)], 0.0005, 0.12, 0),
    "triangle": ([(1, 1.0, 1.6), (2.32, 0.5, 2.4), (3.61, 0.3, 3.5)], 0.0005, 1.0, 0),
    "glass": ([(1, 1.0, 1.4), (1.003, 0.8, 1.4), (2.0, 0.1, 3)], 0.03, 1.4, 0),
    "claves": ([(1, 1.0, 35), (3.1, 0.3, 60)], 0.0003, 0.1, 0),
}


def freq(note: str) -> float:
    """`C5`, `F#4`, `Bb3` to Hz (A4 = 440)."""
    name, rest = note[0], note[1:]
    shift = 0
    while rest and rest[0] in "#b":
        shift += 1 if rest[0] == "#" else -1
        rest = rest[1:]
    semis = NOTES[name] + shift + (int(rest) - 4) * 12
    return 440.0 * 2 ** (semis / 12)


def render(instrument: str, notes: list, gap: float, path: str, level: float = 0.8) -> None:
    """Write `notes` (`["C5", "G5"]`, or `"C5+E5"` for a chord) on `instrument`, one every
    `gap` seconds, to a mono 16-bit WAV."""
    partials, attack, ring, trem = INSTRUMENTS[instrument]
    total = gap * (len(notes) - 1) + ring
    n = int(total * RATE)
    buf = [0.0] * n
    rnd = random.Random(7)
    for i, chord in enumerate(notes):
        start = int(i * gap * RATE)
        for note in chord.split("+"):
            f0 = freq(note)
            for ratio, lvl, decay in partials:
                f = f0 * ratio
                if f > RATE / 2.2:
                    continue
                w = 2 * math.pi * f / RATE
                for k in range(0, n - start):
                    t = k / RATE
                    env = math.exp(-decay * t) * min(1.0, t / attack if attack else 1.0)
                    if env < 1e-4 and t > attack:
                        break
                    if trem:
                        env *= 1 - 0.2 * (0.5 + 0.5 * math.sin(2 * math.pi * trem * t))
                    buf[start + k] += lvl * env * math.sin(w * k)
            if instrument in ("wood", "claves"):
                for k in range(int(0.004 * RATE)):
                    buf[start + k] += 0.3 * (rnd.random() * 2 - 1) * (1 - k / (0.004 * RATE))
    peak = max(1e-9, max(abs(x) for x in buf))
    fade = int(0.02 * RATE)
    with wave.open(path, "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(RATE)
        frames = bytearray()
        for k, x in enumerate(buf):
            g = level / peak * (min(1.0, (n - k) / fade))
            frames += struct.pack("<h", int(max(-1, min(1, x * g)) * 32767))
        w.writeframes(bytes(frames))
