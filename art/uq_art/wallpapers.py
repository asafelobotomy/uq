"""Write uQ's generated wallpapers into a wallpaper pack folder (scripts/build-wallpaper-pack.sh):
uq/<theme>-<variant>/<style>.jpg for every uQ theme and variant, and its preview in
thumbs/uq/<theme>-<variant>/. The pack's "uq" collection follows the theme: the shell and
Settings put the active theme in place of {theme} in its paths.

    python3 -m uq_art.wallpapers OUT_DIR [WIDTH HEIGHT]
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

from .palettes import ORDER, palette
from .wall_styles import SEEDS, STYLES


def to_image(arr):
    return Image.fromarray((np.clip(arr, 0, 1) * 255).astype(np.uint8))


def build(root: Path, w=3840, h=2160, themes=None, log=print):
    for theme in themes or ORDER:
        for variant in ("dark", "light"):
            d = root / "uq" / f"{theme}-{variant}"
            t = root / "thumbs" / "uq" / f"{theme}-{variant}"
            d.mkdir(parents=True, exist_ok=True)
            t.mkdir(parents=True, exist_ok=True)
            p = palette(theme, variant)
            for style, draw in STYLES.items():
                img = to_image(draw(p, w, h, SEEDS[style]))
                img.save(d / f"{style}.jpg", quality=88, optimize=True, progressive=True,
                         subsampling="4:2:0")
                img.resize((480, 270), Image.LANCZOS).save(t / f"{style}.jpg", quality=80,
                                                           optimize=True)
            log(f"  uq/{theme}-{variant}")


if __name__ == "__main__":
    a = sys.argv
    size = (int(a[2]), int(a[3])) if len(a) > 3 else (3840, 2160)
    build(Path(a[1]), *size)
