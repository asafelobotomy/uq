"""A contact sheet of one built icon theme, for review: every icon at 64 px on the theme's
background, labelled.

    python3 -m uq_art.preview THEME_DIR OUT.png [THEME VARIANT]
"""
import sys
from pathlib import Path

import cairosvg

from .palettes import palette


def sheet(theme_dir: Path, out: str, theme="graphite", variant="dark", cols=14, s=64):
    p = palette(theme, variant)
    files = sorted(theme_dir.glob("scalable/*/*.svg"), key=lambda f: (f.parent.name, f.stem.lower()))
    cell_w, cell_h = s + 52, s + 34
    rows = (len(files) + cols - 1) // cols
    W, H = cols * cell_w + 20, rows * cell_h + 20
    parts = [f'<rect width="100%" height="100%" fill="{p["bg"]}"/>']
    for i, f in enumerate(files):
        x, y = 10 + (i % cols) * cell_w + 26, 10 + (i // cols) * cell_h
        inner = f.read_text().split(">", 1)[1].rsplit("</svg>", 1)[0]
        parts.append(f'<svg x="{x}" y="{y}" width="{s}" height="{s}" viewBox="0 0 64 64">{inner}</svg>')
        label = f.stem if len(f.stem) <= 18 else f.stem[:16] + "…"
        parts.append(f'<text x="{x + s / 2}" y="{y + s + 15}" fill="{p["text_muted"]}" font-size="10" '
                     f'text-anchor="middle" font-family="Inter, DejaVu Sans, sans-serif">{label}</text>')
    doc = f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}">{"".join(parts)}</svg>'
    cairosvg.svg2png(bytestring=doc.encode(), write_to=out)


if __name__ == "__main__":
    a = sys.argv
    sheet(Path(a[1]), a[2], *(a[3:5] if len(a) > 4 else ()))
