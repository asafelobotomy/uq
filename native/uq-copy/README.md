# uq-copy

Every error, problem code, id or failure description that uQ, Bindle or an app shows comes with
a **Copy to clipboard** button, so it can be pasted into a search, an issue or a message whole:
the message with its code or id, as plain text. One look everywhere: a small copy icon, the
hover and keyboard look of a choice (`UqPick`), a tick and "Copied" for a moment after a press.

| File | For | Use |
|---|---|---|
| `UqCopy.qml` | Qt Quick apps with a `Theme` (a `UqThemeBase`) and `UqPick.qml` in the same module | `UqCopy { copyText: … }` beside the message |
| `UqErrorLine.qml` | the same apps: an error line (a plain-text `Label` in `Theme.error`) with `UqCopy` beside it | `UqErrorLine { text: … }` in place of the `Label` |
| `UqCopyAction.qml` | Kirigami apps: a `Kirigami.InlineMessage`'s `actions`, or a toolbar | `actions: [UqCopyAction { copyText: … }]` |
| `uq_copy.py` | Python: GTK 4 and Qt Widgets (PyQt6 or PySide6) | `uq_copy.gtk_button(fn)`, `uq_copy.qt_button(fn)`, `uq_copy.qt_message_box(box)` |

uQ's shell (`shell/core/UqCopy.qml`) and uQ Settings (`components/UqCopy.qml`) carry the same
button drawn with their own theme; uq-core's `native_consts` test holds them to this one.
Settings' `ErrorCard` has it built in, so an app's Settings page gets it with no change.

What to copy: everything the message says, one part per line. A title, then the detail, then
`Code: X` or `ID: X` when the message has one (`uq_copy.join()` does this in Python):

```qml
UqCopy {
    copyText: [card.title, card.detail, card.code !== "" ? "Code: " + card.code : ""]
        .filter(s => s !== "").join("\n")
}
```

The button hides itself while `copyText` is empty. It copies through a hidden plain-text editor
(Qt's own clipboard), so it needs no plugin.

Not every red line is an error report: a hint under a field while it is typed in ("That name is
taken"), "No matches" and the lock screen's "Wrong password" get no button.

Pin the copies in `uq/native.toml`:

```toml
[uq-copy]
version = "1.0.0"
files = ["qml/UqCopy.qml", "qml/UqErrorLine.qml"]
```

## Tests

```sh
QT_QPA_PLATFORM=offscreen qmltestrunner -input native/uq-copy/test/qml
python3 native/uq-copy/test/test_uq_copy.py
```
