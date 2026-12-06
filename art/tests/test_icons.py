"""The uQ icon packs build whole: every theme and variant, every name, valid SVG."""
import sys
import tempfile
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from uq_art import build_icons, names, styles  # noqa: E402
from uq_art.glyphs import G  # noqa: E402
from uq_art.palettes import ORDER  # noqa: E402


class Icons(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory()
        cls.out = Path(cls.tmp.name)
        cls.made = build_icons.build(cls.out)

    @classmethod
    def tearDownClass(cls):
        cls.tmp.cleanup()

    def test_every_style_theme_and_variant(self):
        want = {f"uQ-{styles.NAMES[s]}-{t}-{v}" for s in styles.STYLES for t in ORDER
                for v in ("dark", "light")}
        want |= {f"uQ-{styles.NAMES[s]}" for s in styles.STYLES}
        self.assertEqual(set(self.made), want)
        self.assertGreaterEqual(len(ORDER), 7)

    def test_every_name_is_a_valid_svg(self):
        for folder in (self.out / "uQ-Ring-graphite-dark", self.out / "uQ-Line-matcha-light",
                       self.out / "uQ-Island-gruvbox-dark"):
            for name, (kind, _, _) in names.all_names().items():
                f = folder / "scalable" / names.CONTEXTS[kind] / f"{name}.svg"
                root = ET.parse(f).getroot()
                self.assertTrue(root.tag.endswith("svg"), f)
                self.assertNotIn("nan", f.read_text().lower().replace("nano", ""), f)

    def test_glyphs_named_exist(self):
        missing = {g for _, g, _ in names.all_names().values() if g and g not in G}
        self.assertEqual(missing, set())

    def test_index_themes(self):
        top = (self.out / "uQ-Ring" / "index.theme").read_text()
        self.assertIn("Inherits=uQ-Ring-graphite-dark,", top)
        self.assertIn("Hidden=false", top)
        one = (self.out / "uQ-Ring-velvet-light" / "index.theme").read_text()
        self.assertIn("Hidden=true", one)
        self.assertIn("Inherits=Papirus-Light,", one)
        dark = (self.out / "uQ-Ring-velvet-dark" / "index.theme").read_text()
        self.assertIn("Inherits=Papirus-Dark,", dark)
        for d in set(names.CONTEXTS.values()):
            self.assertIn(f"[scalable/{d}]", one)
        for c in ("Applications", "Devices", "MimeTypes", "Places"):
            self.assertIn(f"Context={c}\n", one)

    def test_colours_differ_between_themes(self):
        a = (self.out / "uQ-Ring-graphite-dark/scalable/apps/org.kyko.Kyko.svg").read_text()
        b = (self.out / "uQ-Ring-matcha-dark/scalable/apps/org.kyko.Kyko.svg").read_text()
        self.assertNotEqual(a, b)

    def test_uq_apps_are_covered(self):
        for icon in ("org.kyko.Kyko", "io.github.asafelobotomy.uqportal", "oysterav", "bindle",
                     "uqview", "io.github.asafelobotomy.uqbit", "start-here"):
            self.assertIn(icon, names.all_names())


if __name__ == "__main__":
    unittest.main()
