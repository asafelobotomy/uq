# uQ art

uQ's own icon packs, drawn in code from the uQ themes' colours (`themes/*/*.toml`). Everything
here is CC0 1.0: no picture sources, no model output.

- `uq_art/glyphs_base.py`, `glyphs_more.py`: the line glyphs, on a 24 grid at the uQ mark's
  weight (8.5 % of the side).
- `uq_art/names.py`: which freedesktop icon names are drawn, and as what.
- `uq_art/styles.py`: the three styles (Ring, Island, Line).
- `uq_art/build_icons.py`: writes `uQ-<Style>-<theme>-<variant>` for every uQ theme (hidden
  from theme lists) and `uQ-<Style>`, the pack Settings offers. uQ swaps in the folder for the
  active theme (`crates/uq-core/src/icon_follow.rs`).
- `uq_art/preview.py`: a contact sheet of one built theme (needs `python-cairosvg`).

Build: `scripts/build-icon-pack.sh VERSION [OUT_DIR]`. Test: `python3 -m unittest discover -s art/tests`.
The `uq-icons` package (packaging/uq-icons) builds the same from the uq release tarball.

The approach follows the asset pipelines of doesbie and the-candidate (one written spec per
icon, one shared style anchor, everything recorded and reproducible), with the drawing done by
code instead of an image model.
