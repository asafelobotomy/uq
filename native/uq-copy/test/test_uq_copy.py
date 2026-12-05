"""Tests for uq_copy.py with Qt Widgets (offscreen) and, where installed, GTK 4."""

import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), ".."))
os.environ.setdefault("QT_QPA_PLATFORM", "offscreen")

import uq_copy  # noqa: E402  (after the path and platform are set)


class FailedTest(unittest.TestCase):
    def test_failures_are_recognised(self):
        for t in (
            "Couldn't check the firewall: timeout",
            "Scan failed",
            "Error fetching videos",
            "Scan progress unavailable: x",
            "Cancel failed: busy",
        ):
            self.assertTrue(uq_copy.looks_failed(t), t)
        for t in ("Ready", "Scan complete", "Saved", "Checking the security tools…", ""):
            self.assertFalse(uq_copy.looks_failed(t), t)


class JoinTest(unittest.TestCase):
    def test_join_skips_empty_parts(self):
        self.assertEqual(
            uq_copy.join("Couldn't save", "", None, "Code: UQ-1"), "Couldn't save\nCode: UQ-1"
        )


try:
    from PyQt6 import QtGui, QtWidgets
except ImportError:  # pragma: no cover
    QtWidgets = None


@unittest.skipIf(QtWidgets is None, "PyQt6 not installed")
class QtTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.app = QtWidgets.QApplication.instance() or QtWidgets.QApplication([])

    def test_button_copies_the_text(self):
        b = uq_copy.qt_button(lambda: "[AVM-002] Download failed")
        b.click()
        self.assertEqual(QtGui.QGuiApplication.clipboard().text(), "[AVM-002] Download failed")
        self.assertEqual(b.toolTip(), uq_copy.DONE)

    def test_follow_shows_only_for_failures(self):
        label = QtWidgets.QLabel("Ready")
        b = uq_copy.qt_follow(label)
        self.assertTrue(b.isHidden())
        label.setText("Error fetching videos")
        b.sync()
        self.assertFalse(b.isHidden())
        b.click()
        self.assertEqual(QtGui.QGuiApplication.clipboard().text(), "Error fetching videos")

    def test_message_box_copies_and_stays_open(self):
        box = QtWidgets.QMessageBox()
        box.setWindowTitle("Error")
        box.setText("Couldn't reach the server")
        box.setInformativeText("Code: 503")
        box.addButton(QtWidgets.QMessageBox.StandardButton.Ok)
        b = uq_copy.qt_message_box(box)
        box.show()
        b.click()
        self.assertTrue(box.isVisible())
        self.assertEqual(
            QtGui.QGuiApplication.clipboard().text(), "Error\nCouldn't reach the server\nCode: 503"
        )
        box.close()


def _gtk():
    try:
        import gi

        gi.require_version("Gtk", "4.0")
        from gi.repository import Gtk

        return Gtk if Gtk.init_check() else None
    except (ImportError, ValueError):
        return None


@unittest.skipIf(_gtk() is None, "GTK 4 not available")
class GtkTest(unittest.TestCase):
    def test_button_is_flat_and_labelled(self):
        b = uq_copy.gtk_button("x")
        self.assertTrue(b.has_css_class("flat"))
        self.assertEqual(b.get_tooltip_text(), uq_copy.TIP)
        b.emit("clicked")
        self.assertEqual(b.get_icon_name(), "object-select-symbolic")

    def test_follow_tracks_the_label(self):
        from gi.repository import Gtk

        label = Gtk.Label(label="Ready")
        b = uq_copy.gtk_follow(label)
        self.assertFalse(b.get_visible())
        label.set_text("Couldn't check the firewall: timeout")
        self.assertTrue(b.get_visible())


if __name__ == "__main__":
    unittest.main()
