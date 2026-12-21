"""Cartridges and cards from NEC, SNK, Bandai, Coleco, Mattel, Sony and the rest."""
from .base import box, cart, circle, lines, path, pins, rect, ridges, slots

BLACK = "#2b2d33"
GROOVE = "#17181c"
DARK = "#4a4d55"


def pce():
    # The HuCard: a white credit card, sticker above, the black chip and its contacts below.
    detail = rect(15, 43, 34, 15.5, "#26282d", 1.5) + pins(17, 53, 4.5, 11, 2.8, 1.3)
    detail += path("M29 5.5h6l-3-2z", "#a4a7ad")
    return cart(box(11, 2, 42, 60, 3), "#eceef1", detail, rect(14, 7, 36, 33, "", 1.5), "#e06a12", (32, 23, 31, 14))


def _ngp(sticker, corner, ink=""):
    # Ribbed lip on top, sticker, the pressed-in arrow panel at the foot.
    shape = "M3 9a3 3 0 0 1 3-3h52a3 3 0 0 1 3 3v6h-2v40a3 3 0 0 1-3 3H8a3 3 0 0 1-3-3V15H3z"
    detail = ridges(6, 9, 52, 2, 3, "#2f3137", 1.3) + rect(9, 49, 46, 6, "#34363c", 1) + path("M28 50h8l-4 4z", DARK)
    return cart(shape, DARK, detail, rect(9, 16, 46, 30, "", 1.5), sticker, (32, 33, 41, 15), corner, ink=ink)


def ngp():
    return _ngp("#e4e6ea", rect(33, 16, 22, 5, "#c8202f"), "#1b1c20")


def ngpc():
    colours = ("#c8202f", "#e06a12", "#f2c230", "#1f8f45", "#2458c4", "#6b3fa0")
    return _ngp("#d5d8ee", "".join(rect(31 + i * 4, 16, 4, 5, c) for i, c in enumerate(colours)), "#1b1c20")


def _ws(sticker, mark, ink=""):
    # Wide and low, the board's edge and contacts bare along the bottom.
    shape = "M3 15a3 3 0 0 1 3-3h52a3 3 0 0 1 3 3v35a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"
    detail = rect(5, 45, 54, 5.5, "#2c8a63") + pins(7, 46, 4.5, 18, 2.85, 1.4) + rect(20, 13.2, 24, 2, "#2f3137", 1)
    return cart(shape, DARK, detail, rect(6, 17, 52, 26, "", 2), sticker, (32, 30, 40, 14), mark, ink=ink)


def ws():
    return _ws("#e4e6ea", path("M10 25q0-4 5-4 0 4-5 4z", "#c8202f") + rect(50, 35, 5, 5, "#c8202f"), "#1b1c20")


def wsc():
    return _ws("#4a58b8", path("M9 21h7l-3.5 5z", "#ffffff") + rect(50, 35, 5, 5, "#e3342f"))


def pc2():
    return _ws("#0c8599", rect(6, 37, 52, 3, "#f2c230"))


def msx():
    # Wide black cartridge, sticker from the ribbed end to the other.
    detail = ridges(4.5, 17, 5, 4, 4, GROOVE, 1.5) + circle(7, 47, 2, "#6f7278")
    return cart(box(2.5, 11, 59, 42, 2), BLACK, detail, rect(12.5, 14, 45, 36, "", 1), "#3450c4", (35, 29, 40, 16),
                rect(12.5, 42, 45, 3, "#a9b6f2"))


def coleco():
    # Ribbed shoulders, the sticker framed with a white line.
    shape = "M9 5a2 2 0 0 1 2-2h42a2 2 0 0 1 2 2v2h2v18h-2v34a2 2 0 0 1-2 2H11a2 2 0 0 1-2-2V25H7V7h2z"
    detail = ridges(8, 9.5, 3, 5, 3, GROOVE, 1.3) + ridges(53, 9.5, 3, 5, 3, GROOVE, 1.3)
    detail += lines("M13.5 53.5h37", GROOVE, 1.2)
    return cart(shape, BLACK, detail, rect(13.5, 7, 37, 43, "", 1), "#25272c", (32, 28, 32, 13),
                rect(15.5, 9, 33, 39, "none", 1, "#ffffff", 0.8) + rect(18, 38, 28, 2.5, "#c2255c"))


def intv():
    # Tapered top with the small ledge, ribs beside the sticker.
    shape = "M12 3h40l4 16v40a2 2 0 0 1-2 2H10a2 2 0 0 1-2-2V19z"
    detail = lines("M8.5 19.5h47", GROOVE, 1.2) + ridges(10, 53, 44, 2, 3, GROOVE, 1.3)
    art = '<path d="M14.5 6h35l3.5 14v29H11V20z"/>'
    return cart(shape, DARK, detail, art, "#a61e4d", (32, 31, 36, 14), rect(11, 41, 42, 3, "#f2c230"))


def vectrex():
    # Plain black top with its insert arrow; the sticker fills the lower part.
    detail = path("M28 9h8l-4-4.5z", "none", "#6f7278", 1) + lines("M4 14.5h56", GROOVE, 1.2)
    return cart(box(3.5, 2.5, 57, 59, 2.5), BLACK, detail, rect(7, 18, 50, 40, "", 2), "#dfe2e6", (32, 38, 44, 16),
                rect(7, 51, 50, 2.5, "#2458c4"), ink="#1b1c20")


def channelf():
    # The big yellow Videocart, ribbed at the plug end.
    shape = "M9 5a2.5 2.5 0 0 1 2.5-2.5h41A2.5 2.5 0 0 1 55 5v41h2v13a2.5 2.5 0 0 1-2.5 2.5h-45A2.5 2.5 0 0 1 7 59V46h2z"
    detail = ridges(8.5, 50, 47, 4, 3, "#c98f0c", 1.3)
    return cart(shape, "#f5b71b", detail, rect(13, 6.5, 38, 39, "", 1), "#1b1c20", (32, 25, 33, 14), rect(13, 37, 38, 3, "#5c940d"))


def supervision():
    # Grey, angled lip, bare gold contacts under the shell.
    shape = "M4 5a2 2 0 0 1 2-2h52a2 2 0 0 1 2 2v49H4z"
    detail = lines("M9 7l4 4h38l4-4", "#6f7278", 1.3)
    return cart(shape, "#8d9096", rect(8, 54, 48, 7.5, "#1f6b4c") + pins(10, 54.5, 6.5, 13, 3.45, 2) + detail,
                rect(9, 14.5, 46, 35, "", 2.5), "#e4e6ea", (32, 30, 41, 16), rect(9, 41, 46, 3, "#087f5b"), ink="#1b1c20")


def neogeo():
    # The big home cartridge: stepped shoulders, ribs along the foot.
    shape = "M2.5 14a2 2 0 0 1 2-2H12V9h40v3h7.5a2 2 0 0 1 2 2v39a2 2 0 0 1-2 2h-55a2 2 0 0 1-2-2z"
    detail = slots(5, 45, 7, 19, 3, GROOVE, 1.3)
    return cart(shape, BLACK, detail, rect(12, 12, 40, 29, "", 1), "#1b6fc0", (32, 24, 35, 14),
                rect(12, 33, 40, 1.5, "#f2c230") + rect(12, 36, 40, 1.5, "#f2c230"))


def vita():
    # The small black card with the blue band across its rounded top.
    shape = "M11 9q0-4 4-4.6 17-3.8 34 0 4 .6 4 4.6v6l-2 2v42a3 3 0 0 1-3 3H16a3 3 0 0 1-3-3V17l-2-2z"
    detail = path("M29 57h6l-3 3z", "#6f7278")
    art = '<path d="M16 9q16-4 32 0v46H16z"/>'
    return cart(shape, BLACK, detail, art, "#e4e6ea", (32, 35, 28, 12), path("M16 9q16-4 32 0v8q-16-3-32 0z", "#1f5fc0"), ink="#1f5fc0")


def umd():
    # The UMD: a white caddy, round at the top, with the disc in its window.
    shape = "M4 31a28 28 0 0 1 56 0v19q0 3-3 4-25 13-50 0-3-1-3-4z"
    detail = circle(32, 31, 24.5, "#b9bdc6", "#8d9096", 0.8)
    art = '<circle cx="32" cy="31" r="22.5"/>'
    over = circle(32, 31, 6, "#dfe2e6", "#8d9096", 0.8) + circle(32, 31, 2.2, "#6f7278")
    over += lines("M15.5 22a19 19 0 0 1 12-9.5", "#ffffff", 2.2, 0.45)
    return cart(shape, "#eceef1", detail, art, "#2b6fd6", (32, 45, 24, 9), "", over)


def arcade():
    # A game board: chips, traces and the edge connector.
    detail = pins(12, 54, 6, 14, 2.9, 1.7)
    detail += lines("M8 12h6v-6M56 14h-6V6M8 46h5M56 46h-5", "#7fd0a5", 1)
    chips = rect(8, 5.5, 15, 5, "#1b1c20", 0.6) + rect(41, 5.5, 15, 5, "#1b1c20", 0.6)
    chips += rect(25.5, 5.5, 13, 5, "#1b1c20", 0.6) + circle(9, 50, 1.3, "#c9ced6") + circle(55, 50, 1.3, "#c9ced6")
    shell = "M4 5a2 2 0 0 1 2-2h52a2 2 0 0 1 2 2v49h-5v7H9v-7H4z"
    return cart(shell, "#1f7a50", detail + chips, rect(12, 14, 40, 34, "", 1.5), "#25272c", (32, 31, 35, 13),
                rect(12, 41, 40, 2.5, "#f2c230"))


DRAWINGS = {
    "pce": pce, "ngp": ngp, "ngpc": ngpc, "ws": ws, "wsc": wsc, "pc2": pc2, "msx": msx, "coleco": coleco, "intv": intv,
    "vectrex": vectrex, "channelf": channelf, "sv": supervision, "neogeo": neogeo, "vita": vita, "pbp": umd, "psp": umd,
    "arcade": arcade,
}
