"""Every uQ glyph by name, and the one way to draw one."""
import math

from .glyphs_base import BASE
from .glyphs_more import MORE

G = {**BASE, **MORE}
LW = 2.0  # 8.5 % of 24: the uQ mark's weight


def uq_mark(colour: str, lw: float) -> str:
    """The uQ mark (shell/logic/mark.js) on the 24 grid: ring, tail, and the u in the bowl."""
    r = 12 - lw / 2 - 1.2
    cx = cy = 12
    a = math.pi / 4
    uw, top, bot = r * 0.62, cy - r * 0.38, cy + r * 0.3
    return (f'<circle cx="{cx}" cy="{cy}" r="{r:.3f}"/>'
            f'<path stroke-linecap="butt" d="M{cx + math.cos(a) * r * .55:.3f} {cy + math.sin(a) * r * .55:.3f} '
            f'L{cx + math.cos(a) * r * 1.3:.3f} {cy + math.sin(a) * r * 1.3:.3f}"/>'
            f'<path stroke-linecap="square" stroke-linejoin="miter" d="M{cx - uw / 2:.3f} {top:.3f} V{bot - uw / 2:.3f} '
            f'A{uw / 2:.3f} {uw / 2:.3f} 0 0 0 {cx + uw / 2:.3f} {bot - uw / 2:.3f} V{top:.3f}"/>')


def svg(name: str, colour: str, size: float, x: float = 0, y: float = 0, lw: float = LW) -> str:
    """The glyph as an SVG group, drawn in colour into a size x size box at (x, y)."""
    s = size / 24
    body = uq_mark(colour, lw) if G[name] == "UQMARK" else G[name]
    return (f'<g transform="translate({x:.3f} {y:.3f}) scale({s:.5f})" fill="none" stroke="{colour}" '
            f'stroke-width="{lw}" stroke-linecap="round" stroke-linejoin="round">{body}</g>')
