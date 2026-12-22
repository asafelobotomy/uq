# uq-qstyle

uQ's own Qt Widgets style, `uq`: Fusion with uQ's colours and shapes. Dolphin, Kate, qBittorrent
and every other Qt Widgets app draw their buttons, text fields, check boxes, menus, tabs, scroll
bars and sliders with the theme's colours and corner radius. It reads uQ's `tokens.json` (with
[`../uq-theme`](../uq-theme)'s `uqtheme.cpp`) and follows it live: on a theme change every open
window is redrawn, with no restart and nothing rebuilt.

It is a Qt plugin installed by the uq package (`/usr/lib/qt6/plugins/styles/libuqstyle.so`), not
a kit apps copy. Apps get it by name, like any Qt style: `QT_STYLE_OVERRIDE=uq`, qt6ct's
`style=uq` or kdeglobals' `widgetStyle=uq` (uqd writes the last two when it is chosen). Without
uQ's theme (no `tokens.json`) it is plain Fusion.

What it draws:

| Part | Look |
|---|---|
| Push and tool buttons | rounded with the theme's radius; the default button in the accent colour |
| Text fields, editable combo boxes | the field colour, an outline with at least 3:1 contrast, an accent outline with focus |
| Check boxes, radio buttons | accent when on, with the accent's text colour for the tick or dot |
| Menus | rounded, with a rounded accent row under the pointer |
| List and tree rows | a rounded accent row when selected, a light accent tint on hover |
| Tabs | a tint and an accent bar on the side that faces the page |
| Progress bars, sliders | an accent fill on a rounded track |
| Scroll bars | a thin rounded handle, no arrow buttons, always shown while there is more than fits; `tokens.json`'s `scrollbar` makes it wider or hides it while nothing scrolls. Qt Quick apps on qqc2-desktop-style draw theirs through here too |

The palette is the one uqd writes into KDE's colour scheme and qt6ct's (`templates/kdecolors.j2`,
`templates/qt6ct.conf.j2`), so an app looks the same through any platform theme.

## Build and test

```sh
cmake -S native/uq-qstyle -B build -DUQ_QSTYLE_TESTS=ON && cmake --build build
ctest --test-dir build --output-on-failure
QT_PLUGIN_PATH=$PWD/build/plugins QT_STYLE_OVERRIDE=uq some-qt-app   # try it on one app
```

`UQ_QSTYLE_TOKENS=/path/to/tokens.json` points it at another theme (screenshots, tests). The
tests check the palette and contrast for every shipped theme variant (uq-core's golden files),
loading the plugin by name, a theme change reaching an open window, and what it draws.
