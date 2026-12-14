# uq-nav

uQ's rule: **a mouse alone, a keyboard alone, and a controller alone each do everything.** In
uQ's shell the bar, the switcher, the window menu and the arrange mode give the keyboard and
the controller their paths (uQ 0.3.104). This kit does the same inside an app's own window.

A controller needs nothing of its own here: uQ's controller service turns the d-pad into the
arrow keys, A into Return, B into Escape and the shoulder buttons into Shift+Tab and Tab. So an
app that the keyboard can fully use, a controller can too.

What "the keyboard can use it" means:

- Tab and Shift+Tab reach every place a click does something.
- Return, Enter and Space do what a left click does. Menu and Shift+F10 do what a right-click does.
- Where the keyboard is shows (an accent ring, or a choice's `UqPick` look with `focused`).
- In a list or a grid, the arrows move between rows; Escape closes what is open.

| File | Use |
|---|---|
| `UqTapArea.qml` | in place of a `MouseArea` that acts on a click: `UqTapArea { name: "Open"; onActivated: open() }`. `menu: true` adds the right-click (`onMenuRequested`), `focusOnPress: true` lets a click give it the keyboard too (a row in a list), `keys: false` leaves the keys to something around it |
| `UqFocusRing.qml` | the keyboard's mark on anything that takes focus itself (a delegate, a card): put `UqFocusRing {}` inside it |
| `check-uq-nav.sh` | CI: names every `MouseArea` or `TapHandler` that acts on a click with no keyboard path. When another part already gives the keyboard that action (a list's `Keys.onReturnPressed`), say so with a `// uq-nav: …` line above the block |

Vendor the QML files unchanged and register them in the module that uses them. With a `Theme`
singleton (a `UqThemeBase`) in that module the ring takes `Theme.accent`; in a Kirigami app with
no `Theme` it takes the system palette's highlight, which on uQ is uQ's accent. Copy `check-uq-nav.sh` to `scripts/` and run it in CI after `check-uq-native.sh`.

```toml
[uq-nav]
version = "1.0.0"
files = ["qml/UqTapArea.qml", "qml/UqFocusRing.qml", "scripts/check-uq-nav.sh"]
```

`check-uq-nav.sh --count` prints how many targets are left without failing, for an app that is
still being moved over.
