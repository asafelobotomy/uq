"""uQ's theme palettes, read from the repo's themes/<name>/<variant>.toml."""
import tomllib
from pathlib import Path

THEMES = Path(__file__).resolve().parents[2] / "themes"
ORDER = sorted(p.name for p in THEMES.iterdir() if (p / "dark.toml").is_file())


def palette(name: str, variant: str) -> dict:
    data = tomllib.loads((THEMES / name / f"{variant}.toml").read_text())
    c = dict(data["colors"])
    c["ansi"] = data.get("terminal", {}).get("ansi", [])
    c["name"] = data.get("name", name)
    c["variant"] = variant
    return c


def hexrgb(h: str) -> tuple:
    h = h.lstrip("#")
    return tuple(int(h[i:i + 2], 16) for i in (0, 2, 4))


def mix(a: str, b: str, t: float) -> str:
    x, y = hexrgb(a), hexrgb(b)
    return "#%02x%02x%02x" % tuple(round(x[i] + (y[i] - x[i]) * t) for i in range(3))
