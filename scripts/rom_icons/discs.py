"""Optical discs: each system's print, size and playing side."""
from .base import Icon, circle, lines, path, rect

SILVER = "#c9ced6"


def ring(outer, inner, cx=32, cy=32):
    """The printed side: a circle with the hub left out."""
    return (
        f'<path fill-rule="evenodd" d="M{cx - outer:g} {cy}a{outer:g} {outer:g} 0 1 1 {2 * outer:g} 0a{outer:g} {outer:g} 0 1 1 {-2 * outer:g} 0z'
        f'M{cx - inner:g} {cy}a{inner:g} {inner:g} 0 1 0 {2 * inner:g} 0a{inner:g} {inner:g} 0 1 0 {-2 * inner:g} 0z"/>'
    )


def segment(radius, y, colour, top=False):
    """The part of a disc above (top) or below height y, in one colour."""
    half = (radius**2 - (y - 32) ** 2) ** 0.5
    large = int((y > 32) == top)
    return path(f"M{32 - half:.2f} {y:g}A{radius:g} {radius:g} 0 {large} {1 if top else 0} {32 + half:.2f} {y:g}z", colour)


def disc(colour, bands="", radius=29.0, hub=8.0, rim=SILVER, hole=SILVER, text=None, ink="", edge="#7d828c"):
    """A disc printed `colour`, with `bands` over the print. `rim` is the unprinted edge."""
    shell = circle(32, 32, radius, rim, edge)
    over = circle(32, 32, hub, hole, edge, 0.7) + circle(32, 32, hub * 0.68, "none", edge, 0.5)
    over += circle(32, 32, hub * 0.42, "#3b3e46", edge, 0.5)
    shine = radius - 5
    over += lines(f"M{32 - shine * 0.94:.1f} {32 - shine * 0.34:.1f}A{shine:g} {shine:g} 0 0 1 {32 - shine * 0.34:.1f} {32 - shine * 0.94:.1f}",
                  "#ffffff", 2.4, 0.45)
    return Icon(shell, ring(radius - 1.5, hub), colour, text or (32, 32 + (radius + hub) / 2, radius * 1.25, 11), bands, over, ink)


def gamecube():
    # An 8 cm disc, so smaller than the rest.
    return disc("#4b3a9c", segment(22, 32, "#1b1c20"), radius=23.5, hub=7.5, text=(32, 47, 20, 9), ink="#ffffff")


DRAWINGS = {
    "gc": gamecube,
    "wii": lambda: disc("#f1f3f5", rect(9.5, 16, 45, 1.5, "#35b0e0"), ink="#6f7278", edge="#9aa0aa"),
    "wiiu": lambda: disc("#e4e8ec", segment(27.5, 18, "#ffffff", True), rim="#1fa4dc", ink="#1287b8"),
    "segacd": lambda: disc("#23262c", segment(27.5, 22, "#0b5cad", True), ink="#ffffff"),
    "saturn": lambda: disc("#d5d9df", segment(27.5, 41, "#23262c"), ink="#ffffff", text=(32, 49, 30, 10)),
    "dreamcast": lambda: disc("#eceef1", path("M23 36h18l2 21q-11 5-22 0z", "#e8590c") + circle(32, 32, 13, "#e8590c"), ink="#ffffff",
                              text=(32, 51, 18, 10)),
    "xbox": lambda: disc("#23262c", segment(27.5, 21, "#2f9e44", True), ink="#8fe08f"),
    "xbox360": lambda: disc("#dfe2e6", segment(27.5, 17, "#ffffff", True) + rect(9.5, 16.5, 45, 2, "#5cb531"), ink="#3f8f1e"),
    # A PlayStation disc is black on its playing side, and shows it at the rim.
    "psx": lambda: disc("#c3c7ce", circle(32, 32, 13, "#23262c"), rim="#1b1c20", hole="#3b3e46", ink="#23262c"),
    "ps2": lambda: disc("#23328c", segment(27.5, 40, "#15181f"), rim="#8f9bd8", ink="#ffffff"),
    "ps3": lambda: disc("#e4e6ea", segment(27.5, 42, "#1b1c20"), rim="#6f86c9", ink="#ffffff", text=(32, 49.5, 30, 10)),
    "pcecd": lambda: disc("#f1ede4", segment(27.5, 21, "#e06a12", True), ink="#c2540a"),
    "pcfx": lambda: disc("#4a4d55", segment(27.5, 21, "#e4b21a", True), ink="#ffffff"),
    "neogeocd": lambda: disc("#1b1c20", segment(27.5, 21, "#c9a227", True), ink="#f2d16b"),
    "3do": lambda: disc("#1b1c20", segment(27.5, 20, "#f2c230", True) + segment(27.5, 17.5, "#c8202f", True) + segment(27.5, 15, "#2458c4", True), ink="#ffffff"),
    "cdi": lambda: disc("#1f4fa0", segment(27.5, 21, "#dfe2e6", True), ink="#ffffff"),
    "cd32": lambda: disc("#2b2d33", segment(27.5, 21, "#7a4fc0", True), ink="#ffffff"),
    "jaguarcd": lambda: disc("#7d101a", segment(27.5, 21, "#1b1c20", True), ink="#ffffff"),
    # No one system: a plain silver disc.
    "cue": lambda: disc("#dfe2e6", ink="#4a4d55"),
    "chd": lambda: disc("#dfe2e6", segment(27.5, 41, "#5c6370"), ink="#ffffff", text=(32, 49, 30, 10)),
}
