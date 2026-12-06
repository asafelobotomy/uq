"""The three uQ icon styles. Each draws one icon as a whole SVG document on a 64 x 64 canvas,
in one theme's palette:

  ring    every app inside the uQ mark's ring and tail, in the accent
  island  rounded tiles like the bar's islands, each in one of the theme's colours
  line    the glyph alone, in the theme's text colour
"""
import math

from .glyphs import svg as glyph
from .palettes import mix

STYLES = ("ring", "island", "line")
NAMES = {"ring": "Ring", "island": "Island", "line": "Line"}


def hues(p: dict) -> list:
    """Seven app colours from the theme: accent, three of its terminal colours, success,
    warning, error."""
    a = p["ansi"]
    pick = lambda i, d: a[i] if len(a) > i else d  # noqa: E731
    return [p["accent"], pick(4, p["accent"]), pick(5, p["error"]), pick(6, p["success"]),
            p["success"], p["warning"], p["error"]]


def ink_on(p: dict) -> str:
    """The colour a glyph takes on a coloured shape: the theme's own background, dark or light."""
    return mix(p["bg"], "#000000", 0.2) if p["variant"] == "dark" else "#ffffff"


def doc(body: str, defs: str = "") -> str:
    return ('<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="0 0 64 64">'
            f'{"<defs>" + defs + "</defs>" if defs else ""}{body}</svg>\n')


def hue_of(p, hue, glyph_name):
    if hue is None:
        return p["accent"]
    return hues(p)[hue % 7]


def _grad(gid, c, lift=0.12, drop=0.22):
    return (f'<linearGradient id="{gid}" x1="0" y1="0" x2="0" y2="1">'
            f'<stop offset="0" stop-color="{mix(c, "#ffffff", lift)}"/>'
            f'<stop offset="1" stop-color="{mix(c, "#000000", drop)}"/></linearGradient>')


def ring_app(p, g, colour):
    cx = cy = 32
    lw = 4.6
    r = 32 - lw / 2 - 5.2
    a = math.pi / 4
    t0, t1 = r * 0.86, r * 1.27
    surface = p.get("surface_alt", p["surface"])
    body = (f'<circle cx="{cx}" cy="{cy}" r="{r + 0.8:.2f}" fill="{surface}"/>'
            f'<circle cx="{cx}" cy="{cy}" r="{r:.2f}" fill="none" stroke="{colour}" stroke-width="{lw}"/>'
            f'<path d="M{cx + math.cos(a) * t0:.2f} {cy + math.sin(a) * t0:.2f} L{cx + math.cos(a) * t1:.2f} '
            f'{cy + math.sin(a) * t1:.2f}" stroke="{colour}" stroke-width="{lw}"/>')
    return doc(body + glyph(g, p["text"], 28, 18, 18, lw=2.1))


def island_app(p, g, colour, gid="t"):
    m, w = 5, 54
    body = (f'<rect x="{m}" y="{m + 1.6}" width="{w}" height="{w}" rx="15" fill="#000" opacity="0.2"/>'
            f'<rect x="{m}" y="{m}" width="{w}" height="{w}" rx="15" fill="url(#{gid})"/>'
            f'<rect x="{m + .75}" y="{m + .75}" width="{w - 1.5}" height="{w - 1.5}" rx="14.25" fill="none" '
            f'stroke="#fff" stroke-opacity="0.18" stroke-width="1.5"/>')
    return doc(body + glyph(g, ink_on(p), 32, 16, 16, lw=2.2), _grad(gid, colour))


def line_app(p, g):
    return doc(glyph(g, p["text"], 52, 6, 6, lw=1.9))


FOLDER_BACK = "M6 16 a4 4 0 0 1 4-4 h14 l5 5 h25 a4 4 0 0 1 4 4 v29 a4 4 0 0 1-4 4 H10 a4 4 0 0 1-4-4 Z"


def folder(style, p, g, colour):
    if style == "line":
        body = (f'<path d="{FOLDER_BACK}" fill="none" stroke="{p["text"]}" stroke-width="3.2" '
                'stroke-linejoin="round"/>')
        return doc(body + (glyph(g, p["text"], 20, 22, 25, lw=2.6) if g else ""))
    front = colour if style == "ring" else mix(colour, "#ffffff", 0.08)
    body = (f'<path d="{FOLDER_BACK}" fill="{mix(colour, "#000000", 0.28)}"/>'
            f'<rect x="6" y="22" width="52" height="32" rx="4" fill="{front}"/>')
    ink = ink_on(p)
    if style == "ring":
        body += f'<circle cx="32" cy="38" r="11" fill="none" stroke="{ink}" stroke-width="2.4" opacity="0.35"/>'
    if style == "island":
        body += '<rect x="6.75" y="22.75" width="50.5" height="30.5" rx="3.5" fill="none" stroke="#fff" stroke-opacity="0.18" stroke-width="1.5"/>'
    return doc(body + (glyph(g, ink, 17, 23.5, 29.5, lw=2.6) if g else ""))


PAGE = "M14 5 h25 l13 13 v39 a3 3 0 0 1-3 3 H15 a3 3 0 0 1-3-3 V8 a3 3 0 0 1 3-3 Z"
FOLD = "M39 5 v10 a3 3 0 0 0 3 3 h10"


def mime(style, p, g, colour):
    if style == "line":
        body = (f'<path d="{PAGE} {FOLD}" fill="none" stroke="{p["text"]}" stroke-width="3" '
                'stroke-linejoin="round"/>')
        inner = glyph(g, p["text"], 20, 22, 30, lw=2.5) if g else (
            f'<path d="M21 34 h22 M21 42 h22 M21 50 h14" stroke="{p["text"]}" stroke-width="3" stroke-linecap="round"/>')
        return doc(body + inner)
    paper = mix(p["surface"], p["text"], 0.06) if p["variant"] == "dark" else "#ffffff"
    edge = mix(paper, "#000000", 0.18)
    body = (f'<path d="{PAGE}" fill="{paper}" stroke="{edge}" stroke-width="1.2"/>'
            f'<path d="{FOLD} Z" fill="{mix(paper, "#000000", 0.12)}"/>')
    if g:
        if style == "ring":
            body += (f'<circle cx="32" cy="39" r="14.5" fill="none" stroke="{colour}" stroke-width="3.2"/>'
                     + glyph(g, colour, 17, 23.5, 30.5, lw=2.6))
        else:
            body += (f'<rect x="17" y="25" width="30" height="30" rx="8.5" fill="{colour}"/>'
                     + glyph(g, ink_on(p), 18, 23, 31, lw=2.6))
    else:
        body += (f'<path d="M20 30 h24 M20 38 h24 M20 46 h16" stroke="{mix(paper, p["text"], 0.45)}" '
                 'stroke-width="3" stroke-linecap="round"/>')
    return doc(body)


def mark(style, p):
    if style == "line":
        return doc(glyph("uqmark", p["text"], 52, 6, 6, lw=2.2))
    if style == "island":
        return island_app(p, "uqmark", p["accent"])
    surface = p.get("surface_alt", p["surface"])
    return doc(f'<circle cx="32" cy="32" r="28" fill="{surface}"/>' + glyph("uqmark", p["accent"], 50, 7, 7, lw=2.3))


def icon(style, p, kind, g, hue):
    """One icon's SVG document."""
    if kind == "mark":
        return mark(style, p)
    colour = hue_of(p, hue, g)
    if kind == "place":
        if style == "ring":
            colour = p["accent"]
        if style == "island" and hue is None:
            colour = hues(p)[sum(map(ord, g or "folder")) % 7] if g else p["accent"]
        return folder(style, p, g, colour)
    if kind == "mime":
        return mime(style, p, g, colour)
    if kind == "device":
        colour = mix(p["text"], p["bg"], 0.35)
    if style == "ring":
        return ring_app(p, g, colour if kind == "device" else p["accent"])
    if style == "island":
        return island_app(p, g, colour)
    return line_app(p, g)
