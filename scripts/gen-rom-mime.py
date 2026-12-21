#!/usr/bin/env python3
"""Generate uQ's ROM and retro-platform file types and their icons.

Writes packaging/mime/uq-roms.xml (a shared-mime-info package file) and one scalable icon per
platform in packaging/mime/icons/, drawn by rom_icons/. Both are committed; rerun this after
editing PLATFORMS or a drawing:

    python3 scripts/gen-rom-mime.py

Types that shared-mime-info already defines (application/x-nes-rom and friends) are reused, never
renamed: this file only adds extensions, a plainer name and an icon to them. Extensions that mean
something else too (.bin, .iso, .rom, .md, .st, .img, .o, .p) are never claimed. Plain .iso discs
(PlayStation, PSP, Xbox 360...) can't be told apart by name, and Qt and KIO only read the first
16 KiB, where a disc's platform marker (offset 32776) isn't, so they keep their generic disc type.
"""
import os
import sys
from xml.sax.saxutils import escape

import rom_icons

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "packaging", "mime")

# (slug, mime type, name, label on the icon, extensions, magic, reuse)
# slug: its drawing in rom_icons/, one per platform.
# magic: (offset, bytes, priority) or None. reuse: the type already exists upstream.
PLATFORMS = [
    ("nes", "application/x-nes-rom", "Nintendo Entertainment System ROM", "NES", ["nes", "unf", "unif", "nez"], None, True),
    ("fds", "application/x-fds-disk", "Famicom Disk System disk", "FDS", ["fds", "qd"], None, True),
    ("snes", "application/vnd.nintendo.snes.rom", "Super Nintendo ROM", "SNES", ["sfc", "smc", "swc", "fig"], None, True),
    ("n64", "application/x-n64-rom", "Nintendo 64 ROM", "N64", ["n64", "z64", "v64"], None, True),
    ("gb", "application/x-gameboy-rom", "Game Boy ROM", "GB", ["gb", "sgb"], None, True),
    ("gbc", "application/x-gameboy-color-rom", "Game Boy Color ROM", "GBC", ["gbc", "cgb"], None, True),
    ("gba", "application/x-gba-rom", "Game Boy Advance ROM", "GBA", ["gba", "agb"], None, True),
    ("vb", "application/x-virtual-boy-rom", "Virtual Boy ROM", "VB", ["vb", "vboy"], None, True),
    ("pokemini", "application/x-pokemon-mini-rom", "Pokémon Mini ROM", "MINI", ["min"], None, False),
    ("nds", "application/vnd.nintendo.nitro.rom", "Nintendo DS ROM", "NDS", ["nds", "dsi"], None, True),
    ("3ds", "application/x-nintendo-3ds-rom", "Nintendo 3DS ROM", "3DS", ["3ds", "cci", "cia", "cxi", "zcci", "zcia", "zcxi"], None, True),
    ("gc", "application/x-gamecube-rom", "GameCube disc image", "GC", ["gcm", "gcz", "rvz", "ciso"], None, True),
    ("wii", "application/x-wii-rom", "Wii disc image", "Wii", ["wbfs", "wia"], None, True),
    ("wiiu", "application/x-wiiu-rom", "Wii U disc image", "WiiU", ["wud", "wux", "wuhb", "wua"], None, False),
    ("switch", "application/x-nintendo-switch-rom", "Nintendo Switch game", "NSW", ["nsp", "xci", "nsz", "xcz"], None, False),
    ("sg1000", "application/x-sg1000-rom", "SG-1000 ROM", "SG", ["sg"], None, True),
    ("sms", "application/x-sms-rom", "Master System ROM", "SMS", ["sms"], None, True),
    ("genesis", "application/x-genesis-rom", "Genesis ROM", "MD", ["gen", "smd", "sgd"], None, True),
    ("32x", "application/x-genesis-32x-rom", "Sega 32X ROM", "32X", ["32x", "mdx"], None, True),
    ("gg", "application/x-gamegear-rom", "Game Gear ROM", "GG", ["gg"], None, True),
    ("pico", "application/x-sega-pico-rom", "Sega Pico ROM", "PICO", [], None, True),
    ("segacd", "application/x-sega-cd-rom", "Sega CD disc image", "SCD", [], None, True),
    ("saturn", "application/x-saturn-rom", "Sega Saturn disc image", "SAT", [], None, True),
    ("dreamcast", "application/x-dreamcast-rom", "Dreamcast disc image", "DC", [], None, True),
    # A .gdi is a text file, and upstream has a type for it: a second claim on the extension would
    # lose to that type as soon as the content is looked at.
    ("dreamcast", "application/x-gd-rom-cue", None, "DC", [], None, True),
    ("pbp", "application/x-playstation-pbp", "PlayStation game package", "PBP", ["pbp"], None, False),
    ("psp", "application/x-compressed-iso", None, "PSP", [], None, True),
    ("vita", "application/x-psvita-vpk", "PlayStation Vita game", "VITA", ["vpk"], None, False),
    ("xbox", "application/x-xbox-iso", "Xbox disc image", "XBOX", ["xiso"], None, False),
    ("atari2600", "application/x-atari-2600-rom", "Atari 2600 ROM", "2600", ["a26"], None, True),
    ("atari5200", "application/x-atari-5200-rom", "Atari 5200 ROM", "5200", ["a52"], None, False),
    ("atari7800", "application/x-atari-7800-rom", "Atari 7800 ROM", "7800", ["a78"], None, True),
    ("lynx", "application/x-atari-lynx-rom", "Atari Lynx ROM", "LYNX", ["lnx", "lyx"], None, True),
    ("jaguar", "application/x-atari-jaguar-rom", "Atari Jaguar ROM", "JAG", ["j64", "jag"], None, False),
    ("pce", "application/x-pc-engine-rom", "PC Engine ROM", "PCE", ["pce", "sgx"], None, True),
    ("ngp", "application/x-neo-geo-pocket-rom", "Neo Geo Pocket ROM", "NGP", ["ngp"], None, True),
    ("ngpc", "application/x-neo-geo-pocket-color-rom", "Neo Geo Pocket Color ROM", "NGPC", ["ngc"], None, True),
    ("ws", "application/x-wonderswan-rom", "WonderSwan ROM", "WS", ["ws"], None, True),
    ("wsc", "application/x-wonderswan-color-rom", "WonderSwan Color ROM", "WSC", ["wsc"], None, True),
    ("msx", "application/x-msx-rom", "MSX ROM", "MSX", ["msx", "mx1", "mx2"], None, True),
    ("coleco", "application/x-colecovision-rom", "ColecoVision ROM", "COL", ["col"], None, False),
    ("intv", "application/x-intellivision-rom", "Intellivision ROM", "INTV", ["int"], None, False),
    ("vectrex", "application/x-vectrex-rom", "Vectrex ROM", "VEC", ["vec", "gam"], None, False),
    ("channelf", "application/x-channelf-rom", "Fairchild Channel F ROM", "CHF", ["chf"], None, False),
    ("sv", "application/x-supervision-rom", "Watara Supervision ROM", "SV", ["sv"], None, False),
    ("pc2", "application/x-pocket-challenge-rom", "Pocket Challenge V2 ROM", "PC2", ["pc2"], None, False),
    ("c64", "application/x-commodore-64-disk", "Commodore 64 disk or tape", "C64", ["d64", "t64", "g64"], None, False),
    ("amiga", "application/x-amiga-disk-format", "Amiga disk image", "AMI", ["adf", "ipf", "hdf"], None, True),
    ("zxs", "application/x-zx-spectrum-tape", "ZX Spectrum tape or snapshot", "ZXS", ["tzx", "z80", "sna"], None, False),
    ("atari8", "application/x-atari-8bit-disk", "Atari 8-bit disk or cartridge", "A8", ["atr", "xex", "xfd"], None, False),
    ("pc98", "application/x-pc98-disk", "NEC PC-98 disk image", "PC98", ["hdi", "fdi", "d88", "nhd"], None, False),
    ("cue", "application/x-cue", None, "CUE", [], None, True),
    ("chd", "application/x-mame-chd", "Compressed disc image (CHD)", "CHD", [], None, True),
    ("neogeo", "application/x-neo-geo-rom", "Neo Geo ROM", "NEO", ["neo"], None, False),
]

# Platforms whose files share an extension with everything else (.iso, .chd, .zip…), so no type is
# theirs: (slug, label). The icon is installed for apps that know the platform another way, as
# uQportal does from the folder a game is in or what its disc says.
ICON_ONLY = [
    ("psx", "PS1"), ("ps2", "PS2"), ("ps3", "PS3"), ("xbox360", "X360"), ("pcecd", "PCE"), ("pcfx", "FX"), ("neogeocd", "NEO"),
    ("3do", "3DO"), ("cdi", "CD-i"), ("cd32", "CD32"), ("jaguarcd", "JAG"), ("arcade", "ARC"),
]

def mime_xml():
    out = [
        '<?xml version="1.0" encoding="UTF-8"?>',
        "<!-- Generated by scripts/gen-rom-mime.py; edit that, not this. -->",
        '<mime-info xmlns="http://www.freedesktop.org/standards/shared-mime-info">',
    ]
    for slug, mime, name, _, exts, magic, _ in PLATFORMS:
        out.append(f'  <mime-type type="{mime}">')
        if name:
            out.append(f"    <comment>{escape(name)}</comment>")
        out.append(f'    <icon name="uq-rom-{slug}"/>')
        out.append('    <generic-icon name="applications-games"/>')
        if magic:
            off, text, prio = magic
            out.append(f'    <magic priority="{prio}"><match type="string" offset="{off}" value="{escape(text)}"/></magic>')
        for e in exts:
            out.append(f'    <glob pattern="*.{e}" weight="60"/>')
        out.append("  </mime-type>")
    out.append("</mime-info>")
    return "\n".join(out) + "\n"


def main():
    icons = os.path.join(OUT, "icons")
    os.makedirs(icons, exist_ok=True)
    wanted = set()
    for slug, label in [(p[0], p[3]) for p in PLATFORMS] + ICON_ONLY:
        wanted.add(f"uq-rom-{slug}.svg")
        with open(os.path.join(icons, f"uq-rom-{slug}.svg"), "w") as f:
            f.write(rom_icons.draw(slug, label))
    for stale in set(os.listdir(icons)) - wanted:
        os.remove(os.path.join(icons, stale))
    with open(os.path.join(OUT, "uq-roms.xml"), "w") as f:
        f.write(mime_xml())
    print(f"{len(PLATFORMS)} platform types, {len(wanted)} icons")


if __name__ == "__main__":
    sys.exit(main())
