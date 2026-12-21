"""What the drawings share: shapes as SVG text, shades of a colour, and the finished file."""
from dataclasses import dataclass, field
from xml.sax.saxutils import escape


@dataclass
class Icon:
    shell: str
    art: str  # shapes without a fill: `colour` paints them
    colour: str  # the sticker's colour
    text: tuple  # the name on the sticker: centre x, centre y, room for it, tallest size
    sticker: str = ""
    over: str = ""
    ink: str = ""  # the name's colour; "" picks black or white from the sticker's
    defs: str = field(default="")


def _rgb(colour):
    return [int(colour[i:i + 2], 16) for i in (1, 3, 5)]


def shade(colour, amount):
    """`colour` towards white (amount > 0) or black (< 0), by that share."""
    to = 255 if amount > 0 else 0
    return "#" + "".join(f"{round(c + (to - c) * abs(amount)):02x}" for c in _rgb(colour))


def luminance(colour):
    lin = [c / 255 / 12.92 if c / 255 <= 0.03928 else ((c / 255 + 0.055) / 1.055) ** 2.4 for c in _rgb(colour)]
    return 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2]


def edge(colour):
    """The outline that keeps a shell apart from a light and a dark background."""
    return shade(colour, 0.32) if luminance(colour) < 0.12 else shade(colour, -0.38)


def path(d, fill, stroke="", width=1.0):
    line = f' stroke="{stroke}" stroke-width="{width:g}" stroke-linejoin="round"' if stroke else ""
    return f'<path d="{d}" fill="{fill}"{line}/>'


def rect(x, y, w, h, fill="", r=0.0, stroke="", width=1.0):
    out = f'<rect x="{x:g}" y="{y:g}" width="{w:g}" height="{h:g}"'
    if r:
        out += f' rx="{r:g}"'
    if fill:
        out += f' fill="{fill}"'
    if stroke:
        out += f' stroke="{stroke}" stroke-width="{width:g}"'
    return out + "/>"


def circle(cx, cy, r, fill, stroke="", width=1.0):
    line = f' stroke="{stroke}" stroke-width="{width:g}"' if stroke else ""
    return f'<circle cx="{cx:g}" cy="{cy:g}" r="{r:g}" fill="{fill}"{line}/>'


def lines(d, stroke, width=1.0, opacity=1.0):
    see = f' stroke-opacity="{opacity:g}"' if opacity < 1 else ""
    return f'<path d="{d}" fill="none" stroke="{stroke}" stroke-width="{width:g}" stroke-linecap="round"{see}/>'


def ridges(x, y, w, count, step, colour, width=1.0):
    """Horizontal grip lines, `count` of them down from y."""
    return lines(" ".join(f"M{x:g} {y + i * step:g}h{w:g}" for i in range(count)), colour, width)


def slots(x, y, h, count, step, colour, width=1.0):
    """Vertical grip lines, `count` of them rightwards from x."""
    return lines(" ".join(f"M{x + i * step:g} {y:g}v{h:g}" for i in range(count)), colour, width)


def pins(x, y, h, count, step, width=1.4):
    """Gold edge contacts."""
    return "".join(rect(x + i * step, y, width, h, "#d9b24a") for i in range(count))


def body(d, colour):
    """A shell: its outline filled top-lit, with an edge. Returns (defs, shape)."""
    defs = (
        f'<linearGradient id="shell" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{shade(colour, 0.14)}"/>'
        f'<stop offset="1" stop-color="{shade(colour, -0.12)}"/></linearGradient>'
    )
    return defs, path(d, "url(#shell)", edge(colour))


def box(x, y, w, h, r=2.0):
    """A rounded box as a path, for body()."""
    return (
        f"M{x + r:g} {y:g}h{w - 2 * r:g}a{r:g} {r:g} 0 0 1 {r:g} {r:g}v{h - 2 * r:g}a{r:g} {r:g} 0 0 1 {-r:g} {r:g}"
        f"h{2 * r - w:g}a{r:g} {r:g} 0 0 1 {-r:g} {-r:g}v{2 * r - h:g}a{r:g} {r:g} 0 0 1 {r:g} {-r:g}z"
    )


def cart(outline, colour, detail, art, sticker_colour, text, sticker="", over="", ink=""):
    """An Icon with a one-colour shell: `outline` is its path, `detail` what is moulded into it."""
    defs, shape = body(outline, colour)
    return Icon(shape + detail, art, sticker_colour, text, sticker, over, ink, defs)


def render(icon, label):
    cx, cy, room, tallest = icon.text
    size = min(tallest, room / (0.66 * len(label)))
    ink = icon.ink or ("#14171c" if luminance(icon.colour) > 0.35 else "#ffffff")
    name = (
        f'<text x="{cx:g}" y="{cy + size * 0.36:.1f}" text-anchor="middle" '
        f'font-family="Inter, Noto Sans, DejaVu Sans, sans-serif" font-weight="700" font-size="{size:.1f}" '
        f'fill="{ink}">{escape(label)}</text>'
    )
    out = ['<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="0 0 64 64">']
    if icon.defs:
        out.append(f"<defs>{icon.defs}</defs>")
    out.append(f"<g>{icon.shell}</g>")
    out.append(f'<g id="art" fill="{icon.colour}">{icon.art}</g>')
    out.append(f'<g id="sticker">{icon.sticker}{name}</g>')
    if icon.over:
        out.append(f'<g id="over">{icon.over}</g>')
    out.append("</svg>")
    return "\n".join(out).replace("><", ">\n  <") + "\n"
