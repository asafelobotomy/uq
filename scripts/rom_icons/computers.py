"""Home computers' floppies and tapes."""
from .base import box, cart, circle, path, rect


def _five_inch(colour, sticker, band):
    # A 5.25-inch floppy: sticker on top, hub hole, head slot, the write notch at the side.
    shape = "M3 5a1.5 1.5 0 0 1 1.5-1.5h55A1.5 1.5 0 0 1 61 5v8h-2.5v5H61v41a1.5 1.5 0 0 1-1.5 1.5h-55A1.5 1.5 0 0 1 3 59z"
    detail = circle(32, 41, 6, "#8d9096", "#17181c") + circle(32, 41, 3.6, "#d9dbdf") + rect(29.5, 49.5, 5, 10, "#6b4a35", 2.5)
    detail += circle(42, 44, 1.2, "#8d9096")
    return cart(shape, colour, detail, rect(7, 7, 49, 25, "", 1), sticker, (31.5, 18, 40, 14), rect(7, 26.5, 49, 2.5, band))


def c64():
    return _five_inch("#26282d", "#e9e4d2", "#7048e8")


def atari8():
    return _five_inch("#2f3137", "#e4e6ea", "#d9480f")


def pc98():
    return _five_inch("#3b3e46", "#f4e3c0", "#e67700")


def amiga():
    # A blue 3.5-inch floppy: sticker, metal shutter, the cut corner.
    shape = "M3 5a2 2 0 0 1 2-2h54a2 2 0 0 1 2 2v54a2 2 0 0 1-2 2H9l-6-6z"
    detail = rect(17, 43, 31, 18, "#c9ced6", 1) + rect(21.5, 46, 7, 12.5, "#1f3a80", 0.8) + rect(55, 7, 3, 3, "#14265a")
    return cart(shape, "#2b4fb0", detail, rect(10, 4, 43, 34, "", 1), "#f1f2f4", (31.5, 19, 37, 15),
                rect(10, 30, 43, 2.5, "#e8590c"), ink="#1b1c20")


def spectrum():
    # A compact cassette: sticker round the reels' window, the raised foot below.
    shape = box(2.5, 10, 59, 44, 3)
    detail = path("M14 54l3-9h30l3 9z", "#3b3e46", "#17181c", 0.8)
    detail += "".join(circle(x, 50, 1.3, "#8d9096") for x in (22, 42))
    over = rect(17, 27, 30, 11, "#17181c", 5.5) + rect(27, 29, 10, 7, "#6b4a35", 1)
    over += "".join(circle(x, 32.5, 3.7, "#eceef1") + circle(x, 32.5, 1.7, "#17181c") for x in (22.5, 41.5))
    colours = ("#c8202f", "#f2c230", "#1f8f45", "#2ba4d9")
    stripes = "".join(path(f"M{46 + i * 2.5:g} 43l4-29h2.5l-4 29z", c) for i, c in enumerate(colours))
    return cart(shape, "#2b2d33", detail, rect(7, 14, 50, 29, "", 2), "#eceef1", (26, 20.5, 30, 10), stripes, over, ink="#1b1c20")


DRAWINGS = {"c64": c64, "atari8": atari8, "pc98": pc98, "amiga": amiga, "zxs": spectrum}
