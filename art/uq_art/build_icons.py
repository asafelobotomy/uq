"""Write the uQ icon themes: for every style, one freedesktop icon theme per uQ theme and variant
(uQ-<Style>-<theme>-<variant>, hidden from plain theme lists), and one uQ-<Style> that Settings
offers and uQ points at the right one for the active theme.

    python3 -m uq_art.build_icons OUT_DIR
"""
import sys
from pathlib import Path

from . import names, styles
from .palettes import ORDER, palette

# What isn't drawn here (the bar's status icons, most apps) comes from Papirus, uQ's icons before
# these packs (a uq dependency), in the same variant, then breeze, Adwaita and hicolor.
INHERITS = {"dark": "Papirus-Dark,breeze-dark,Adwaita,hicolor", "light": "Papirus-Light,breeze,Adwaita,hicolor"}
# The Context= of each folder, as the freedesktop icon theme spec spells it (KDE's loader skips a
# folder whose context it doesn't know).
CONTEXT = {"apps": "Applications", "devices": "Devices", "mimetypes": "MimeTypes", "places": "Places"}


def index_theme(name, comment, dirs, inherits, hidden):
    lines = ["[Icon Theme]", f"Name={name}", f"Comment={comment}", f"Inherits={inherits}",
             "Example=folder", f"Hidden={'true' if hidden else 'false'}"]
    if dirs:
        lines.append("Directories=" + ",".join(f"scalable/{d}" for d in dirs))
    out = "\n".join(lines) + "\n"
    for d in dirs:
        out += f"\n[scalable/{d}]\nContext={CONTEXT[d]}\nSize=64\nMinSize=8\nMaxSize=512\nType=Scalable\n"
    return out


def build_one(out: Path, style: str, theme: str, variant: str) -> str:
    p = palette(theme, variant)
    folder = f"uQ-{styles.NAMES[style]}-{theme}-{variant}"
    root = out / folder
    dirs = sorted(set(names.CONTEXTS.values()))
    for name, (kind, g, hue) in names.all_names().items():
        d = root / "scalable" / names.CONTEXTS[kind]
        d.mkdir(parents=True, exist_ok=True)
        (d / f"{name}.svg").write_text(styles.icon(style, p, kind, g, hue))
    (root / "index.theme").write_text(index_theme(
        f"uQ {styles.NAMES[style]} ({p['name']} {variant})",
        f"uQ's {styles.NAMES[style]} icons in the {p['name']} {variant} colours", dirs, INHERITS[variant], True))
    return folder


def build(out: Path) -> list:
    made = []
    for style in styles.STYLES:
        for theme in ORDER:
            for variant in ("dark", "light"):
                made.append(build_one(out, style, theme, variant))
        # The pack Settings shows. On its own (outside uQ) it is the Graphite dark one.
        top = out / f"uQ-{styles.NAMES[style]}"
        top.mkdir(parents=True, exist_ok=True)
        (top / "index.theme").write_text(index_theme(
            f"uQ {styles.NAMES[style]}",
            f"uQ's {styles.NAMES[style]} icons; uQ picks the colours of the active theme", [],
            f"uQ-{styles.NAMES[style]}-graphite-dark,{INHERITS['dark']}", False))
        made.append(top.name)
    return made


if __name__ == "__main__":
    print("\n".join(build(Path(sys.argv[1]))))
