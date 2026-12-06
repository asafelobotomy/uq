import json
import tempfile
import unittest
from pathlib import Path

from uq_art import wallpapers
from uq_art.palettes import ORDER
from uq_art.wall_styles import SEEDS, STYLES, TITLES

ROOT = Path(__file__).resolve().parents[2]


class Wallpapers(unittest.TestCase):
    def test_every_style_has_a_title_and_seed(self):
        self.assertEqual(set(STYLES), set(TITLES))
        self.assertEqual(set(STYLES), set(SEEDS))

    def test_build_writes_every_style_per_variant(self):
        with tempfile.TemporaryDirectory() as d:
            wallpapers.build(Path(d), 64, 36, themes=["graphite", "matcha"], log=lambda _: None)
            for theme in ("graphite", "matcha"):
                for variant in ("dark", "light"):
                    for style in STYLES:
                        self.assertTrue((Path(d) / "uq" / f"{theme}-{variant}" / f"{style}.jpg").is_file())
                        self.assertTrue((Path(d) / "thumbs/uq" / f"{theme}-{variant}" / f"{style}.jpg").is_file())

    def test_themes_differ(self):
        p = lambda t: wallpapers.to_image(STYLES["orbit"](wallpapers.palette(t, "dark"), 64, 36, 7)).tobytes()
        self.assertNotEqual(p("graphite"), p("rosewood"))

    def test_manifest_names_every_style_in_the_uq_collection(self):
        m = json.loads((ROOT / "packaging/uq-wallpapers/pictures.json").read_text())
        uq = [c for c in m["collections"] if c["id"] == "uq"]
        self.assertEqual(uq[0]["folder"], "uq/{theme}")
        gen = {p["generate"] for p in m["pictures"] if "generate" in p}
        self.assertEqual(gen, set(STYLES))
        self.assertIn("graphite", ORDER)


if __name__ == "__main__":
    unittest.main()
