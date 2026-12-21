"""Nintendo's cartridges and cards."""
from .base import box, cart, circle, lines, path, pins, rect, ridges

GREY = "#a9abb0"
DARK = "#4a4d55"


def nes():
    # Tall grey shell, the ribbed grip down the left, the sticker right of it, feet cut in below.
    shape = "M6 5a2 2 0 0 1 2-2h48a2 2 0 0 1 2 2v48h-4v8H10v-8H6z"
    detail = rect(12, 3.5, 11, 50, "#8d9096") + ridges(13, 7, 9, 12, 4, "#6f7278", 1.3)
    detail += path("M35 53h10l-5 5z", "#777a80")
    band = rect(26, 41, 29, 5, "#1d1f24")
    return cart(shape, GREY, detail, rect(26, 4, 29, 42), "#c8202f", (40.5, 22, 26, 11), band)


def fds():
    # The yellow disk card: shutterless window and hub above, the sticker below.
    detail = rect(29, 4, 6, 19, "#2a2c31", 1) + circle(32, 30, 5, "#e9e4d2", "#b98f00") + circle(32, 30, 1.8, "#2a2c31")
    detail += lines("M10 20h12M42 20h12", "#d29f00", 1.2)
    return cart(box(7, 2.5, 50, 59, 2), "#f7c21b", detail, rect(11, 38, 42, 19, "", 1), "#f4f1e6",
                (32, 47.5, 34, 11), rect(11, 38, 42, 4, "#c8202f"))


def snes():
    # Wide grey shell with ribbed wings and the raised middle that holds the sticker.
    shape = "M4 13a2 2 0 0 1 2-2h52a2 2 0 0 1 2 2v37h-3v4H7v-4H4z"
    detail = rect(13, 11.5, 38, 42, "#b9bbc0") + lines("M13 12v41M51 12v41", "#7e8187", 1)
    detail += ridges(5.5, 17, 6, 8, 4, "#85888e", 1.4) + ridges(52.5, 17, 6, 8, 4, "#85888e", 1.4)
    detail += rect(20, 46, 24, 3, "#85888e", 1.5)
    return cart(shape, GREY, detail, rect(15, 14, 34, 28, "", 1.5), "#6d5aa8", (32, 26, 30, 12),
                rect(15, 36, 34, 3, "#b7a8de"))


def n64():
    # The arched top and the stepped shoulders.
    shape = "M3 24q2-7 10-9 19-5 38 0 8 2 10 9v26a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"
    detail = lines("M4 38h6v13M60 38h-6v13", "#7e8187", 1.2) + lines("M13 16.5v34M51 16.5v34", "#8d9096", 1)
    art = '<path d="M16 21q0-2 2-2.4 14-2.6 28 0 2 .4 2 2.4V45a2 2 0 0 1-2 2H18a2 2 0 0 1-2-2z"/>'
    return cart(shape, GREY, detail, art, "#1f8f45", (32, 30, 28, 12), rect(16, 38, 32, 3, "#f2c230"))


def gb():
    # The notched corner, the long recess above the sticker, the arrow below it.
    shape = "M8 5a2.5 2.5 0 0 1 2.5-2.5H51V7h5v52a2.5 2.5 0 0 1-2.5 2.5h-43A2.5 2.5 0 0 1 8 59z"
    detail = rect(12, 6, 36, 8, "#8d9096", 4) + ridges(9, 18, 3, 9, 4, "#85888e", 1.2) + ridges(52, 18, 3, 9, 4, "#85888e", 1.2)
    detail += path("M29 57h6l-3 3z", "#777a80")
    return cart(shape, GREY, detail, rect(14, 17, 36, 37, "", 2), "#7a8f3a", (32, 33, 31, 13),
                rect(14, 46, 36, 4, "#c9d48b"))


def gbc():
    # See-through shell: the green board and its gold contacts show around the sticker.
    shape = "M8 6q0-2 2-2.2 22-3.2 44 0 2 .2 2 2.2v53a2.5 2.5 0 0 1-2.5 2.5h-43A2.5 2.5 0 0 1 8 59z"
    detail = path("M11 20h4v-3h34v3h4v34h-4v5H15v-5h-4z", "#2c8a63") + pins(16.5, 55, 4, 11, 2.9)
    detail += path("M12 7.5q20-3 40 0v5q-20 3-40 0z", "#cfd3e6")
    return cart(shape, "#a9a3cf", detail, rect(14, 18, 36, 35, "", 2), "#6b3fa0", (32, 33, 31, 12),
                rect(14, 45, 12, 3, "#e3342f") + rect(26, 45, 12, 3, "#f2c230") + rect(38, 45, 12, 3, "#38a3e0"))


def gba():
    # Half-height, dark, with the lip along the top wider than the rest.
    shape = "M3 14a2 2 0 0 1 2-2h54a2 2 0 0 1 2 2v8h-2v28a3 3 0 0 1-3 3H8a3 3 0 0 1-3-3V22H3z"
    detail = path("M16 16q16-4 32 0v1.5H16z", "#34363c") + ridges(5.5, 26, 3, 6, 3.6, "#34363c", 1.2)
    detail += ridges(55.5, 26, 3, 6, 3.6, "#34363c", 1.2)
    return cart(shape, DARK, detail, rect(11, 20, 42, 29, "", 2), "#3f4fc4", (32, 32, 36, 13),
                rect(11, 41, 42, 3, "#aab4f5"))


def vb():
    # Black grip lip along the bottom edge.
    detail = path("M6 51h52v7a3 3 0 0 1-3 3H9a3 3 0 0 1-3-3z", "#1a1b1f") + path("M29 47h6l-3 3z", "#2f3137")
    return cart(box(6, 3, 52, 58, 3), "#55585f", detail, rect(11, 8, 42, 37, "", 1), "#a3121f", (32, 23, 36, 14),
                rect(11, 35, 42, 10, "#1c1f4a"))


def pokemini():
    # A white tile with the bowed lower edge.
    shape = "M7 8q25-8 50 0v43q-25 14-50 0z"
    detail = rect(14, 8, 36, 10, "#4c5b1c", 1) + path("M20 18q12-9 24 0z", "#8b8e94") + lines("M8 21h48", "#a4a7ad", 1.2)
    art = '<path d="M11 24h42v24q-21 10-42 0z"/>'
    return cart(shape, "#eceef1", detail, art, "#2f8fd0", (32, 37, 36, 13), path("M11 44v4q21 10 42 0v-4q-21 10-42 0z", "#f2c230"))


def _ds(shape, colour, sticker, name_band):
    detail = lines("M53 55h3", "#808288", 2)
    art = '<path d="M11 8h42v45H16l-5-5z"/>'
    flap = lines("M11 14h12l2 2h14l2-2h12", "#000000", 0.8, 0.25)
    return cart(shape, colour, detail, art, sticker, (32, 31, 37, 14), flap + name_band)


def nds():
    # The small dark card; its sticker loses the lower left corner.
    return _ds("M6 6a3 3 0 0 1 3-3h46a3 3 0 0 1 3 3v49h-2v3a3 3 0 0 1-3 3H11l-5-5z", "#5b5e66", "#e7e9ec",
               rect(11, 45, 42, 3, "#8d9096"))


def n3ds():
    # The same card in white, with the tab at the top right that keeps it out of a DS.
    return _ds("M4 6a3 3 0 0 1 3-3h53a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2h-3v39h-2v3a3 3 0 0 1-3 3H9l-5-5z", "#d9dbdf", "#d3202e",
               rect(11, 45, 42, 3, "#f3b3b8"))


def switch():
    # Narrow dark card: sticker down most of it, the grip and arrow below.
    detail = lines("M25 6h14", "#1f2126", 1.6) + path("M29 57h6l-3 3z", "#8a8d94")
    return cart(box(11, 2, 42, 60, 4), "#3a3c43", detail, rect(14.5, 8.5, 35, 46, "", 1.5), "#e60012", (32, 28, 29, 13),
                rect(14.5, 48, 35, 6.5, "#1b1c20", 1.5))


DRAWINGS = {
    "nes": nes, "fds": fds, "snes": snes, "n64": n64, "gb": gb, "gbc": gbc, "gba": gba, "vb": vb, "pokemini": pokemini,
    "nds": nds, "3ds": n3ds, "switch": switch,
}
