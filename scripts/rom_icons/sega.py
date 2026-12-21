"""Sega's cartridges."""
from .base import box, cart, lines, path, rect, ridges, slots

BLACK = "#2b2d33"
GROOVE = "#17181c"


def sg1000():
    # Tall black shell, ribbed sides at the top, a big plain lower half.
    detail = ridges(9.5, 8, 3, 7, 3, GROOVE, 1.3) + ridges(51.5, 8, 3, 7, 3, GROOVE, 1.3) + lines("M10 47h44", GROOVE, 1.2)
    return cart(box(8, 2.5, 48, 59, 2), BLACK, detail, rect(14, 6, 36, 37, "", 1), "#1c5fb0", (32, 27, 31, 14),
                rect(14, 9, 36, 1.5, "#ffffff") + rect(14, 38.5, 36, 1.5, "#ffffff"))


def sms():
    # Wide and flat; the sticker sits at the top above the ribs.
    detail = ridges(6, 45, 52, 3, 3, GROOVE, 1.3)
    grid = lines("M6 20h52M6 27h52M6 34h52M16 13v28M26 13v28M38 13v28M48 13v28", "#ffffff", 0.5, 0.35)
    return cart(box(3, 10, 58, 45, 2), BLACK, detail, rect(6, 13, 52, 28, "", 1), "#c8202f", (32, 27, 42, 15), grid)


def genesis():
    # The black shell with the bowed lower edge, the sticker set in from the shoulders.
    shape = "M3 12a2 2 0 0 1 2-2h54a2 2 0 0 1 2 2v38q0 2-2 2.4-27 4.6-54 0-2-.4-2-2.4z"
    detail = lines("M8.5 11v41M55.5 11v41", GROOVE, 1.2) + ridges(4.5, 17, 2.5, 8, 4, GROOVE, 1.2) + ridges(57, 17, 2.5, 8, 4, GROOVE, 1.2)
    return cart(shape, BLACK, detail, rect(11, 11, 42, 35, "", 1), "#e4e6ea", (35.5, 26, 32, 14),
                rect(11, 11, 7, 35, "#0b5cad") + rect(18, 40, 35, 6, "#c8202f"))


def s32x():
    # Rounder than a Genesis cartridge, flared feet and the yellow bar.
    shape = "M4 14a4 4 0 0 1 4-4h48a4 4 0 0 1 4 4l1 32q.5 5-4 5.5-25 5-50 0-4.5-.5-4-5.5z"
    detail = lines("M8 45q24 5 48 0", GROOVE, 1.3) + slots(18, 48.5, 3, 8, 4, GROOVE, 1.3)
    return cart(shape, BLACK, detail, rect(10, 13, 44, 30, "", 2), "#6f7278", (36, 28, 33, 15), rect(10, 13, 8, 30, "#f2b01e", 1.5))


def gg():
    # Small and nearly square, the round-shouldered sticker and the thumb hole under it.
    detail = ridges(20, 6, 24, 2, 2.5, GROOVE, 1.2) + rect(23, 52, 18, 5, GROOVE, 2.5)
    art = '<path d="M10 17q0-5 5-5h34q5 0 5 5v31H10z"/>'
    return cart(box(4, 3, 56, 58, 3), BLACK, detail, art, "#e4e6ea", (35, 28, 34, 15),
                path("M10 17q0-5 5-5h2v36h-7z", "#b02a6b") + rect(17, 42, 37, 6, "#8d2458"))


def pico():
    # The storybook cartridge: a yellow page with rings down the left and the plug below.
    shape = "M8 5a2.5 2.5 0 0 1 2.5-2.5H45q11 0 11 11V50a2 2 0 0 1-2 2h-6v9H18v-9h-8a2 2 0 0 1-2-2z"
    detail = ridges(21, 55, 22, 2, 3, "#c99a12", 1.2) + "".join(rect(6.5, y, 5, 3, "#d9dbdf", 1, "#8d9096", 0.7) for y in (8, 22, 36))
    art = '<path d="M14 6h30q9 0 9 9v33H14z"/>'
    return cart(shape, "#f5c325", detail, art, "#178f78", (33.5, 27, 33, 13))


DRAWINGS = {"sg1000": sg1000, "sms": sms, "genesis": genesis, "32x": s32x, "gg": gg, "pico": pico}
