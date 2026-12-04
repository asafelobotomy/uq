# uq-wheel

The mouse wheel only scrolls. Qt lets the wheel change a combo box, slider, spin box, dial,
tumbler or tab bar it is over, so scrolling a page of settings with the pointer passing over the
controls changes settings nobody chose. With this kit a control never sees the wheel: the page
it sits in scrolls instead, exactly as it does beside the control. An open drop-down list, a
text area and every other scrolling view work as before.

uQ Settings installs it for every page it shows, an app's page included, so a page needs
nothing. An app with a window of its own vendors the file for its toolkit:

| File | For | Call once, after creating the application |
|---|---|---|
| `uqwheel.h`, `uqwheel_quick.cpp` | Qt Quick (needs Qt Core, Gui, Quick) | `uqwheel::guardQuick();` |
| `uqwheel.h`, `uqwheel_widgets.cpp` | Qt Widgets in C++ | `uqwheel::guardWidgets();` |
| `uq_wheel.py` | Qt Widgets in Python (PyQt6 or PySide6) | `uq_wheel.guard_widgets(app)` |

It is one event filter on the application; no control or QML file changes, and it works with
any Qt Quick Controls style (the KDE desktop style's slider and tab bar take the wheel with a
`MouseArea` of their own, which `wheelEnabled: false` would not stop).

A control that must keep the wheel, such as a media player's volume slider, opts out with a
property named `uqWheelChanges`:

```qml
Slider {
    property bool uqWheelChanges: true
}
```

```cpp
slider->setProperty("uqWheelChanges", true);
```

Pin the copies in `uq/native.toml`:

```toml
[uq-wheel]
version = "1.0.0"
files = ["cpp/uqwheel.h", "cpp/uqwheel_quick.cpp"]
```

## Tests

```sh
cmake -S native/uq-wheel/test -B build && cmake --build build && ctest --test-dir build
QT_QPA_PLATFORM=offscreen python3 native/uq-wheel/test/test_uq_wheel.py
```

`scripts/wheel-live.sh` turns a real wheel (a virtual pointer) over uQ Settings' controls in a
headless session and checks that no setting changed and the page moved.
