"""uq_wheel.py: a value widget never sees the wheel, and the event is left for its parent.

Qt offers a wheel event from the mouse to the parent when a widget leaves it unaccepted (that the
scroll area then scrolls is checked in tst_uqwheel_widgets.cpp; an event sent from Python is not
passed on, so here the check is that the widget is unchanged and the event unaccepted).

Run: QT_QPA_PLATFORM=offscreen python3 native/uq-wheel/test/test_uq_wheel.py (PyQt6 or PySide6).
"""

import os
import sys
import unittest

os.environ.setdefault("QT_QPA_PLATFORM", "offscreen")
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))

try:
    from PyQt6 import QtCore, QtGui, QtWidgets
except ImportError:
    from PySide6 import QtCore, QtGui, QtWidgets

import uq_wheel

APP = QtWidgets.QApplication.instance() or QtWidgets.QApplication(sys.argv)


def wheel_over(widget):
    pos = QtCore.QPointF(widget.width() / 2, widget.height() / 2)
    event = QtGui.QWheelEvent(
        pos,
        QtCore.QPointF(widget.mapToGlobal(pos.toPoint())),
        QtCore.QPoint(),
        QtCore.QPoint(0, -120),
        QtCore.Qt.MouseButton.NoButton,
        QtCore.Qt.KeyboardModifier.NoModifier,
        QtCore.Qt.ScrollPhase.NoScrollPhase,
        False,
    )
    QtWidgets.QApplication.sendEvent(widget, event)
    return event.isAccepted()


class Page:
    def __init__(self):
        self.area = QtWidgets.QScrollArea()
        page = QtWidgets.QWidget()
        col = QtWidgets.QVBoxLayout(page)
        self.tabs = QtWidgets.QTabBar()
        self.tabs.addTab("One")
        self.tabs.addTab("Two")
        self.combo = QtWidgets.QComboBox()
        self.combo.addItems(["a", "b", "c"])
        self.combo.setCurrentIndex(1)
        self.spin = QtWidgets.QSpinBox()
        self.spin.setValue(50)
        self.slider = QtWidgets.QSlider(QtCore.Qt.Orientation.Horizontal)
        self.slider.setValue(50)
        self.kept = QtWidgets.QSlider(QtCore.Qt.Orientation.Horizontal)
        self.kept.setValue(50)
        self.kept.setProperty("uqWheelChanges", True)
        for w in (self.tabs, self.combo, self.spin, self.slider, self.kept):
            col.addWidget(w)
        col.addSpacing(2000)
        self.area.setWidget(page)
        self.area.resize(300, 200)
        self.area.show()
        APP.processEvents()

    def scrolled(self):
        return self.area.verticalScrollBar().value()


class UqWheel(unittest.TestCase):
    def test_1_unguarded_wheel_changes_values(self):
        p = Page()
        wheel_over(p.combo)
        wheel_over(p.spin)
        wheel_over(p.slider)
        wheel_over(p.tabs)
        self.assertNotEqual(p.combo.currentIndex(), 1)
        self.assertNotEqual(p.spin.value(), 50)
        self.assertNotEqual(p.slider.value(), 50)
        self.assertEqual(p.tabs.currentIndex(), 1)
        self.assertEqual(p.scrolled(), 0)

    def test_2_guarded_wheel_is_left_for_the_parent(self):
        uq_wheel.guard_widgets(APP)
        uq_wheel.guard_widgets(APP)
        p = Page()
        for w in (p.tabs, p.combo, p.spin, p.slider):
            self.assertFalse(wheel_over(w), type(w).__name__)
        self.assertEqual((p.tabs.currentIndex(), p.combo.currentIndex(), p.spin.value(), p.slider.value()), (0, 1, 50, 50))

    def test_3_opt_out_and_scroll_bars(self):
        p = Page()
        wheel_over(p.kept)
        self.assertNotEqual(p.kept.value(), 50)
        self.assertEqual(p.scrolled(), 0)
        wheel_over(p.area.verticalScrollBar())
        self.assertGreater(p.scrolled(), 0)


if __name__ == "__main__":
    unittest.main()
