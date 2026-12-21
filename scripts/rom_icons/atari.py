"""Atari's cartridges and the Lynx card."""
from .base import box, cart, lines, path, rect, ridges, shade, slots

BLACK = "#2b2d33"
GROOVE = "#17181c"


def _bands(x, y, w, h):
    """The four colour bands Atari printed over its later stickers."""
    part = w / 4
    return "".join(rect(x + i * part, y, part, h, c) for i, c in enumerate(("#f2c230", "#c8202f", "#2458c4", "#1f8f45")))


def a2600():
    detail = rect(8, 5, 48, 54, shade(BLACK, 0.08), 1.5) + ridges(12, 8, 40, 2, 3, GROOVE, 1.2)
    return cart(box(5, 2.5, 54, 59, 2), BLACK, detail, rect(10, 14, 44, 42, "", 2), "#d9680f", (32, 33, 39, 15),
                rect(10, 45, 44, 3, "#f7d9a8"))


def a5200():
    # Wide, with teeth down both sides.
    detail = ridges(4, 9, 3.5, 12, 4, GROOVE, 1.6) + ridges(56.5, 9, 3.5, 12, 4, GROOVE, 1.6) + lines("M12 48h40", GROOVE, 1.2)
    return cart(box(3, 4, 58, 56, 2), BLACK, detail, rect(10, 8, 44, 36, "", 1), "#b9bdc6", (32, 28, 39, 14),
                rect(10, 14, 44, 3.5, "#2458c4") + _bands(10, 11, 44, 3), ink="#1b1c20")


def a7800():
    detail = rect(9.5, 5, 45, 54, "#1d1e23", 1)
    return cart(box(7, 2.5, 50, 59, 2), BLACK, detail, rect(12, 7.5, 40, 49, "", 1), "#b9bdc6", (32, 33, 35, 14),
                _bands(12, 18, 40, 3) + path("M42 7.5h10v10z", "#f2c230"), ink="#1b1c20")


def lynx():
    # A thin card: the curled lip at the top, contacts along the bottom.
    detail = path("M4 6a2 2 0 0 1 2-2h52a2 2 0 0 1 2 2v7H4z", "#4a4d55") + slots(8, 55, 4, 17, 3, "#d9b24a", 1.5)
    return cart(box(4, 4, 56, 57, 2), BLACK, detail, rect(7, 15, 50, 37, "", 1), "#e3a51a", (32, 31, 44, 16),
                rect(7, 43, 50, 4, "#b34a12"))


def jaguar():
    # The rolled handle across the top.
    shape = "M3 9q0-4 4-3.5 25 2.5 50 0 4-.5 4 3.5v3q0 3-3 3.5V55a3 3 0 0 1-3 3H9a3 3 0 0 1-3-3V15.5Q3 15 3 12z"
    detail = lines("M6 15.5q26 2.5 52 0", GROOVE, 1.4) + ridges(12, 50, 40, 2, 3, GROOVE, 1.2)
    return cart(shape, BLACK, detail, rect(9, 19.5, 46, 27, "", 1), "#b3121f", (32, 32, 41, 15), rect(9, 42, 46, 2, "#f2c230"))


DRAWINGS = {"atari2600": a2600, "atari5200": a5200, "atari7800": a7800, "lynx": lynx, "jaguar": jaguar}
