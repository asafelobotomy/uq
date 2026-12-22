# uq-consts

The values uQ, Bindle and uQ's native apps share, in one file: `consts.toml`. `gen.py` writes it out
for each language, and apps vendor those files unchanged. uQ compiles the same Rust file
(`uq_core::uq_consts`), and `crates/uq-core/tests/native_consts.rs` holds the shell's `Motion.qml`
and `Theme.qml`, the Graphite theme and uqd's paths to it, so uQ can't drift from what it hands out.

Version: **1.3.0** (the first line of each output says `uq-consts 1.3.0`). 1.3.0: scroll bars
(`scroll`; `scrollSize`, `scrollInset`, `scrollRoom` and `scrollAutoHide` in the theme base). 1.2.0: inside a Flatpak
(`$FLATPAK_ID` set) the path helpers name the host's folders (`$HOST_XDG_STATE_HOME`, else
`~/.local/state`), where uQ writes, not the app's own under `~/.var/app`.

| File | For | Needs |
|---|---|---|
| `uq_consts.rs` | Rust apps (editions 2021 and 2024) | nothing |
| `uqconsts.h` | Qt 6 C++ apps (header-only) | Qt Core, for the path functions |
| `UqThemeBase.qml` | a QML app's `Theme` singleton | QtQuick |
| `UqPick.qml` | the one look for a choice in a menu, list, tab row or picker | QtQuick, and a `Theme` made from `UqThemeBase.qml` in the same QML module |
| `uq_consts.py` | Python apps | the standard library |
| `uq-consts.js` | web front ends (Tauri, Electron), an ES module | nothing |
| `uq-consts.sh` | shell scripts and PKGBUILDs (`. uq-consts.sh`) | POSIX sh |

## What's in it

| Group | Values |
|---|---|
| `paths.state` | `uq/`, `uq/theme/`, `uq/theme/tokens.json`, `uq/crashes/` under `$XDG_STATE_HOME` (absolute only) or `~/.local/state` |
| `paths.cache` | `quickshell/crashes/` under `$XDG_CACHE_HOME` or `~/.cache` |
| `install` | `/usr/share/uq` and the folders packages install integrations into: settings pages, widgets, launcher providers and actions, window rules, problem codes, themes |
| `dbus` | `org.uq.Desktop1` (name, path, interface), the launcher provider's path and interface |
| `api` | the newest `uq_api` a manifest may declare, and a page's default |
| `motion` | fast 100, base 140, slow 220 ms, pop scale 0.96, OutCubic in, InCubic out |
| `shape` | fallback radius 10; controls use radius − 2, chips radius − 4; gap 8 |
| `scroll` | a scroll bar's handle off uQ: 4 px wide with 2 px on each side |
| `select` | a choice's look: the frame is the accent mixed 0.4 of the way to the text colour; under the pointer or the keyboard the fill shows at 0.22 and the frame at 0.55; the frame is 1 px |
| `type` | fallback size 11 pt; small = body − 1 (at least 8); heading = body × 1.5 |
| `palette.dark`, `palette.light` | uQ's Graphite theme, the palette to fall back to off uQ |

Not in it: each app's own app id, desktop id, bus name, socket and problem-code prefix. Those
belong to the app.

## Rust

```rust
#[rustfmt::skip]
mod uq_consts;

let tokens = uq_consts::paths::tokens();                       // Option<PathBuf>
let dir = uq_consts::install::PAGES_DIR;                       // "/usr/share/uq/settings/pages"
let bus = uq_consts::dbus::DESKTOP_NAME;
```

## C++

```cpp
#include "uqconsts.h"
const QString tokens = uqconsts::paths::tokensPath();
QDBusInterface uq(uqconsts::dbus::desktopName, uqconsts::dbus::desktopPath, uqconsts::dbus::desktopInterface);
```

## QML: the theme base

`UqThemeBase.qml` is a whole `Theme` singleton: uQ's colours (with Graphite fallbacks), `radius`,
`radiusControl`, `radiusInner`, `gapIn`, `gapOut`, `borderWidth`, `gap`, `fontUi`, `fontMono`,
`bodySize`, `smallSize`, `headingSize`, `motionFast`, `motionBase`, `motionSlow`, `easing`,
`easingExit`, `popScale`, `reduceMotion`, and a choice's colours (`selectFill`, `selectText`,
`selectFrame`, `hoverFill`, `hoverFrame`, `selectFrameWidth`). Copy it next to your `Theme.qml`, add it to the same
QML module, and feed it uq-theme's tokens:

```qml
pragma Singleton
import QtQuick
import MyApp

UqThemeBase {
    tokens: App.theme.tokens          // uq-theme's load() / Watcher.tokens
    readonly property color scrim: "#000000"   // the app's own extras
}
```

On uQ it follows the theme and Reduce motion live; off uQ it is Graphite dark with the app font.

## QML: a choice in a menu, list or picker

Every menu, list, tab row and picker in uQ marks a choice the same way, and `UqPick.qml` is that
look. The selected or current choice is a solid fill with a frame. A row under the pointer or the
keyboard is the same fill and frame seen through, with the frame at full strength for the keyboard.
Use it as the row itself or as a control's `background:`, in place of your own hover and selection
colours:

```qml
UqPick {
    selected: row.current            // the choice in effect
    hovered: mouse.containsMouse     // the pointer is on it
    // focused: defaults to activeFocus; bind it when this is a background
    // rest: Theme.surfaceAlt        // a chip or button that has a fill at rest
    UqLabel { text: row.name; color: parent.ink }   // ink and inkMuted: text colours for this row
}
```

Copy it next to `UqThemeBase.qml` and add it to the same QML module as your `Theme`. The fill fades
over `Theme.motionFast` (nothing under Reduce motion); the keyboard's share snaps.

## Python, JS and shell

```python
import uq_consts
uq_consts.tokens()                    # Path or None
uq_consts.INSTALL_PAGES_DIR, uq_consts.PALETTE_DARK["accent"]
```

```js
import { motion, palette, statePaths } from "./vendor/uq-consts.js";
```

```sh
. scripts/uq-consts.sh
install -Dm644 page.toml "$pkgdir$UQ_INSTALL_PAGES_DIR/myapp/page.toml"
cat "$(uq_tokens)"
```

## Changing it

Edit `consts.toml`, bump `version` (a new value is a minor bump; a changed or removed one is
major), then run `./gen.py` and `../gen-check.sh`, and commit the outputs with it. uQ's CI fails
when an output or the check script is stale, and runs each language's tests in `test/`.
