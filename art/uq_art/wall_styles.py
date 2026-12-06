"""uQ's generated wallpapers: five styles drawn from a theme's palette with numpy noise and
cairosvg shapes (the-candidate's texture-library way for Weave: one tile made seamless and
repeated). No picture sources, so CC0 by construction. Each style is (palette, w, h, seed) ->
float RGB array in 0..1; the seed is fixed per style, so a style keeps its composition in every
theme and only the colours change."""
import io
import math

import cairosvg
import numpy as np
from PIL import Image, ImageFilter

from .palettes import hexrgb, mix


def rgb(h):
    return np.array(hexrgb(h), dtype=np.float32) / 255


def noise(w, h, scale, rng, octaves=4):
    """Fractal value noise in 0..1: random grids drawn up bicubically, summed by octave."""
    out = np.zeros((h, w), np.float32)
    amp, tot = 1.0, 0.0
    for o in range(octaves):
        gw, gh = max(2, int(w / scale * 2 ** o)), max(2, int(h / scale * 2 ** o))
        g = rng.random((gh, gw)).astype(np.float32)
        out += amp * np.asarray(Image.fromarray(g, "F").resize((w, h), Image.BICUBIC), np.float32)
        tot += amp
        amp *= 0.5
    return out / tot


def grain(img, rng, amt=0.022):
    return img + (rng.random(img.shape[:2], np.float32)[..., None] - 0.5) * amt


def svg_layer(doc, w, h, blur=0):
    png = cairosvg.svg2png(bytestring=doc.encode(), output_width=w, output_height=h)
    im = Image.open(io.BytesIO(png)).convert("RGBA")
    if blur:
        im = im.filter(ImageFilter.GaussianBlur(blur))
    return np.asarray(im, np.float32) / 255


def over(base, layer):
    a = layer[..., 3:4]
    return base * (1 - a) + layer[..., :3] * a


def vgrad(w, h, top, bot):
    t = np.linspace(0, 1, h, dtype=np.float32)[:, None, None]
    return np.broadcast_to(rgb(top) * (1 - t) + rgb(bot) * t, (h, w, 3)).copy()


def mark_svg(cx, cy, r, lw, colour, opacity=1.0):
    a = math.pi / 4
    uw, top, bot = r * 0.62, cy - r * 0.38, cy + r * 0.3
    return (f'<g stroke="{colour}" stroke-width="{lw}" fill="none" opacity="{opacity}">'
            f'<circle cx="{cx}" cy="{cy}" r="{r}"/>'
            f'<path d="M{cx + math.cos(a) * r * .55} {cy + math.sin(a) * r * .55} L{cx + math.cos(a) * r * 1.3} {cy + math.sin(a) * r * 1.3}"/>'
            f'<path stroke-linecap="square" d="M{cx - uw / 2} {top} V{bot - uw / 2} A{uw / 2} {uw / 2} 0 0 0 {cx + uw / 2} {bot - uw / 2} V{top}"/></g>')


def orbit(p, w, h, seed):
    """The uQ mark, large and quiet, with orbit rings around it and a glow in the accent."""
    rng = np.random.default_rng(seed)
    dark = p["variant"] == "dark"
    img = vgrad(w, h, mix(p["bg"], p["surface"], 0.6), p["bg"])
    cx, cy, r = w * 0.68, h * 0.52, h * 0.20
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    d = np.sqrt((xx - cx) ** 2 + (yy - cy) ** 2) / h
    glow = np.exp(-(d / 0.30) ** 2)[..., None] * (0.22 if dark else 0.14)
    img = img * (1 - glow) + rgb(p["accent"]) * glow
    rings = "".join(f'<circle cx="{cx}" cy="{cy}" r="{r * k}" fill="none" stroke="{p["accent"]}" '
                    f'stroke-width="{h * 0.0022}" opacity="{0.42 / k ** 1.2:.3f}"/>' for k in (1.55, 2.1, 2.8, 3.7, 4.9))
    dots = "".join(f'<circle cx="{cx + r * k * math.cos(t)}" cy="{cy + r * k * math.sin(t)}" r="{h * 0.006}" fill="{c}" opacity="0.8"/>'
                   for k, t, c in ((1.55, -2.2, p["accent"]), (2.1, 0.5, p["success"]), (2.8, 3.6, p["warning"]), (3.7, -0.9, p["error"])))
    doc = (f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}">{rings}{dots}'
           f'{mark_svg(cx, cy, r, r * 0.17, p["accent"], 0.95)}</svg>')
    soft = svg_layer(doc, w, h, blur=h * 0.012)
    img = over(img, soft * np.array([1, 1, 1, 0.6], np.float32))
    img = over(img, svg_layer(doc, w, h))
    return grain(img, rng)


def islands(p, w, h, seed):
    """Rows of rounded islands like uQ's bar, drifting at three depths."""
    rng = np.random.default_rng(seed)
    img = vgrad(w, h, p["bg"], mix(p["bg"], p["surface"], 0.8))
    cols = [p["accent"], p["success"], p["warning"], p["error"], p["surface_alt"] if "surface_alt" in p else p["surface"]]
    cols += [c for c in p["ansi"][4:7]]
    for depth, (blur, alpha, scale, n) in enumerate(((h * .012, .35, .6, 26), (h * .004, .6, .85, 18), (0, .95, 1.15, 10))):
        parts = []
        for _ in range(n):
            ih = h * 0.045 * scale
            iw = ih * rng.uniform(1.6, 6.5)
            x, y = rng.uniform(-iw * .5, w), rng.uniform(-ih, h)
            c = cols[rng.integers(len(cols))]
            c = mix(c, p["bg"], 0.35 if depth < 2 else 0.1)
            parts.append(f'<rect x="{x}" y="{y + ih * .25}" width="{iw}" height="{ih}" rx="{ih / 2}" fill="#000" opacity="{0.25 * alpha}"/>'
                         f'<rect x="{x}" y="{y}" width="{iw}" height="{ih}" rx="{ih / 2}" fill="{c}" opacity="{alpha}"/>')
            if depth == 2 and rng.random() < .6:
                k = int(iw // (ih * 1.1))
                for j in range(min(k, 4)):
                    parts.append(f'<circle cx="{x + ih * .55 + j * ih * 1.05}" cy="{y + ih / 2}" r="{ih * .16}" fill="{p["bg"]}" opacity=".55"/>')
        doc = f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}">{"".join(parts)}</svg>'
        img = over(img, svg_layer(doc, w, h, blur=blur))
    return grain(img, rng)


def contour(p, w, h, seed):
    """Topographic lines from fractal noise, a few traced in the accent."""
    rng = np.random.default_rng(seed)
    f = noise(w, h, h * 0.9, rng, 4)
    f = (f - f.min()) / (f.max() - f.min())
    k = 26
    v = f * k
    fr = np.abs(v - np.round(v))
    gy, gx = np.gradient(v)
    gm = np.sqrt(gx ** 2 + gy ** 2) + 1e-6
    lines = np.clip(1.3 - fr / gm / (h / 1440), 0, 1)
    major = (np.round(v).astype(int) % 5 == 0)
    img = vgrad(w, h, p["bg"], mix(p["bg"], p["surface"], 0.9))
    minor_c = rgb(mix(p["bg"], p["text"], 0.16))
    major_c = rgb(p["accent"])
    a_minor = (lines * ~major)[..., None] * 0.9
    a_major = (lines * major)[..., None] * 0.85
    img = img * (1 - a_minor) + minor_c * a_minor
    img = img * (1 - a_major) + major_c * a_major
    return grain(img, rng, 0.018)


def aurora(p, w, h, seed):
    """Soft fields of the theme's colours, warped by noise, with film grain."""
    rng = np.random.default_rng(seed)
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    wx = noise(w, h, h * 1.2, rng, 3) - .5
    wy = noise(w, h, h * 1.2, rng, 3) - .5
    u, v = xx / h + wx * .9, yy / h + wy * .9
    dark = p["variant"] == "dark"
    img = np.broadcast_to(rgb(p["bg"]), (h, w, 3)).copy()
    blobs = [(p["accent"], .55), (p["ansi"][5] if len(p["ansi"]) > 5 else p["error"], .4),
             (p["ansi"][6] if len(p["ansi"]) > 6 else p["success"], .4), (p["accent"], .35)]
    for c, s in blobs:
        bx, by = rng.uniform(0, w / h), rng.uniform(0, 1)
        g = np.exp(-((u - bx) ** 2 + (v - by) ** 2) / (2 * (s * .45) ** 2))[..., None] * (.55 if dark else .45)
        img = img * (1 - g) + rgb(c) * g
    vign = (1 - .35 * (((xx / w - .5) ** 2 + (yy / h - .5) ** 2) * 2))[..., None]
    img = img * vign + rgb(p["bg"]) * (1 - vign)
    return grain(img, rng, 0.03)


def weave(p, w, h, seed):
    """A seamless woven tile (the-candidate's texture-library way: one tile, made seamless,
    repeated) tinted by the theme, with the uQ mark pressed into it once."""
    rng = np.random.default_rng(seed)
    t = 96
    y, x = np.mgrid[0:t, 0:t].astype(np.float32)
    warp = 0.5 + 0.5 * np.sin(x / t * 2 * np.pi * 8)
    weft = 0.5 + 0.5 * np.sin(y / t * 2 * np.pi * 8)
    over_mask = ((np.floor(x / t * 8) + np.floor(y / t * 8)) % 2).astype(np.float32)
    tile = over_mask * warp + (1 - over_mask) * weft
    fib = noise(t * 3, t * 3, 24, rng, 3)[:t, :t]
    tile = .75 * tile + .25 * fib
    reps = np.tile(tile, (h // t + 1, w // t + 1))[:h, :w]
    big = noise(w, h, h * .7, rng, 3)
    base, hi = rgb(mix(p["bg"], p["surface"], .5)), rgb(mix(p["surface"], p["text"], .10))
    m = (reps * .7 + big * .3)[..., None]
    img = base * (1 - m) + hi * m
    cx, cy, r = w * .5, h * .5, h * .14
    doc = f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}">{mark_svg(cx, cy, r, r * .17, "#ffffff")}</svg>'
    mk = svg_layer(doc, w, h, blur=h * .002)[..., 3]
    gy, gx = np.gradient(mk)
    shade = (-(gx + gy) * 6)[..., None]
    img = img + shade * .5 - mk[..., None] * .04 + mk[..., None] * (rgb(p["accent"]) - img) * .25
    return grain(img, rng, 0.015)


STYLES = {"orbit": orbit, "islands": islands, "contour": contour, "aurora": aurora, "weave": weave}
TITLES = {"orbit": "Orbit", "islands": "Islands", "contour": "Contour", "aurora": "Aurora", "weave": "Weave"}
SEEDS = {"orbit": 7, "islands": 11, "contour": 5, "aurora": 3, "weave": 2}
