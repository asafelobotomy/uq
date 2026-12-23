# uq-qml

The controls every native Qt Quick app of uQ (uQword, uQ Tasks, uQbit, uQexec, reelo, uQview,
bindaru, Bindle) drew for itself, kept once. Before this kit there were ten copies of the menu
row in nine versions, so a menu or a button looked a little different in each app.

| File | What it is |
|---|---|
| `UqMenuItem.qml` | a `Menu` or drop-down row with uQ's one look for a choice (`UqPick`): `current` (default: a checked entry) is solid, the row under the pointer or the keyboard is seen through. `keys: "Ctrl+S"` shows a shortcut on the right; a submenu shows `›` |
| `UqCombo.qml` | a `ComboBox` whose list rows are `UqMenuItem`s |
| `UqScrollBar.qml` | the one scroll bar (1.1.0): `ScrollBar.vertical: UqScrollBar {}` on a `Flickable` or view. Thin and always shown while there is more than fits; its width and hiding follow uQ's Settings through `Theme.scrollSize` and `Theme.scrollAutoHide` (uq-consts 1.3.0). It lies over the view's edge, so rows leave it `room`: `width: list.width - list.ScrollBar.vertical.room` |
| `UqScrollView.qml` | a `ScrollView` with those bars, and room kept beside the content for the vertical one |
| `IconButton.qml` | a round, flat icon button with a tooltip: `iconName`, `tip`, `tint`, `size`, `active`, `ring`. Tab reaches it (1.2.0), Space or Enter presses it, and a ring (accent, or `ring`) shows where the keyboard is |
| `PillButton.qml` | a text button: `primary` fills it with the accent, `danger` with the error colour; optional `iconName` |
| `ThemedSwitch.qml` | a `Switch` in the theme's colours |
| `Toast.qml` | `toast.show(text)`: a message at the bottom that fades by itself; a failure ("Couldn't …", "… failed", "…: error") gets a Copy button and stays longer |

Every label in them is plain text (1.1.1, `textFormat: Text.PlainText`): a name from outside, such as
a file's or a torrent's, shown in a toast or a menu must never be read as markup, because Qt would
fetch an `<img>` in it from the network. Do the same for every `Label` and `Text` of your own.

They need, in the same QML module (no `import` of the app's module is needed or wanted):
`Theme.qml` (a singleton over `UqThemeBase`, from uq-consts), `UqPick.qml` (uq-consts) and, for
`Toast`, `UqCopy.qml` (uq-copy). Put them in the same folder as `Theme.qml` too: QML looks up an
unimported type only in the file's own folder, so a kit file in `qml/` with `Theme.qml` one level
up fails with "UqPick is not a type" (cxx-qt apps such as bindaru and uQview keep these at the
crate root).

Icons (`IconButton`, `PillButton`) are `<iconDir><iconName>.svg`. `iconDir` defaults to the
`icons/` folder beside the QML files' folder (`qrc:/qt/qml/<Module>/icons/` when the QML sits in
`qml/`); set it where an app keeps them elsewhere.

Pin the copies in `uq/native.toml`:

```toml
[uq-qml]
version = "1.1.0"
files = ["qml/UqMenuItem.qml", "qml/UqCombo.qml", "qml/UqScrollBar.qml", "qml/UqScrollView.qml", "qml/IconButton.qml", "qml/PillButton.qml", "qml/ThemedSwitch.qml", "qml/Toast.qml"]
```

Vendor only the files the app uses. Change them only here: bump the version, run
`native/gen-check.sh`, then `scripts/check-uq-native.sh --sync UQ_DIR` in each app.

## Tests

```sh
QT_QPA_PLATFORM=offscreen qmltestrunner -input native/uq-qml/test/qml
```
